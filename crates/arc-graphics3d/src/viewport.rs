//! Viewport3D：arc-graphics3d 的 GPUI 集成层。
//!
//! 与 arc-graph-gpu 的 `GraphGpuSnapshot` 同一条上屏通道（gpui-pre 0.3.14 在
//! Windows/Linux 上的公开 GPU 结果通道是 `paint_image(RenderImage)`）：
//!
//! ```text
//! 场景状态 → 按变更渲染（Bgra8Unorm）→ 复用 MAP_READ 缓冲同步回读
//!   → 缓存 Arc 像素 → Frame → RenderImage → paint_image
//! ```
//!
//! 本层不做交互（拖拽/滚轮由 UI 控件负责），只提供
//! `set_scene` → `render_bgra_frame` 的按需快照接口。

use crate::{Camera3d, DirectionalLight, Instance3d, Mesh3d, Renderer3d};
use std::sync::Arc;

/// 可复用回读缓冲：仅尺寸变化重新分配，映射完成后解除映射。
struct PendingReadback {
    buffer: wgpu::Buffer,
    bytes_per_row: u32,
    width: u32,
    height: u32,
}

impl PendingReadback {
    /// 等待本次映射完成并取出含行距填充的字节；unmap 后复用缓冲。
    /// 此路径同步等待 GPU，静态状态由上层缓存避免进入。
    fn take(&self, device: &wgpu::Device) -> (Arc<[u8]>, u32, u32, u32) {
        use std::sync::atomic::{AtomicBool, Ordering};
        let done = Arc::new(AtomicBool::new(false));
        let flag = done.clone();
        self.buffer
            .map_async(wgpu::MapMode::Read, .., move |result| {
                if let Err(e) = result {
                    eprintln!("arc-graphics3d: readback 映射失败: {e}");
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

/// 持有独立 wgpu 设备的 3D 快照渲染器（与 GPUI 自身设备互不干扰）。
pub struct Viewport3d {
    renderer: Renderer3d,
    texture: wgpu::Texture,
    color_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    readback: Option<PendingReadback>,
    cached: Option<Arc<[u8]>>,
    rendered_frames: u64,
    last_view: Option<(Camera3d, DirectionalLight)>,
    width: u32,
    height: u32,
    clear: wgpu::Color,
}

impl Viewport3d {
    /// 创建快照渲染器；本机无可用 GPU adapter / 设备时返回 `None`。
    ///
    /// 离屏目标使用 `Bgra8Unorm`：GPUI 图集上屏正是 BGRX 字节序，
    /// GPU 直接输出 BGRA 可省掉每帧整幅 RGBA→BGRA 的 CPU 转换。
    /// 注意引擎内部按**线性**颜色计算后由 Unorm 格式直写（与
    /// arc-graph-gpu 同一约定），`Rgba8UnormSrgb` 仅用于像素级验收。
    pub fn new(width: u32, height: u32, mesh: &Mesh3d, max_instances: usize) -> Option<Self> {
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
        let renderer = pollster::block_on(Renderer3d::new(
            device,
            queue,
            wgpu::TextureFormat::Bgra8Unorm,
            mesh,
            max_instances,
        ));
        let (texture, color_view, depth_view) =
            renderer.create_offscreen_target(width.max(1), height.max(1));
        Some(Self {
            renderer,
            texture,
            color_view,
            depth_view,
            readback: None,
            cached: None,
            rendered_frames: 0,
            last_view: None,
            width: width.max(1),
            height: height.max(1),
            clear: wgpu::Color::TRANSPARENT,
        })
    }

    /// 更换场景资源后清除旧回读，失败保持原场景。
    pub fn set_scene(&mut self, scene: &crate::Scene3d) -> Result<(), String> {
        self.renderer.set_scene(scene)?;
        self.cached = None;
        Ok(())
    }

    /// 多网格场景的对象编辑；与单网格 instances 参数互斥使用。
    pub fn update_scene_objects(&mut self, objects: &[crate::Object3d]) -> Result<(), String> {
        self.renderer.update_scene_objects(objects)?;
        self.cached = None;
        Ok(())
    }

    /// 背景清空色（线性 0..1）。默认透明，让 GPUI 背景透出。
    pub fn set_clear(&mut self, rgb: [f64; 3]) {
        self.cached = None;
        self.clear = wgpu::Color {
            r: rgb[0],
            g: rgb[1],
            b: rgb[2],
            a: 1.0,
        };
    }

    /// 当前离屏目标尺寸（像素）。
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// 尺寸变化时重建离屏目标；返回是否发生重建。
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        let width = width.max(1);
        let height = height.max(1);
        if width == self.width && height == self.height {
            return false;
        }
        let (texture, color_view, depth_view) =
            self.renderer.create_offscreen_target(width, height);
        self.texture = texture;
        self.color_view = color_view;
        self.depth_view = depth_view;
        self.readback = None;
        self.cached = None;
        self.width = width;
        self.height = height;
        true
    }

    /// 渲染一帧。`instances` 为 `Some` 时重写实例缓冲（场景变化）；
    /// 相机/光源与内容均不变时直接返回缓存，不再提交 GPU 工作。
    ///
    /// 相机、光源、实例、背景或尺寸变化时同步返回当前帧，保证点击拾取与显示一致；
    /// 状态不变时复用上一帧回读。此快照通道可能等待 GPU，并非零拷贝。
    pub fn render_bgra(
        &mut self,
        camera: Camera3d,
        light: DirectionalLight,
        instances: Option<&[Instance3d]>,
    ) -> (Arc<[u8]>, u32, u32, u32) {
        // 事件驱动视口不能假定还会再画一帧；旧信箱帧会让点击/变换最后一帧滞后。
        if instances.is_some() || self.last_view != Some((camera, light)) {
            self.cached = None;
        }
        if let Some(data) = &self.cached {
            return (
                data.clone(),
                self.width.div_ceil(64) * 256,
                self.width,
                self.height,
            );
        }
        self.last_view = Some((camera, light));
        let aspect = self.width as f32 / self.height as f32;
        self.renderer.set_camera(camera, light, aspect);
        if let Some(list) = instances {
            self.renderer.update_instances(list);
        }
        // 视锥剔除只是少画不可见对象，AABB 测试保守，画面与全量绘制一致。
        let frustum = self.renderer.frustum(camera, aspect);
        self.renderer.render_visible(
            &self.color_view,
            &self.depth_view,
            self.clear,
            Some(&frustum),
        );
        let (device, queue) = self.renderer.device_queue();

        let readback = self
            .readback
            .get_or_insert_with(|| Self::create_readback(device, self.width, self.height));
        Self::submit_copy(device, queue, &self.texture, readback);
        let completed = readback.take(device);
        self.cached = Some(completed.0.clone());
        self.rendered_frames += 1;
        completed
    }

    /// 实际 GPU 渲染/回读次数，缓存命中不递增。
    pub fn rendered_frames(&self) -> u64 {
        self.rendered_frames
    }

    /// 渲染一帧并打包成 GPUI `paint_image` 可直接使用的 `image::Frame`。
    pub fn render_bgra_frame(
        &mut self,
        camera: Camera3d,
        light: DirectionalLight,
        instances: Option<&[Instance3d]>,
    ) -> image::Frame {
        let (data, bytes_per_row, width, height) = self.render_bgra(camera, light, instances);
        let mut packed = Vec::with_capacity(width as usize * height as usize * 4);
        for row in data
            .chunks_exact(bytes_per_row as usize)
            .take(height as usize)
        {
            packed.extend_from_slice(&row[..width as usize * 4]);
        }
        let buffer =
            image::RgbaImage::from_raw(width, height, packed).expect("回读字节量与尺寸不匹配");
        image::Frame::new(buffer)
    }

    /// 只在首次回读或尺寸改变时分配；映射结束后 unmap，下次复用。
    fn create_readback(device: &wgpu::Device, width: u32, height: u32) -> PendingReadback {
        let bytes_per_row = width.div_ceil(64) * 256;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("arc-graphics3d.readback"),
            size: (bytes_per_row * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        PendingReadback {
            buffer: readback,
            bytes_per_row,
            width,
            height,
        }
    }

    fn submit_copy(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texture: &wgpu::Texture,
        readback: &PendingReadback,
    ) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("arc-graphics3d.readback-enc"),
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
}
