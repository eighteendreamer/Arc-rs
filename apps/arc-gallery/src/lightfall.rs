//! 首页 Hero 的原生「光瀑」背景。
//!
//! 参考 React Bits `Lightfall` 的视觉语言：顶部冷光、成束下落的白色光条、
//! 指针透镜偏折与头部辉光。这里全部在 GPUI 原生绘制层完成：
//! - 背景（渐变 + 顶部冷光 + 暗角）只烘焙一次成静态图像，只在尺寸变化时重建；
//! - 下落光条每帧用带渐变的四边形绘制，不新建图像。
//!
//! 之所以不做「每帧生成一张 BGRA 图像」，是因为 GPUI 的 sprite atlas 按
//! `RenderImage::id` 缓存纹理；逐帧新建图像会让 atlas 无限增长，长时间运行后
//! 触发内存分配失败。矢量光条没有这个问题，CPU 开销也更低。

use std::{sync::Arc, time::Instant};

use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, RenderImage, Window, canvas,
    linear_color_stop, linear_gradient, point, prelude::*, px, quad, rgb, size,
};

/// 背景烘焙分辨率：固定尺寸，绘制时缩放到实际卡片，避免拖动窗口时反复重建。
const BAKE_WIDTH: u32 = 960;
const BAKE_HEIGHT: u32 = 360;
/// 首帧淡入时长（秒）。
const INTRO_SECONDS: f32 = 1.6;
/// 光条总量，按宽度缩放后夹取。
const STREAKS: usize = 132;
/// 光条绘制内缩，保证不盖住卡片圆角。
const INSET: f32 = 18.0;

/// 首页光瀑：静态背景图 + 每帧矢量光条。
pub(crate) struct Lightfall {
    backdrop: Option<Arc<RenderImage>>,
    time: f32,
    intro: f32,
    last: Option<Instant>,
    streaks: Vec<Streak>,
}

/// 与窗口尺寸、相位无关的数据只算一次，避免每帧重复哈希和 RGB→HSLA。
struct Streak {
    x: f32,
    speed: f32,
    length: f32,
    thickness: f32,
    brightness: f32,
    phase: f32,
    wobble: f32,
    color: Hsla,
}

impl Streak {
    fn new(index: usize) -> Self {
        let seed = hash(index as u32 * 2 + 1);
        let next = hash(seed);
        let third = hash(next ^ 0x9e37_79b9);
        Self {
            x: unit(seed),
            speed: 0.07 + unit(next) * 0.20,
            length: 0.07 + unit(third) * 0.24,
            thickness: 0.9 + unit(seed ^ next) * 1.7,
            brightness: 0.22 + unit(next ^ third) * 0.78,
            phase: unit(third ^ 0x85eb_ca6b),
            wobble: (unit(hash(seed ^ 0x27d4_eb2d)) - 0.5) * 14.0,
            color: rgb(streak_color(unit(hash(third ^ 0x1656_67b1)))).into(),
        }
    }
}

impl Lightfall {
    pub(crate) fn new() -> Self {
        Self {
            backdrop: None,
            // 从一段稳定相位开始，首帧就有完整光条，再从暗到亮淡入。
            time: 3.7,
            intro: 0.0,
            last: None,
            streaks: (0..(STREAKS as f32 * 1.25) as usize)
                .map(Streak::new)
                .collect(),
        }
    }

