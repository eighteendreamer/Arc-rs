//! 离屏快照渲染器：GPUI 集成层的桥梁。
//!
//! GPUI（gpui-pre 0.3.14）在 Windows/Linux 上没有公开的跨平台自定义 wgpu
//! 绘制回调（`paint_surface` 仅限 Apple 平台），公开上屏通道是
//! `Window::paint_image(Arc<RenderImage>)`（CPU 字节 → 精灵图集）。
//! 因此本集成的绘制路径是：
//!
//! ```text
//! 实例缓冲（内容变化才重写） → wgpu 离屏渲染（BGRA 直出）
//!   → 异步双缓冲回读（copy 提交后不等待，隔帧取映射）
//!   → RenderImage/Frame → paint_image（GPU 纹理按逻辑 bounds 拉伸上屏）
//! ```
//!
//! 与 PathBuilder 路径的对照见 `tests/gpu.rs::bench_gpu_frame_times`。

use crate::{Camera, EdgeInstance, GraphRenderer, NodeInstance};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// 一次异步回读的完整状态：复制命令已提交，等待 GPU 完成后映射。
struct PendingReadback {
    buffer: wgpu::Buffer,
    bytes_per_row: u32,
    width: u32,
    height: u32,
    /// 缓冲内数据对应的渲染相机（回读有 1 帧延迟，需要记录归属）。
    camera: Camera,
}

impl PendingReadback {
    /// 等待映射完成并取出字节（含行距对齐填充）。
    ///
    /// 复制命令在上一帧就已提交，到这里通常早已完成——先非阻塞 poll，
    /// 未完成才退化为同步等待（正常交互路径到不了这一步）。
    fn take(&self, device: &wgpu::Device) -> (Arc<[u8]>, u32, u32, u32) {
        let done = Arc::new(AtomicBool::new(false));
        let flag = done.clone();
        self.buffer
            .map_async(wgpu::MapMode::Read, .., move |result| {
                if let Err(e) = result {
                    eprintln!("arc-graph-gpu: readback 映射失败: {e}");
                }
                flag.store(true, Ordering::Release);
            });
        if !done.load(Ordering::Acquire) {
            let _ = device.poll(wgpu::PollType::Poll);
        }
        if !done.load(Ordering::Acquire) {
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
        }
        let data: Arc<[u8]> = {
            let view = self.buffer.get_mapped_range(..).expect("映射回调已触发");
            view.to_vec().into()
        };
        self.buffer.unmap();
        (data, self.bytes_per_row, self.width, self.height)
    }
}

/// 持有独立 wgpu 设备的离屏快照渲染器（与 GPUI 自身设备互不干扰）。
pub struct GraphGpuSnapshot {
    renderer: GraphRenderer,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// 已提交复制命令、等待完成的读回缓冲（最多 1 个在途）。
    pending: Option<PendingReadback>,
    current_readback: Option<PendingReadback>,
    width: u32,
    height: u32,
}

impl GraphGpuSnapshot {
    /// 创建快照渲染器；本机无可用 GPU adapter / 设备时返回 `None`。
    ///
    /// 离屏目标使用 `Bgra8Unorm`：GPUI 图集上屏正是 BGRX 字节序，
    /// GPU 直接输出 BGRA 可省掉每帧整幅 RGBA→BGRA 的 CPU 转换。
    pub fn new(width: u32, height: u32, max_edges: usize, max_nodes: usize) -> Option<Self> {
        Self::with_format(
            width,
            height,
            max_edges,
            max_nodes,
            wgpu::TextureFormat::Bgra8Unorm,
        )
    }

