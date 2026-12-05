//! 共享透视图片平面：图片、灰度、遮罩与抗锯齿圆角在同一次采样中完成。
//! 投影行为参考 React Bits © David Haz，MIT + Commons Clause。
use crate::{ReflectiveParams, ReflectiveRenderer, ReflectiveTexture};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjectedImageParams {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub angle: f32,
    pub vertical: bool,
    pub media: f32,
    pub drift: f32,
    pub grayscale: f32,
    pub dim: f32,
    pub overlay: [f32; 4],
    pub scale: f32,
}
impl ProjectedImageParams {
    pub fn padding(self) -> f32 {
        let axis = if self.vertical {
            self.height
        } else {
            self.width
        };
        let depth = axis * 0.5 * self.angle.sin().abs();
        let magnification = 1400.0 / (1400.0 - depth).max(1.0);
        (self.width.max(self.height) * 0.5 * (magnification - 1.0)).ceil() + 2.0
    }
    fn uniforms(self) -> ReflectiveParams {
        ReflectiveParams {
            size: [self.width, self.height, self.radius, self.padding()],
            pose: [self.angle, if self.vertical { 1.0 } else { 0.0 }, 0.0, 0.0],
            material: [self.media, self.drift, self.grayscale, self.dim],
            tint: self.overlay,
            source: [0.0, 0.0, 0.0, self.scale],
            ..Default::default()
        }
    }
}
/// 复用现有离屏设备/纹理/回读实现，独立材质不复制渲染引擎。
pub struct ProjectedImageRenderer(ReflectiveRenderer);
impl ProjectedImageRenderer {
    pub fn new() -> Result<Self, String> {
        ReflectiveRenderer::with_shader(include_str!("projected_image.wgsl")).map(Self)
    }
    pub fn render(
        &mut self,
        params: ProjectedImageParams,
        texture: &ReflectiveTexture,
        revision: u64,
    ) -> Result<(Arc<[u8]>, u32, u32), String> {
        if params.width <= 0.0
            || params.height <= 0.0
            || params.angle.abs() > std::f32::consts::FRAC_PI_4
        {
            return Err("透视图片尺寸或倾角无效".into());
        }
        self.0
            .render(params.uniforms(), texture, None, (revision, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> ProjectedImageParams {
        ProjectedImageParams {
            width: 100.0,
            height: 160.0,
            radius: 18.0,
            angle: 0.0,
            vertical: false,
            media: 160.0,
            drift: 0.0,
            grayscale: 0.0,
            dim: 0.0,
            overlay: [0.0, 0.0, 0.0, 0.0],
            scale: 1.0,
        }
    }
    #[test]
    fn projected_image_rounded_alpha_perspective_and_cache() {
        let mut renderer = ProjectedImageRenderer::new().expect("圆角像素测试需要GPU");
        let tex = ReflectiveTexture::new(2, 2, [80, 140, 220, 255].repeat(4)).unwrap();
        let mut p = params();
        for vertical in [false, true] {
            for angle in [0.0_f32, 8.0, -8.0, 45.0] {
                for scale in [1.0, 1.5, 2.0] {
                    p.vertical = vertical;
                    p.angle = angle.to_radians();
                    p.scale = scale;
                    let (pixels, w, h) = renderer.render(p, &tex, 1).unwrap();
                    assert_eq!(pixels.len(), (w * h * 4) as usize);
                    assert_eq!(pixels[3], 0, "投影外必须透明");
                    assert!(
                        pixels.chunks_exact(4).any(|c| c[3] > 0 && c[3] < 255),
                        "圆角必须具有部分覆盖的抗锯齿像素"
                    );
                    let center = ((h / 2 * w + w / 2) * 4) as usize;
                    assert_eq!(&pixels[center..center + 4], &[220, 140, 80, 255]);
                    // 每条扫描线只能穿过一个连续平面，不得有条带接缝。
                    for row in pixels.chunks_exact(w as usize * 4) {
                        let alphas: Vec<_> = row.chunks_exact(4).map(|c| c[3]).collect();
                        if let (Some(first), Some(last)) = (
                            alphas.iter().position(|a| *a > 0),
                            alphas.iter().rposition(|a| *a > 0),
                        ) {
                            assert!(
                                alphas[first..=last].iter().all(|a| *a > 0),
                                "vertical={vertical} angle={angle} scale={scale} row={alphas:?}"
                            );
                        }
                    }
                    let (cached, _, _) = renderer.render(p, &tex, 1).unwrap();
                    assert!(Arc::ptr_eq(&pixels, &cached));
                }
            }
        }
        p = params();
        p.grayscale = 1.0;
        p.dim = 0.5;
        p.overlay[3] = 1.0;
        let (pixels, w, h) = renderer.render(p, &tex, 1).unwrap();
        let i = ((h / 2 * w + w / 2) * 4) as usize;
        assert_eq!(pixels[i], pixels[i + 1]);
        assert_eq!(pixels[i + 1], pixels[i + 2]);
        assert_eq!(pixels[i + 3], 255);
        // 遮罩与渐变不能把圆角外区域重新填成矩形。
        assert_eq!(
            pixels[((p.padding() as u32 * w + p.padding() as u32) * 4 + 3) as usize],
            0
        );
    }
}