    /// 背景只烘焙一次；窗口尺寸变化时由绘制阶段缩放，不重建纹理。
    fn ensure(&mut self) {
        if self.backdrop.is_some() {
            return;
        }
        let buffer = image::RgbaImage::from_raw(
            BAKE_WIDTH,
            BAKE_HEIGHT,
            build_base(BAKE_WIDTH, BAKE_HEIGHT),
        )
        .expect("光瀑背景尺寸与缓冲不匹配");
        self.backdrop = Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])));
    }

    fn advance(&mut self, now: Instant, reduced: bool) {
        let dt = match self.last {
            Some(last) => (now - last).as_secs_f32().clamp(0.0, 0.05),
            None => 1.0 / 60.0,
        };
        self.last = Some(now);
        if reduced {
            self.intro = 1.0;
        } else {
            self.time += dt;
            self.intro = (self.intro + dt / INTRO_SECONDS).min(1.0);
        }
    }

    /// 在 `bounds` 内绘制一帧：静态背景 + 当前相位的光条。
    pub(crate) fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, reduced: bool) {
        // 滚出视口后既不绘制也不再请求新帧，避免在组件页/长页面里空转。
        let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
        let visible = bounds.intersect(&viewport);
        if f32::from(visible.size.width) <= 0.0 || f32::from(visible.size.height) <= 0.0 {
            return;
        }
        self.ensure();
        let animate = !reduced && window.is_visible() && window.is_window_active();
        if animate || reduced {
            self.advance(Instant::now(), reduced);
        } else {
            // 失焦时保留画面，但不推进装饰动画；重新激活由窗口事件触发绘制。
            self.last = None;
        }

        if let Some(backdrop) = self.backdrop.clone() {
            // 首屏是通栏背景，不做圆角；光条绘制时仍内缩，避免贴边硬切。
            let corners = Corners::default();
            let _ = window.paint_image(bounds, bounds, corners, backdrop, 0, false);
        }

        let pointer = window.mouse_position();
        let local = (
            f32::from(pointer.x) - f32::from(bounds.origin.x),
            f32::from(pointer.y) - f32::from(bounds.origin.y),
        );
        let inside = local.0 >= 0.0
            && local.1 >= 0.0
            && local.0 <= f32::from(bounds.size.width)
            && local.1 <= f32::from(bounds.size.height);
        self.paint_streaks(bounds, inside.then_some(local), window);

        if animate {
            window.request_animation_frame();
        }
    }

    fn paint_streaks(
        &self,
        bounds: Bounds<Pixels>,
        pointer: Option<(f32, f32)>,
        window: &mut Window,
    ) {
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        let origin = bounds.origin;
        let count = ((STREAKS as f32) * (w / 1120.0).clamp(0.55, 1.25)) as usize;
        let transparent = Hsla::transparent_black();

        for streak in self.streaks.iter().take(count) {
            let x0 = streak.x * w;
            let speed = streak.speed;
            let len = h * streak.length;
            let thickness = streak.thickness;
            let brightness = streak.brightness;
            let phase = streak.phase;
            let wobble = streak.wobble;

            let travel = (phase + self.time * speed) % 1.35;
            let head = travel * (h + len) - len;
            let top = (head - len).max(INSET);
            let bottom = head.min(h - INSET);
            if bottom <= top {
                continue;
            }

            let mut x = x0 + wobble * (head * 0.011 + phase * 6.1).sin();
            let mut boost = 1.0;
            if let Some((mx, my)) = pointer {
                // 指针附近像透镜一样把光条吸过去，并提亮。
                let dy = head - my;
                let reach = (-(dy * dy) / (2.0 * 96.0 * 96.0)).exp();
                x += (mx - x) * 0.20 * reach;
                let dx = mx - x;
                boost += 1.15 * (-(dx * dx) / (2.0 * 64.0 * 64.0)).exp() * reach;
            }
            let x = x.clamp(INSET, w - INSET);
            // 左侧留给大标题：越靠左越淡，右侧保留完整的下落光瀑。
            let scrim = 0.28 + 0.72 * smoothstep(0.04, 0.46, x / w);
            let alpha = (brightness * boost * scrim * self.intro).clamp(0.0, 1.0);
            if alpha <= 0.002 {
                continue;
            }

            let base = streak.color;
            // 用多层不同宽度的渐变叠出横向柔光（近似高斯），避免硬边光柱。
            for (spread, strength) in [(1.0, 0.85), (2.1, 0.30), (3.7, 0.12)] {
                let background = linear_gradient(
                    180.0,
                    linear_color_stop(Hsla { a: 0.0, ..base }, 0.0),
                    linear_color_stop(
                        Hsla {
                            a: alpha * strength,
                            ..base
                        },
                        1.0,
                    ),
                );
                let width = thickness * spread;
                let rect = Bounds::new(
                    point(origin.x + px(x - width / 2.0), origin.y + px(top)),
                    size(px(width), px(bottom - top)),
                );
                window.paint_quad(quad(
                    rect,
                    Corners::all(px(width.min(8.0) / 2.0)),
                    background,
                    Edges::default(),
                    transparent,
                    BorderStyle::Solid,
                ));
            }

            // 头部光点：多层同心圆形成柔和辉光，而不是一颗实心珠子。
            for (scale, strength) in [(1.3, 0.60), (2.6, 0.20), (4.2, 0.07)] {
                let radius = thickness * scale;
                let rect = Bounds::new(
                    point(origin.x + px(x - radius), origin.y + px(bottom - radius)),
                    size(px(radius * 2.0), px(radius * 2.0)),
                );
                window.paint_quad(quad(
                    rect,
                    Corners::all(px(radius)),
                    Hsla {
                        a: alpha * strength,
                        ..base
                    },
                    Edges::default(),
                    transparent,
                    BorderStyle::Solid,
                ));
            }
        }
    }
}