    /// 指定离屏目标格式创建（测试用 `Rgba8Unorm` 直出 PNG 字节）。
    pub fn with_format(
        width: u32,
        height: u32,
        max_edges: usize,
        max_nodes: usize,
        format: wgpu::TextureFormat,
    ) -> Option<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .ok()?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
        let renderer = pollster::block_on(GraphRenderer::new(
            device, queue, format, max_edges, max_nodes,
        ));
        let (texture, view) = renderer.create_offscreen_target(width.max(1), height.max(1));
        Some(Self {
            renderer,
            texture,
            view,
            pending: None,
            current_readback: None,
            width: width.max(1),
            height: height.max(1),
        })
    }

    /// 仅上传实例，不为预热执行整帧渲染与回读。
    pub fn update_instances(&mut self, edges: &[EdgeInstance], nodes: &[NodeInstance]) {
        self.renderer.update_edges(edges);
        self.renderer.update_nodes(nodes);
        self.pending = None;
    }

    /// 当前离屏目标尺寸（像素）。
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// 尺寸变化时重建离屏目标；返回是否发生重建。
    ///
    /// 重建会丢弃在途回读（新帧覆盖旧帧，旧帧作废即可）。
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return false;
        }
        let (texture, view) = self.renderer.create_offscreen_target(width, height);
        self.texture = texture;
        self.view = view;
        self.pending = None;
        self.current_readback = None;
        self.width = width;
        self.height = height;
        true
    }

    /// 渲染一帧并回读 BGRA 字节（`Bgra8Unorm` 目标，可直接供
    /// `image::Frame`/GPUI 图集使用，无需通道交换）。
    ///
    /// `edges` / `nodes` 为 `Some` 时重写实例缓冲（内容/布局变化）；
    /// 为 `None` 时跳过缓冲写入，只更新相机（平移/缩放仍会重新光栅化）。
    /// 返回 `(BGRA 数据, 行距字节数, 宽, 高, 数据对应相机)`，
    /// 行距含 256 字节对齐填充。
    ///
    /// 返回的是**上一帧**的渲染结果（异步回读，UI 线程不等本帧 GPU），
    /// 末位相机即返回数据实际对应的相机；仅在首帧或 resize 后多等一次
    /// 以避免空白闪烁（此时数据相机 == 当前相机）。
    pub fn render_rgba(
        &mut self,
        camera: Camera,
        edges: Option<&[EdgeInstance]>,
        nodes: Option<&[NodeInstance]>,
    ) -> (Arc<[u8]>, u32, u32, u32, Camera) {
        self.renderer
            .set_camera(camera, [self.width as f32, self.height as f32]);
        if let Some(e) = edges {
            self.renderer.update_edges(e);
        }
        if let Some(n) = nodes {
            self.renderer.update_nodes(n);
        }
        self.renderer.render(&self.view, wgpu::Color::TRANSPARENT);
        let (device, queue) = self.renderer.device_queue();

        // 上一帧的在途回读此刻大概率已完成；取出（无在途时同步取当前帧）。
        let completed = match self.pending.take() {
            Some(p) => {
                let data_camera = p.camera;
                let r = p.take(device);
                (r.0, r.1, r.2, r.3, data_camera)
            }
            None => {
                let p = Self::submit_copy(
                    device,
                    queue,
                    &self.texture,
                    self.width,
                    self.height,
                    camera,
                )
                .take(device);
                (p.0, p.1, p.2, p.3, camera)
            }
        };
        // 为本帧提交新的复制命令（下一帧再取）。
        self.pending = Some(Self::submit_copy(
            device,
            queue,
            &self.texture,
            self.width,
            self.height,
            camera,
        ));
        completed
    }

    /// 把当前离屏纹理复制进新建的 MAP_READ 缓冲并提交（不等待）。
    fn submit_copy(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        width: u32,
        height: u32,
        camera: Camera,
    ) -> PendingReadback {
        let readback = Self::create_readback(device, width, height, camera);
        Self::copy_into(device, queue, texture, &readback);
        readback
    }

    fn create_readback(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        camera: Camera,
    ) -> PendingReadback {
        let bytes_per_row = width.div_ceil(64) * 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("arc-graph-gpu.readback"),
            size: (bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        PendingReadback {
            buffer,
            bytes_per_row,
            width,
            height,
            camera,
        }
    }

    fn copy_into(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        readback: &PendingReadback,
    ) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("arc-graph-gpu.readback-enc"),
        });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(readback.bytes_per_row),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: readback.width,
                height: readback.height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));
    }

    /// 事件驱动入口：同步取当前相机结果，不依赖下一帧冲刷旧信箱。
    /// 每次仅提交一次回读；与逐帧异步入口互斥使用。
    pub fn render_bgra_frame_current(
        &mut self,
        camera: Camera,
        edges: Option<&[EdgeInstance]>,
        nodes: Option<&[NodeInstance]>,
    ) -> (image::Frame, Camera) {
        self.pending = None;
        self.renderer
            .set_camera(camera, [self.width as f32, self.height as f32]);
        if let Some(edges) = edges {
            self.renderer.update_edges(edges);
        }
        if let Some(nodes) = nodes {
            self.renderer.update_nodes(nodes);
        }
        self.renderer.render(&self.view, wgpu::Color::TRANSPARENT);
        let (device, queue) = self.renderer.device_queue();
        let readback = self
            .current_readback
            .get_or_insert_with(|| Self::create_readback(device, self.width, self.height, camera));
        readback.camera = camera;
        Self::copy_into(device, queue, &self.texture, readback);
        let (data, stride, width, height) = readback.take(device);
        (pack_frame(&data, stride, width, height), camera)
    }

    /// 渲染一帧并构造 GPUI 可直接 `paint_image` 上屏的 `Frame`。
    ///
    /// 目标格式为 `Bgra8Unorm` 时 GPU 直出 BGRA，无需 CPU 通道交换。
    /// `edges` / `nodes` 语义同 [`Self::render_rgba`]；返回末位为
    /// **帧数据实际对应的相机**（异步回读时落后一帧）。
    pub fn render_bgra_frame(
        &mut self,
        camera: Camera,
        edges: Option<&[EdgeInstance]>,
        nodes: Option<&[NodeInstance]>,
    ) -> (image::Frame, Camera) {
        let (data, bytes_per_row, width, height, data_camera) =
            self.render_rgba(camera, edges, nodes);
        (pack_frame(&data, bytes_per_row, width, height), data_camera)
    }
}

fn pack_frame(data: &[u8], stride: u32, width: u32, height: u32) -> image::Frame {
    let mut packed = Vec::with_capacity((width * height * 4) as usize);
    for row in data.chunks_exact(stride as usize).take(height as usize) {
        packed.extend_from_slice(&row[..(width * 4) as usize]);
    }
    image::Frame::new(image::RgbaImage::from_raw(width, height, packed).expect("回读尺寸匹配"))
}
