//! 独立 GPU 原型的像素验收与帧耗时基准。
//!
//! - `smoke_render_pixels`：小场景离屏渲染 + 像素断言（边/节点/选中/剔除），
//!   设置 `ARC_GRAPH_GPU_RENDER_DIR` 时输出 PNG 供人工复核。
//! - `bench_gpu_frame_times`：5,000 节点 / 10,000 边、1920×1200 离屏，
//!   分场景测量 **CPU 提交耗时**（实例重建 + `write_buffer` + 编码 + submit），
//!   不含 GPU 执行与 present 时间——与 arc-graph 的 `bench_graph_frame_times`
//!   同一边界，可直接对照。
//!
//! 运行基准：
//! `cargo test -p arc-graph-gpu --release -- --ignored --nocapture bench_gpu_frame_times`

use arc_graph_gpu::{Camera, EdgeInstance, GraphRenderer, NodeInstance, Vec4, capture_rgba};
use pollster::block_on;
use std::path::Path;
use std::time::Instant;
use wgpu::{Instance, InstanceDescriptor, PowerPreference, RequestAdapterOptions, TextureFormat};

const NODES: usize = 5_000;
const EDGES: usize = 10_000;
const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1200;
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

/// 与方案一致的低饱和四色盘（RGBA 0..1）。
const PALETTE: [[f32; 4]; 4] = [
    [0.22, 0.50, 0.94, 1.0],
    [0.13, 0.70, 0.66, 1.0],
    [0.95, 0.55, 0.38, 1.0],
    [0.55, 0.45, 0.90, 1.0],
];

/// 确定性 LCG，避免引入 rand 依赖。
struct Lcg(u64);

impl Lcg {
    fn u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }
    fn idx(&mut self, n: usize) -> usize {
        (self.u32() as usize) % n.max(1)
    }
}

