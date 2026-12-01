//! 图谱主体的 GPU 快速绘制原型实现。
//!
//! 与 arc-graph（GPUI `PathBuilder` 路径）的关键差异：
//! 1. 边/节点是**实例化绘制**：CPU 只维护每个图元一份实例数据（48 字节/条），
//!    顶点着色器负责展开成四边形；无逐顶点 CPU 工作、无路径构建、无 CPU 分箱。
//! 2. **内容与相机分离**：平移/缩放只改写 32 字节相机 uniform；
//!    实例缓冲仅在布局（内容）变化时整体重写。
//! 3. 每条边独立 draw instance，天然没有 `PathBuilder` 多边合一路径的
//!    奇偶填充互相挖空问题（view.rs 中已用 NonZero 规则规避，这里从根上消除）。

use wgpu::util::DeviceExt;

/// 视口相机：内容与相机分离的核心状态。
///
/// `pan` 是视口中心对应的世界坐标（y 向下，与 arc-graph/GPUI 一致）；
/// `zoom` 是世界单位 → 屏幕像素的比例。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub pan: [f32; 2],
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pan: [0.0, 0.0],
            zoom: 1.0,
        }
    }
}

impl Camera {
    pub fn new(pan: [f32; 2], zoom: f32) -> Self {
        Self { pan, zoom }
    }
}

/// 16 字节对齐的 vec4：匹配 WGSL `vec4<f32>` 的对齐要求。
/// （Rust 原生 `[f32; 4]` 对齐只有 4，会导致字段偏移与 WGSL 错位。）
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vec4(pub [f32; 4]);

/// 相机 uniform，与 WGSL `struct Camera` 逐字节对应（32 字节）。
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniform {
    scale_offset: [f32; 4], // [zoom, zoom, pan_x, pan_y]
    viewport: [f32; 4],     // [宽 px, 高 px, 未用, 未用]
}

/// 一条边的实例数据，与 WGSL `struct EdgeInstanceData` 对齐（48 字节/条）。
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct EdgeInstance {
    /// 世界坐标起点
    pub a: [f32; 2],
    /// 世界坐标终点
    pub b: [f32; 2],
    /// RGBA（0..1）
    pub color: Vec4,
    /// 线宽（屏幕像素，缩放不变）
    pub width_px: f32,
    /// 填充到 WGSL 结构体 48 字节布局（Pod 不允许隐式 padding）
    pub pad: [f32; 3],
}

/// 一个节点的实例数据，与 WGSL `struct NodeInstanceData` 对齐（48 字节/个）。
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct NodeInstance {
    /// 世界坐标圆心
    pub pos: [f32; 2],
    /// 半径（屏幕像素，缩放不变）
    pub radius_px: f32,
    /// 是否选中（>0.5 视为选中，绘制 2px 亮色描边）
    pub selected: f32,
    /// RGBA（0..1）
    pub color: Vec4,
    /// 填充到 WGSL 结构体 48 字节布局（Pod 不允许隐式 padding）
    pub pad: [f32; 4],
}

const SHADERS: &str = r#"
// 相机：内容与相机分离的关键——平移/缩放只改写这 32 字节。
struct Camera {
    scale_offset: vec4<f32>, // [zoom, zoom, pan_x, pan_y]
    viewport: vec4<f32>,     // [宽 px, 高 px, 未用, 未用]
};
@group(0) @binding(0) var<uniform> camera: Camera;

fn world_to_screen(p: vec2<f32>) -> vec2<f32> {
    let half = camera.viewport.xy * 0.5;
    return (p - camera.scale_offset.zw) * camera.scale_offset.xy + half;
}

fn screen_to_ndc(p: vec2<f32>) -> vec4<f32> {
    let ndc = vec2<f32>(
        p.x / camera.viewport.x * 2.0 - 1.0,
        1.0 - p.y / camera.viewport.y * 2.0,
    );
    return vec4<f32>(ndc, 0.0, 1.0);
}

// ---- 边：每实例展开为带圆帽的 2 三角形四边形 ----
struct EdgeInstanceData {
    a: vec2<f32>,
    b: vec2<f32>,
    color: vec4<f32>,
    width_px: f32,
};
@group(1) @binding(0) var<storage, read> edges: array<EdgeInstanceData>;

struct EdgeOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) shape: vec4<f32>, // [沿边距离, 垂直偏移, 线段长, 半宽]
};

