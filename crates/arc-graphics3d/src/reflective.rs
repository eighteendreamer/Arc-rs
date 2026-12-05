//! ReflectiveCard 原生GPU材质，参考 React Bits © David Haz，MIT + Commons Clause。
//! 单全屏三角形反向投影；反光、文字、圆角共享同一平面。结果BGRA回读并非零拷贝。
use std::sync::Arc;
use wgpu::util::DeviceExt;

#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct ReflectiveParams {
    pub size: [f32; 4],
    pub pose: [f32; 4],
    pub material: [f32; 4],
    pub effects: [f32; 4],
    pub light: [f32; 4],
    pub tint: [f32; 4],
    pub source: [f32; 4],
}
impl Default for ReflectiveParams {
    fn default() -> Self {
        Self {
            size: [320., 500., 24., 64.],
            pose: [0., 0., 1., 0.],
            material: [1., 0.3, 6., 1.],
            effects: [0.6, 1., 1., 3.],
            light: [0., 0., 0., 0.],
            tint: [1., 1., 1., 0.],
            source: [0., 1., 0.5, 1.],
        }
    }
}
/// RGBA8（非预乘）纹理；调用者保留 revision，避免静态内容重复上传。
#[derive(Clone)]
pub struct ReflectiveTexture {
    pub width: u32,
    pub height: u32,
    pub rgba: Arc<[u8]>,
}
impl ReflectiveTexture {
    pub fn new(width: u32, height: u32, rgba: impl Into<Arc<[u8]>>) -> Result<Self, String> {
        let rgba = rgba.into();
        if width == 0
            || height == 0
            || width > 4096
            || height > 4096
            || rgba.len() != width as usize * height as usize * 4
        {
            return Err("反射纹理尺寸或字节量无效（上限4096）".into());
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }
}
pub struct ReflectiveRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ink: wgpu::Texture,
    env: wgpu::Texture,
    target: wgpu::Texture,
    readback: wgpu::Buffer,
    dimensions: (u32, u32),
    stride: u32,
    revisions: (u64, u64),
    key: Option<ReflectiveParams>,
    cached: Option<Arc<[u8]>>,
}
impl ReflectiveRenderer {
    pub fn new() -> Result<Self, String> {
        Self::with_shader(include_str!("reflective.wgsl"))
    }
    // 共享离屏纹理、回读和缓存链路；不同平面材质仅替换着色器。
    pub(crate) fn with_shader(shader_source: &str) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| e.to_string())?;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("arc.reflective"),
            source: wgpu::ShaderSource::Wgsl(shader_source.into()),
        });
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("arc.reflective.params"),
            contents: bytemuck::bytes_of(&ReflectiveParams::default()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let texture_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("arc.reflective.layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                texture_entry(1),
                texture_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("arc.reflective.pipeline-layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("arc.reflective.pipeline"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Bgra8Unorm,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("arc.reflective.sampler"),
            address_mode_u: wgpu::AddressMode::MirrorRepeat,
            address_mode_v: wgpu::AddressMode::MirrorRepeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let ink = Self::texture(&device, 1, 1);
        let env = Self::texture(&device, 1, 1);
        let (target, readback, stride) = Self::output(&device, 1, 1);
        Ok(Self {
            device,
            queue,
            pipeline,
            uniform,
            layout,
            sampler,
            ink,
            env,
            target,
            readback,
            stride,
            dimensions: (1, 1),
            revisions: (u64::MAX, u64::MAX),
            key: None,
            cached: None,
        })
    }
    fn texture(device: &wgpu::Device, w: u32, h: u32) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("arc.reflective.input"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        })
    }
    fn output(device: &wgpu::Device, w: u32, h: u32) -> (wgpu::Texture, wgpu::Buffer, u32) {
        let stride = w.div_ceil(64) * 256;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("arc.reflective.output"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("arc.reflective.readback"),
            size: stride as u64 * h as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        (target, buffer, stride)
    }
    fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &mut wgpu::Texture,
        frame: &ReflectiveTexture,
    ) {
        if target.width() != frame.width || target.height() != frame.height {
            *target = Self::texture(device, frame.width, frame.height);
        }
        queue.write_texture(
            target.as_image_copy(),
            &frame.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(frame.width * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: frame.width,
                height: frame.height,
                depth_or_array_layers: 1,
            },
        );
    }
    /// revisions 只在对应纹理内容改变时递增；输出包含padding和投影后的透明区。
    pub fn render(
        &mut self,
        p: ReflectiveParams,
        ink: &ReflectiveTexture,
        env: Option<&ReflectiveTexture>,
        revisions: (u64, u64),
    ) -> Result<(Arc<[u8]>, u32, u32), String> {
        if bytemuck::cast_slice::<_, f32>(&[p])
            .iter()
            .any(|v| !v.is_finite())
        {
            return Err("材质参数包含非有限值".into());
        }
        let scale = p.source[3].clamp(0.25, 2.);
        let w = ((p.size[0] + 2. * p.size[3]) * scale)
            .round()
            .clamp(1., 4096.) as u32;
        let h = ((p.size[1] + 2. * p.size[3]) * scale)
            .round()
            .clamp(1., 4096.) as u32;
        if self.revisions == revisions
            && self.key == Some(p)
            && let Some(cached) = &self.cached
        {
            return Ok((cached.clone(), w, h));
        }
        if self.dimensions != (w, h) {
            (self.target, self.readback, self.stride) = Self::output(&self.device, w, h);
            self.dimensions = (w, h);
        }
        if self.revisions.0 != revisions.0 {
            Self::upload(&self.device, &self.queue, &mut self.ink, ink);
        }
        if self.revisions.1 != revisions.1
            && let Some(env) = env
        {
            Self::upload(&self.device, &self.queue, &mut self.env, env);
        }
        self.revisions = revisions;
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&p));
        let iv = self.ink.create_view(&Default::default());
        let ev = self.env.create_view(&Default::default());
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("arc.reflective.bind"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&iv),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&ev),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let view = self.target.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("arc.reflective.pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.stride),
                    rows_per_image: None,
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        self.readback.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = tx.send(r);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let view = self
            .readback
            .get_mapped_range(..)
            .map_err(|e| e.to_string())?;
        let mut packed = Vec::with_capacity((w * h * 4) as usize);
        for row in view.chunks_exact(self.stride as usize).take(h as usize) {
            packed.extend_from_slice(&row[..w as usize * 4]);
        }
        drop(view);
        self.readback.unmap();
        let packed: Arc<[u8]> = packed.into();
        self.cached = Some(packed.clone());
        self.key = Some(p);
        Ok((packed, w, h))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reflective_texture_validation() {
        assert!(ReflectiveTexture::new(0, 1, vec![]).is_err());
        assert!(ReflectiveTexture::new(2, 2, vec![0; 16]).is_ok());
    }
    #[test]
    fn reflective_gpu_pixels_and_cache() {
        let mut renderer = ReflectiveRenderer::new()
            .expect("GPU adapter required for reflective shader validation");
        let ink = ReflectiveTexture::new(1, 1, vec![0; 4]).unwrap();
        let mut p = ReflectiveParams {
            size: [96., 144., 16., 24.],
            source: [0., 1., 0.5, 0.5],
            ..Default::default()
        };
        let (a, w, h) = renderer.render(p, &ink, None, (1, 0)).unwrap();
        assert_eq!(a.len(), (w * h * 4) as usize);
        assert!(a.chunks_exact(4).any(|c| c[3] == 255));
        assert_eq!(a[3], 0);
        let (b, _, _) = renderer.render(p, &ink, None, (1, 0)).unwrap();
        assert!(Arc::ptr_eq(&a, &b));
        p.light[3] = 1.;
        let (c, _, _) = renderer.render(p, &ink, None, (1, 0)).unwrap();
        assert_ne!(a, c);
        p.pose[1] = 0.2;
        let (d, _, _) = renderer.render(p, &ink, None, (1, 0)).unwrap();
        assert_ne!(c, d);
    }
}