fn adapter_and_device() -> Option<(wgpu::Device, wgpu::Queue, String)> {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let adapter = block_on(instance.request_adapter(&RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .ok()?;
    let info = adapter.get_info();
    let desc = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
    Some((device, queue, desc))
}

/// 网格布局，与 arc-graph 基准的 `grid_positions(5000, 100)` 形态一致。
fn grid_positions(n: usize) -> Vec<[f32; 2]> {
    let cols = (n as f32).sqrt().ceil() as usize;
    (0..n)
        .map(|i| [(i % cols) as f32 * 0.2, (i / cols) as f32 * 0.2])
        .collect()
}

fn lcg_edges(n: usize, count: usize, seed: u64) -> Vec<(usize, usize)> {
    let mut rng = Lcg(seed);
    (0..count)
        .map(|_| {
            let mut a = rng.idx(n);
            let b = rng.idx(n);
            if a == b {
                a = (a + 1) % n.max(1);
            }
            (a, b)
        })
        .collect()
}

fn build_edges(positions: &[[f32; 2]], pairs: &[(usize, usize)]) -> Vec<EdgeInstance> {
    pairs
        .iter()
        .enumerate()
        .map(|(i, &(a, b))| EdgeInstance {
            a: positions[a],
            b: positions[b],
            color: Vec4(PALETTE[i % PALETTE.len()]),
            width_px: 1.5,
            pad: [0.0; 3],
        })
        .collect()
}

fn build_nodes(positions: &[[f32; 2]]) -> Vec<NodeInstance> {
    positions
        .iter()
        .enumerate()
        .map(|(i, &pos)| NodeInstance {
            pos,
            radius_px: 6.0,
            selected: 0.0,
            color: Vec4(PALETTE[i % PALETTE.len()]),
            pad: [0.0; 4],
        })
        .collect()
}

/// 测量 CPU 提交耗时（ms），预热后采样。
fn measure(mut f: impl FnMut(), warmup: usize, iters: usize) -> Vec<f64> {
    for _ in 0..warmup {
        f();
    }
    let mut samples = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t = Instant::now();
        f();
        samples.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    samples
}

fn report(name: &str, mut samples: Vec<f64>) {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg = samples.iter().sum::<f64>() / samples.len() as f64;
    let p50 = samples[samples.len() / 2];
    let p95 = samples[(samples.len() as f64 * 0.95) as usize];
    let max = *samples.last().unwrap();
    println!("{name:<24} avg {avg:8.3}ms  p50 {p50:8.3}ms  p95 {p95:8.3}ms  max {max:8.3}ms");
}

fn pixel(data: &[u8], bytes_per_row: u32, x: u32, y: u32) -> [u8; 4] {
    let off = (y * bytes_per_row + x * 4) as usize;
    [data[off], data[off + 1], data[off + 2], data[off + 3]]
}

fn save_png(dir: &str, name: &str, data: &[u8], bytes_per_row: u32, w: u32, h: u32) {
    let mut packed = Vec::with_capacity((w * h * 4) as usize);
    for row in 0..h {
        let start = (row * bytes_per_row) as usize;
        let end = start + (w * 4) as usize;
        packed.extend_from_slice(&data[start..end]);
    }
    let path = Path::new(dir).join(format!("{name}.png"));
    if let Err(e) = std::fs::create_dir_all(dir) {
        println!("PNG 目录创建失败 {dir}: {e}");
    }
    if let Err(e) = image::save_buffer(&path, &packed, w, h, image::ColorType::Rgba8) {
        println!("PNG 保存失败 {path:?}: {e}");
    } else {
        println!("已输出 {path:?}");
    }
}

/// 小场景像素级验收：边、节点、选中描边、视口外剔除。
#[test]
fn smoke_render_pixels() {
    let Some((device, queue, desc)) = adapter_and_device() else {
        println!("SKIP: 无可用 GPU adapter（离屏原型需要 Vulkan/DX12/Metal/GL 任一后端）");
        return;
    };
    println!("GPU adapter: {desc}");
    let mut renderer = block_on(GraphRenderer::new(
        device,
        queue,
        TextureFormat::Rgba8Unorm,
        8,
        8,
    ));
    let size = 256u32;
    let (_texture, view) = renderer.create_offscreen_target(size, size);

    // 相机：世界原点在视口中心，zoom=1
    renderer.set_camera(Camera::new([0.0, 0.0], 1.0), [size as f32; 2]);
    renderer.update_edges(&[EdgeInstance {
        a: [0.0, 0.0],
        b: [50.0, 50.0],
        color: Vec4([0.7, 0.7, 0.7, 1.0]),
        width_px: 2.0,
        pad: [0.0; 3],
    }]);
    renderer.update_nodes(&[
        NodeInstance {
            pos: [0.0, 0.0],
            radius_px: 12.0,
            selected: 1.0,
            color: Vec4([0.2, 0.5, 0.9, 1.0]),
            pad: [0.0; 4],
        },
        NodeInstance {
            pos: [-50.0, 0.0],
            radius_px: 12.0,
            selected: 0.0,
            color: Vec4([0.2, 0.5, 0.9, 1.0]),
            pad: [0.0; 4],
        },
    ]);
    renderer.render(&view, CLEAR);

    let (device, queue) = renderer.device_queue();
    let (data, bytes_per_row) = capture_rgba(device, queue, &_texture, size, size);

    // 1) 画面非空白
    let painted = data.chunks_exact(4).any(|p| p[3] > 0);
    assert!(painted, "画面全空白，渲染管线未生效");

    // 2) 边中点可见：世界 (25,25) → 屏幕 (153,153)
    let edge_mid = pixel(&data, bytes_per_row, 153, 153);
    assert!(edge_mid[3] > 0, "边中点未绘制: {edge_mid:?}");

    // 3) 节点可见且选中描边提亮（描边在圆周 d∈[0,2]px 的环带上，圆心保持原色）
    let selected_ring = pixel(&data, bytes_per_row, 141, 128); // 距圆心 13.5px，落在环带
    let selected_center = pixel(&data, bytes_per_row, 128, 128);
    let plain_center = pixel(&data, bytes_per_row, 78, 128);
    assert!(plain_center[3] > 0, "未选中节点未绘制: {plain_center:?}");
    assert!(
        selected_center[3] > 0,
        "选中节点未绘制: {selected_center:?}"
    );
    assert!(selected_ring[3] > 0, "选中环带未绘制: {selected_ring:?}");
    let delta: i32 = selected_ring
        .iter()
        .zip(plain_center.iter())
        .map(|(a, b)| (*a as i32 - *b as i32).abs())
        .sum();
    assert!(
        delta > 30,
        "选中描边未提亮: {selected_ring:?} vs {plain_center:?}"
    );

    // 4) 视口空白角 alpha=0：discard 生效（四边形覆盖区确实被剔除）
    let corner = pixel(&data, bytes_per_row, 10, 240);
    assert_eq!(corner, [0, 0, 0, 0], "背景角意外着色: {corner:?}");

    if let Ok(dir) = std::env::var("ARC_GRAPH_GPU_RENDER_DIR") {
        save_png(&dir, "gpu-smoke", &data, bytes_per_row, size, size);
    }
    println!("PASS: 边/节点/选中描边/剔除像素断言全部通过");
}

/// 快照层通道序回归：`Bgra8Unorm` 直出时字节序必须是 B/G/R/A，
/// 这是 GPUI 图集上屏颜色正确的前提（纯红节点 → 第 3 字节应为 255）。
#[test]
fn snapshot_bgra_channel_order() {
    use arc_graph_gpu::GraphGpuSnapshot;

    let Some(mut snap) = GraphGpuSnapshot::new(64, 64, 1, 1) else {
        println!("SKIP: 无可用 GPU adapter");
        return;
    };
    let node = NodeInstance {
        pos: [0.0, 0.0],
        radius_px: 20.0,
        selected: 0.0,
        color: Vec4([1.0, 0.0, 0.0, 1.0]), // 纯红
        pad: [0.0; 4],
    };
    // render_rgba 返回上一帧结果：第一帧驱动渲染，第二帧取回读。
    snap.render_rgba(
        Camera::new([0.0, 0.0], 30.0),
        Some(&[]),
        Some(std::slice::from_ref(&node)),
    );
    let (data, bpr, w, h, frame_camera) =
        snap.render_rgba(Camera::new([0.0, 0.0], 30.0), None, None);
    assert_eq!((w, h), (64, 64), "回读尺寸不符");
    assert_eq!(
        frame_camera,
        Camera::new([0.0, 0.0], 30.0),
        "回读相机不匹配"
    );
    let center = pixel(&data, bpr, 32, 32);
    assert!(
        center[3] > 200 && center[2] > 200 && center[0] < 56 && center[1] < 56,
        "Bgra8Unorm 字节序错误（期望 B/G/R/A=[低,低,高,高]）: {center:?}"
    );
    println!("PASS: 快照 Bgra8Unorm 通道序正确 {center:?}");
    let changed = Camera::new([100.0, 100.0], 30.0);
    let (frame, actual) = snap.render_bgra_frame_current(changed, None, None);
    assert_eq!(actual, changed);
    assert!(
        frame.buffer().pixels().all(|p| p.0[3] == 0),
        "事件驱动相机变化不得返回旧帧"
    );
    assert!(snap.resize(65, 63));
    let (frame, _) = snap.render_bgra_frame_current(Camera::new([0.0, 0.0], 30.0), None, None);
    assert_eq!(
        frame.buffer().dimensions(),
        (65, 63),
        "非对齐行距打包须正确"
    );
    assert!(frame.buffer().pixels().any(|p| p.0[3] > 200));
}

/// 独立 GPU 原型的分场景帧耗时基准（CPU 提交口径）。
#[test]
#[ignore = "真实 GPU 基准：cargo test -p arc-graph-gpu --release -- --ignored --nocapture bench_gpu_frame_times"]
fn bench_gpu_frame_times() {
    let Some((device, queue, desc)) = adapter_and_device() else {
        println!("SKIP: 无可用 GPU adapter");
        return;
    };
    println!("GPU adapter: {desc}");
    let mut renderer = block_on(GraphRenderer::new(
        device,
        queue,
        TextureFormat::Rgba8Unorm,
        EDGES,
        NODES,
    ));
    let (_texture, view) = renderer.create_offscreen_target(WIDTH, HEIGHT);

    let positions = grid_positions(NODES);
    let pairs = lcg_edges(NODES, EDGES, 0x9E37_79B9_7F4A_7C15);
    let edges = build_edges(&positions, &pairs);
    let nodes = build_nodes(&positions);
    let span = 14.0; // 网格世界尺寸约 14.2，取视图中心
    let mut camera = Camera::new([span / 2.0, span / 2.0], 80.0);
    renderer.set_camera(camera, [WIDTH as f32, HEIGHT as f32]);

    // 预热：提交一次完整内容 + 渲染
    renderer.update_edges(&edges);
    renderer.update_nodes(&nodes);
    renderer.render(&view, CLEAR);

    const WARMUP: usize = 5;
    const ITERS: usize = 90;

    // 场景 1/2：相机平移 / 缩放——只写 32B uniform，内容缓冲零更新
    report(
        "camera_pan",
        measure(
            || {
                camera.pan[0] += 0.01;
                renderer.set_camera(camera, [WIDTH as f32, HEIGHT as f32]);
                renderer.render(&view, CLEAR);
            },
            WARMUP,
            ITERS,
        ),
    );
    report(
        "camera_zoom",
        measure(
            || {
                camera.zoom = (camera.zoom * 1.0005).clamp(20.0, 400.0);
                renderer.set_camera(camera, [WIDTH as f32, HEIGHT as f32]);
                renderer.render(&view, CLEAR);
            },
            WARMUP,
            ITERS,
        ),
    );

    // 场景 3：每帧重建 10,000 条边实例（模拟布局 tick 的最坏路径）
    report(
        "content_edge_rebuild",
        measure(
            || {
                let edges = build_edges(&positions, &pairs);
                renderer.update_edges(&edges);
                renderer.render(&view, CLEAR);
            },
            WARMUP,
            ITERS,
        ),
    );

    // 场景 4：每帧重建 5,000 个节点实例
    report(
        "content_node_rebuild",
        measure(
            || {
                let nodes = build_nodes(&positions);
                renderer.update_nodes(&nodes);
                renderer.render(&view, CLEAR);
            },
            WARMUP,
            ITERS,
        ),
    );

    // 场景 5：内容全量重建（边+节点），布局 tick 期间的最坏总开销
    report(
        "content_full",
        measure(
            || {
                let edges = build_edges(&positions, &pairs);
                let nodes = build_nodes(&positions);
                renderer.update_edges(&edges);
                renderer.update_nodes(&nodes);
                renderer.render(&view, CLEAR);
            },
            WARMUP,
            ITERS,
        ),
    );

    println!("\n口径说明：以上为 CPU 提交耗时（实例重建 + write_buffer + 编码 + submit），");
    println!("不含 GPU 执行与 present；对照 arc-graph PathBuilder 基线（avg ~52-65ms，其中");
    println!("10,000 边 GPUI CPU 分箱 ~26-30ms）。");
}

/// GPUI 集成路径基准（G7 第三步）：快照渲染 → readback → BGRA Frame 的
/// 端到端 CPU 耗时（不含 paint_image 的图集上传与窗口合成）。
///
/// 运行：`cargo test -p arc-graph-gpu --release -- --ignored --nocapture bench_gpui_snapshot_path`
#[test]
#[ignore = "GPUI 集成路径基准：cargo test -p arc-graph-gpu --release -- --ignored --nocapture bench_gpui_snapshot_path"]
fn bench_gpui_snapshot_path() {
    use arc_graph_gpu::GraphGpuSnapshot;

    let Some((_, _, desc)) = adapter_and_device() else {
        println!("SKIP: 无可用 GPU adapter");
        return;
    };
    println!("GPU adapter: {desc}");
    let Some(mut snap) = GraphGpuSnapshot::new(WIDTH, HEIGHT, EDGES, NODES) else {
        println!("SKIP: 设备创建失败");
        return;
    };

    // 与 bench_gpu_frame_times 相同的网格数据（世界尺寸 ~14.2）。
    let positions = grid_positions(NODES);
    let pairs = lcg_edges(NODES, EDGES, 0x9E37_79B9_7F4A_7C15);
    let edges: Vec<EdgeInstance> = pairs
        .iter()
        .map(|&(s, t)| EdgeInstance {
            a: positions[s],
            b: positions[t],
            color: Vec4([0.62, 0.65, 0.70, 0.55]),
            width_px: 1.2,
            pad: [0.0; 3],
        })
        .collect();
    let nodes: Vec<NodeInstance> = positions
        .iter()
        .enumerate()
        .map(|(i, &pos)| NodeInstance {
            pos,
            radius_px: 5.0,
            selected: 0.0,
            color: Vec4(PALETTE[i % PALETTE.len()]),
            pad: [0.0; 4],
        })
        .collect();

    // 预热：内容写入一次（静态图），此后只更新相机。
    snap.render_bgra_frame(Camera::new([7.0, 7.0], 80.0), Some(&edges), Some(&nodes));

    const WARMUP: usize = 5;
    const ITERS: usize = 60;
    let mut camera = Camera::new([7.0, 7.0], 80.0);

    // 场景 A：平移一帧（readback + BGRA 转换 + Frame 构造全链路）
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for i in 0..(WARMUP + ITERS) {
        camera.pan[0] += 0.01;
        let t0 = Instant::now();
        let _frame = snap.render_bgra_frame(camera, None, None);
        let dt = t0.elapsed().as_secs_f64() * 1000.0;
        if i >= WARMUP {
            sum += dt;
            worst = worst.max(dt);
        }
    }
    println!(
        "snapshot_pan  avg {:.2}ms  max {:.2}ms  （readback+BGRA+Frame，不含图集上传）",
        sum / ITERS as f64,
        worst
    );

    // 场景 B：缩放一帧
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for i in 0..(WARMUP + ITERS) {
        camera.zoom = (camera.zoom * 1.0005).clamp(20.0, 400.0);
        let t0 = Instant::now();
        let _frame = snap.render_bgra_frame(camera, None, None);
        let dt = t0.elapsed().as_secs_f64() * 1000.0;
        if i >= WARMUP {
            sum += dt;
            worst = worst.max(dt);
        }
    }
    println!(
        "snapshot_zoom avg {:.2}ms  max {:.2}ms",
        sum / ITERS as f64,
        worst
    );

    // 场景 C：内容全量重建（模拟布局 tick 期间的最坏路径）
    let (mut sum, mut worst) = (0.0f64, 0.0f64);
    for i in 0..(WARMUP + ITERS) {
        let t0 = Instant::now();
        let _frame = snap.render_bgra_frame(camera, Some(&edges), Some(&nodes));
        let dt = t0.elapsed().as_secs_f64() * 1000.0;
        if i >= WARMUP {
            sum += dt;
            worst = worst.max(dt);
        }
    }
    println!(
        "snapshot_full avg {:.2}ms  max {:.2}ms",
        sum / ITERS as f64,
        worst
    );

    println!("\n口径说明：快照路径端到端 CPU 耗时（实例重建[场景C] + 渲染提交 + GPU 等待");
    println!("readback + BGRA 转换），不含 paint_image 图集上传与窗口合成。上屏帧率需在");
    println!("窗口实机测量（gallery 知识图谱页底部 GPU 快路径对照面板）。");
}