@vertex
fn vs_edge(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> EdgeOut {
    let e = edges[iid];
    let a = world_to_screen(e.a);
    let b = world_to_screen(e.b);
    let d = b - a;
    let seg_len = length(d);
    var dir = vec2<f32>(1.0, 0.0);
    if (seg_len > 1e-6) {
        dir = d / seg_len;
    }
    let perp = vec2<f32>(-dir.y, dir.x);
    let half_w = e.width_px * 0.5 + 0.5;
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, -1.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(1.0, -1.0),
    );
    let c = corners[vid];
    let along = mix(-half_w, seg_len + half_w, c.x);
    let p = a - dir * half_w + dir * (along + half_w) + perp * (half_w * c.y);
    var out: EdgeOut;
    out.pos = screen_to_ndc(p);
    out.color = e.color;
    out.shape = vec4<f32>(along, c.y * half_w, seg_len, half_w);
    return out;
}

@fragment
fn fs_edge(in: EdgeOut) -> @location(0) vec4<f32> {
    // 圆帽：到线段本体的距离超过半宽则丢弃
    let cap_x = clamp(in.shape.x, 0.0, in.shape.z);
    let dvec = vec2<f32>(in.shape.x - cap_x, in.shape.y);
    let d = length(dvec);
    if (d > in.shape.w) {
        discard;
    }
    return in.color;
}

// ---- 节点：每实例展开为圆点四边形，选中时加 2px 亮色描边 ----
// 字段布局与 Rust NodeInstance 逐字节一致：pos@0 radius@8 selected@12 color@16 pad@32
struct NodeInstanceData {
    pos: vec2<f32>,
    radius_px: f32,
    selected: f32,
    color: vec4<f32>,
    pad: array<f32, 4>,
};
@group(1) @binding(0) var<storage, read> nodes: array<NodeInstanceData>;

struct NodeOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) shape: vec4<f32>, // [局部 x, 局部 y, 半径, 选中标志]
};

@vertex
fn vs_node(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> NodeOut {
    let n = nodes[iid];
    let center = world_to_screen(n.pos);
    let ring_pad = select(0.0, 3.0, n.selected > 0.5);
    let half = n.radius_px + ring_pad;
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(-1.0, 1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(1.0, -1.0),
    );
    let c = corners[vid];
    let p = center + c * half;
    var out: NodeOut;
    out.pos = screen_to_ndc(p);
    out.color = n.color;
    out.shape = vec4<f32>(c.x * half, c.y * half, n.radius_px, n.selected);
    return out;
}

@fragment
fn fs_node(in: NodeOut) -> @location(0) vec4<f32> {
    // d 为到圆周的有符号距离（<0 在圆内）
    let d = length(in.shape.xy) - in.shape.z;
    if (in.shape.w > 0.5) {
        if (d > 2.0) {
            discard;
        }
        // 选中描边：向白色提亮原色，避免在原型里硬编码主题色
        let ring = step(0.0, d);
        let bright = vec3<f32>(1.0) - (vec3<f32>(1.0) - in.color.rgb) * 0.35;
        return vec4<f32>(mix(in.color.rgb, bright, ring), mix(in.color.a, 1.0, ring));
    }
    if (d > 0.0) {
        discard;
    }
    return in.color;
}
"#;

/// 图谱主体的 GPU 绘制器（原型）。
///
/// 通过 `update_edges` / `update_nodes` 提交内容，`set_camera` 提交相机；
/// `render` 编码两次实例化 draw call 并提交命令缓冲。
pub struct GraphRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    target_format: wgpu::TextureFormat,
    edge_pipeline: wgpu::RenderPipeline,
    node_pipeline: wgpu::RenderPipeline,
    camera_buf: wgpu::Buffer,
    camera_bg: wgpu::BindGroup,
    edge_buf: wgpu::Buffer,
    node_buf: wgpu::Buffer,
    edge_bg: wgpu::BindGroup,
    node_bg: wgpu::BindGroup,
    max_edges: u32,
    max_nodes: u32,
    edge_count: u32,
    node_count: u32,
}

