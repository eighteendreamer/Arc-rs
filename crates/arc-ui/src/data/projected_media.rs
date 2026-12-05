//! GPUI 与共享透视图片材质的桥接。GPU初始化、上传与回读不阻塞界面线程。
use arc_graphics3d::{ProjectedImageParams, ProjectedImageRenderer, ReflectiveTexture};
use gpui_kit::{
    App, Bounds, ElementId, Entity, Pixels, RenderImage, Window, bounds, point, px, size,
};
use std::sync::{Arc, Mutex};

type Renderer = Arc<Mutex<Option<Result<ProjectedImageRenderer, String>>>>;
#[derive(Default)]
pub(super) struct ProjectedMedia {
    busy: bool,
    source: Option<Arc<RenderImage>>,
    last: Option<ProjectedImageParams>,
    image: Option<Arc<RenderImage>>,
    failed: bool,
    renderer: Renderer,
    texture: Arc<Mutex<Option<(u64, ReflectiveTexture)>>>,
}
impl ProjectedMedia {
    pub fn state(id: ElementId, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let renderer: Renderer = window
            .use_keyed_state("arc-projected-media-renderer", cx, |_, _| {
                Arc::new(Mutex::new(None))
            })
            .read(cx)
            .clone();
        window.use_keyed_state(id, cx, |_, _| Self {
            renderer,
            ..Default::default()
        })
    }
    pub fn paint(
        state: &Entity<Self>,
        rect: Bounds<Pixels>,
        source: Arc<RenderImage>,
        params: ProjectedImageParams,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let changed = state.read(cx).last != Some(params)
            || state
                .read(cx)
                .source
                .as_ref()
                .is_none_or(|s| s.id != source.id);
        if changed && !state.read(cx).busy && !state.read(cx).failed {
            // 一个窗口共享一个GPU设备；面板仅保留上一帧与参数缓存，不累计逐帧纹理。
            let renderer = state.read(cx).renderer.clone();
            let texture_cache = state.read(cx).texture.clone();
            state.update(cx, |s, _| s.busy = true);
            let weak = state.downgrade();
            window
                .spawn(cx, async move |cx| {
                    let src = source.clone();
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            let revision = src.id.0 as u64;
                            let mut cache = texture_cache.lock().unwrap_or_else(|e| e.into_inner());
                            if cache.as_ref().is_none_or(|(id, _)| *id != revision) {
                                let dimensions = src.size(0);
                                let mut rgba = src.as_bytes(0).ok_or("图片帧不存在")?.to_vec();
                                for pixel in rgba.chunks_exact_mut(4) {
                                    pixel.swap(0, 2);
                                }
                                *cache = Some((
                                    revision,
                                    ReflectiveTexture::new(
                                        dimensions.width.0 as u32,
                                        dimensions.height.0 as u32,
                                        rgba,
                                    )?,
                                ));
                            }
                            let texture = cache.as_ref().expect("源纹理已初始化").1.clone();
                            drop(cache);
                            let mut guard = renderer.lock().unwrap_or_else(|e| e.into_inner());
                            match guard.get_or_insert_with(ProjectedImageRenderer::new) {
                                Ok(renderer) => renderer.render(params, &texture, src.id.0 as u64),
                                Err(error) => Err(error.clone()),
                            }
                        })
                        .await;
                    let _ = cx.update(|window, cx| {
                        if let Some(state) = weak.upgrade() {
                            state.update(cx, |s, _| {
                                s.busy = false;
                                s.last = Some(params);
                                s.source = Some(source);
                                match result {
                                    Ok((bytes, w, h)) => {
                                        if let Some(old) = s.image.take() {
                                            let _ = window.drop_image(old);
                                        }
                                        s.image = Some(Arc::new(RenderImage::new(vec![
                                            image::Frame::new(
                                                image::RgbaImage::from_raw(w, h, bytes.to_vec())
                                                    .expect("GPU输出尺寸已验证"),
                                            ),
                                        ])));
                                    }
                                    Err(error) => {
                                        s.failed = true;
                                        eprintln!("透视图片绘制不可用，使用原生圆角图片：{error}");
                                    }
                                }
                            });
                            window.refresh();
                        }
                    });
                })
                .detach();
        }
        if let Some(image) = state.read(cx).image.clone() {
            let pad = params.padding();
            let dest = bounds(
                rect.origin - point(px(pad), px(pad)),
                size(px(params.width + 2.0 * pad), px(params.height + 2.0 * pad)),
            );
            let _ = window.paint_image(dest, dest, Default::default(), image, 0, false);
            true
        } else {
            false
        }
    }
}