/// 背景：深蓝黑渐变 + 顶部冷光 + 左侧文字暗角 + 底部收暗。
fn build_base(width: u32, height: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (width * height * 4) as usize];
    let w = width as f32;
    let h = height as f32;
    for y in 0..height {
        let v = y as f32 / h;
        for x in 0..width {
            let u = x as f32 / w;
            // 顶部偏蓝、底部近黑的基础渐变。
            let lift = 1.0 - v;
            let mut r = 8.0 + 14.0 * lift * lift;
            let mut g = 12.0 + 20.0 * lift * lift;
            let mut b = 20.0 + 34.0 * lift * lift;

            // 顶部光源：椭圆高斯，模拟 Lightfall 顶部透进来的冷光。
            let dx = (u - 0.5) * 1.45;
            let dy = v + 0.02;
            let glow = (-(dx * dx) / 0.085 - (dy * dy) / 0.042).exp();
            r += 52.0 * glow;
            g += 76.0 * glow;
            b += 118.0 * glow;

            // 左侧压暗保证大标题可读，右侧保留更亮的光区。
            let scrim = 0.40 + 0.60 * smoothstep(0.06, 0.62, u);
            // 边缘轻微暗角 + 底部收暗，避免光条硬切在卡片边缘。
            let edge = (u - 0.5).abs() * 2.0;
            let vignette = 1.0 - 0.42 * edge * edge;
            let bottom_fade = 1.0 - 0.45 * smoothstep(0.55, 1.0, v);
            let shade = scrim * vignette * bottom_fade;

            let idx = ((y * width + x) * 4) as usize;
            buf[idx] = (b * shade).clamp(0.0, 255.0) as u8;
            buf[idx + 1] = (g * shade).clamp(0.0, 255.0) as u8;
            buf[idx + 2] = (r * shade).clamp(0.0, 255.0) as u8;
            buf[idx + 3] = 255;
        }
    }
    buf
}

fn streak_color(t: f32) -> u32 {
    if t < 0.62 {
        // 冷白
        0xF8FBFF
    } else if t < 0.86 {
        // 冰蓝
        0xA8D6FF
    } else {
        // 淡紫
        0xC6B8FF
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

fn unit(x: u32) -> f32 {
    (x & 0xffff) as f32 / 65535.0
}

/// 首页 Hero 的画布：背景只在尺寸变化时重建，光条每帧重绘并请求下一帧。
pub(crate) fn hero_canvas(
    state: std::rc::Rc<std::cell::RefCell<Lightfall>>,
    reduced: bool,
) -> impl IntoElement {
    let paint = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
        if let Ok(mut renderer) = state.try_borrow_mut() {
            renderer.paint(bounds, window, reduced);
        }
    };

    canvas(|_, _, _| (), paint).absolute().inset_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
        })
    }

    #[test]
    fn backdrop_is_built_once_per_size_and_is_deterministic() {
        let first = build_base(320, 180);
        let second = build_base(320, 180);
        assert_eq!(first.len(), 320 * 180 * 4);
        assert_eq!(digest(&first), digest(&second), "背景必须可复现");

        let mut lightfall = Lightfall::new();
        lightfall.ensure();
        let id_before = lightfall.backdrop.as_ref().expect("背景已生成").id;
        let bytes_before = digest(
            lightfall
                .backdrop
                .as_ref()
                .unwrap()
                .as_bytes(0)
                .expect("背景有像素"),
        );
        // 背景只烘焙一次，窗口尺寸变化不应重建纹理。
        lightfall.ensure();
        assert_eq!(lightfall.backdrop.as_ref().unwrap().id, id_before);
        assert_eq!(
            digest(lightfall.backdrop.as_ref().unwrap().as_bytes(0).unwrap()),
            bytes_before
        );
    }

    #[test]
    fn reduced_motion_settles_intro_and_skips_animation() {
        let mut lightfall = Lightfall::new();
        lightfall.advance(Instant::now(), true);
        assert_eq!(lightfall.intro, 1.0);
    }

    #[test]
    fn base_is_opaque_and_dark_enough_for_light_text() {
        let base = build_base(64, 32);
        assert_eq!(base.len(), 64 * 32 * 4);
        for pixel in base.chunks_exact(4) {
            assert_eq!(pixel[3], 255);
        }
        // 中心区域背景亮度应远低于纯白，保证白字对比度。
        let mid = ((16 * 64 + 32) * 4) as usize;
        let luma = pixel_luma(&base[mid..mid + 3]);
        assert!(luma < 140.0, "背景过亮: {luma}");
    }

    fn pixel_luma(pixel: &[u8]) -> f32 {
        // BGRA
        0.0722 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.2126 * pixel[2] as f32
    }
}