impl GraphRenderer {
    /// 创建绘制器。`format` 为目标纹理（或未来 GPUI surface）的格式。
    pub async fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        max_edges: usize,
        max_nodes: usize,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("arc-graph-gpu.shaders"),
            source: wgpu::ShaderSource::Wgsl(SHADERS.into()),
        });

        let camera_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("arc-graph-gpu.camera-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(32),
                },
                count: None,
            }],
        });
        let instance_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("arc-graph-gpu.instance-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(48),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("arc-graph-gpu.layout"),
            bind_group_layouts: &[Some(&camera_bgl), Some(&instance_bgl)],
            immediate_size: 0,
        });

        let blend = wgpu::BlendState::ALPHA_BLENDING;
        let make_pipeline = |label: &'static str, entry_vs, entry_fs| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(entry_vs),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry_fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let edge_pipeline = make_pipeline("arc-graph-gpu.edge-pipeline", "vs_edge", "fs_edge");
        let node_pipeline = make_pipeline("arc-graph-gpu.node-pipeline", "vs_node", "fs_node");

        let camera_uniform = CameraUniform {
            scale_offset: [1.0, 1.0, 0.0, 0.0],
            viewport: [1.0, 1.0, 0.0, 0.0],
        };
        let camera_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("arc-graph-gpu.camera-buf"),
            contents: bytemuck::bytes_of(&camera_uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let camera_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("arc-graph-gpu.camera-bg"),
            layout: &camera_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buf.as_entire_binding(),
            }],
        });

        let edge_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("arc-graph-gpu.edge-buf"),
            size: (max_edges * std::mem::size_of::<EdgeInstance>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let node_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("arc-graph-gpu.node-buf"),
            size: (max_nodes * std::mem::size_of::<NodeInstance>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let edge_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("arc-graph-gpu.edge-bg"),
            layout: &instance_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: edge_buf.as_entire_binding(),
            }],
        });
        let node_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("arc-graph-gpu.node-bg"),
            layout: &instance_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: node_buf.as_entire_binding(),
            }],
        });

        Self {
            device,
            queue,
            target_format: format,
            edge_pipeline,
            node_pipeline,
            camera_buf,
            camera_bg,
            edge_buf,
            node_buf,
            edge_bg,
            node_bg,
            max_edges: max_edges as u32,
            max_nodes: max_nodes as u32,
            edge_count: 0,
            node_count: 0,
        }
    }

    /// 更新全部边实例（内容变化时调用；每帧调用即每帧重写，代价见基准）。
    pub fn update_edges(&mut self, edges: &[EdgeInstance]) {
        assert!(edges.len() <= self.max_edges as usize, "边数量超出容量");
        self.queue
            .write_buffer(&self.edge_buf, 0, bytemuck::cast_slice(edges));
        self.edge_count = edges.len() as u32;
    }

    /// 更新全部节点实例（内容变化时调用）。
    pub fn update_nodes(&mut self, nodes: &[NodeInstance]) {
        assert!(nodes.len() <= self.max_nodes as usize, "节点数量超出容量");
        self.queue
            .write_buffer(&self.node_buf, 0, bytemuck::cast_slice(nodes));
        self.node_count = nodes.len() as u32;
    }

    /// 只更新相机（平移/缩放）：一次 32 字节 uniform 写入。
    /// 视口尺寸变化时也走这里。
    pub fn set_camera(&mut self, camera: Camera, viewport_px: [f32; 2]) {
        let uniform = CameraUniform {
            scale_offset: [camera.zoom, camera.zoom, camera.pan[0], camera.pan[1]],
            viewport: [viewport_px[0], viewport_px[1], 0.0, 0.0],
        };
        self.queue
            .write_buffer(&self.camera_buf, 0, bytemuck::bytes_of(&uniform));
    }

    /// 编码并提交一次绘制（边先、节点后）。
    pub fn render(&self, view: &wgpu::TextureView, clear_color: wgpu::Color) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("arc-graph-gpu.frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("arc-graph-gpu.pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if self.edge_count > 0 {
                pass.set_pipeline(&self.edge_pipeline);
                pass.set_bind_group(0, &self.camera_bg, &[]);
                pass.set_bind_group(1, &self.edge_bg, &[]);
                pass.draw(0..6, 0..self.edge_count);
            }
            if self.node_count > 0 {
                pass.set_pipeline(&self.node_pipeline);
                pass.set_bind_group(0, &self.camera_bg, &[]);
                pass.set_bind_group(1, &self.node_bg, &[]);
                pass.draw(0..6, 0..self.node_count);
            }
        }
        self.queue.submit(Some(encoder.finish()));
    }

    /// 供离屏测试用的设备/队列访问。
    pub fn device_queue(&self) -> (&wgpu::Device, &wgpu::Queue) {
        (&self.device, &self.queue)
    }

    /// 创建离屏渲染目标（RENDER_ATTACHMENT | COPY_SRC）。
    pub fn create_offscreen_target(
        &self,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("arc-graph-gpu.offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }
}

/// 读取离屏纹理为 RGBA8 字节（含 256 字节行距对齐填充），供像素级验收与 PNG 输出。
///
/// 返回 `(数据, 行距字节数)`。
pub fn capture_rgba(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
) -> (Vec<u8>, u32) {
    let bytes_per_row = width.div_ceil(64) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("arc-graph-gpu.readback"),
        size: (bytes_per_row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("arc-graph-gpu.readback-enc"),
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("读取回传失败");
    let mapped = slice.get_mapped_range().expect("映射回传缓冲失败");
    let data = mapped.to_vec();
    drop(mapped); // 必须先释放映射视图才能 unmap
    readback.unmap();
    (data, bytes_per_row)
}
