//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/icon-morph/icon-morph.tsx` & `.module.css`
//!
//! P2 Component #6: `icon-morph`
//!
//! - All 8 stateful vector-morphing icons rendered directly via GPUI `PathBuilder` in a 24×24
//!   coordinate grid scaled cleanly to any `size`:
//!   `Menu` (hamburger ↔ X), `Play` (play ↔ pause dual-quad morph), `Plus` (+ ↔ check),
//!   `Copy` (sheets ↔ drawn check), `Theme` (sun ↔ crescent moon + rays), `Chevron` (spring turn),
//!   `Bell` (slash retract + 900ms damped pendulum ring), `Heart` (fill pop + ring + 7 sparks).
//! - Interruptible springs (`motion.spring.morph` / `smooth` / `snappy`) with full
//!   `is_reduced_motion` instant fallback.

use arc_motion::{CubicBezier, PathPoint, PolylinePath, arc_spring, is_reduced_motion, motion_now};
use arc_tokens::ActiveArcTheme as _;
use gpui_kit::{
    App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, Styled, Window, canvas, div, point, px,
};

/// Which morphing icon to render (matches Arc `IconMorphName`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum IconMorphName {
    #[default]
    Menu,
    Play,
    Plus,
    Copy,
    Theme,
    Chevron,
    Bell,
    Heart,
}

/// Rest direction for `IconMorphName::Chevron`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ChevronPointing {
    #[default]
    Down,
    Right,
}

#[derive(Clone, Copy)]
struct MorphOneShotState {
    last_state: bool,
    turned_on_at_secs: f64,
}

/// Arc `IconMorph` — decorative stateful vector icon that springs smoothly between two states.
/// Wrap in a button that owns the accessible name and pressed state.
#[derive(IntoElement)]
pub struct IconMorph {
    id: ElementId,
    name: IconMorphName,
    state: bool,
    size: Pixels,
    stroke_width: f32,
    color: Option<Hsla>,
    turn_deg: f32,
    pointing: ChevronPointing,
}

impl IconMorph {
    pub fn new(id: impl Into<ElementId>, name: IconMorphName) -> Self {
        Self {
            id: id.into(),
            name,
            state: false,
            size: px(24.0),
            stroke_width: 1.75,
            color: None,
            turn_deg: 180.0,
            pointing: ChevronPointing::Down,
        }
    }

    /// Second state (`menu`: close, `play`: pause, `plus`: check, `copy`: check, `theme`: moon,
    /// `chevron`: turned, `bell`: on/ringing, `heart`: liked).
    pub fn state(mut self, state: bool) -> Self {
        self.state = state;
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = stroke_width;
        self
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Degrees `Chevron` turns when `state == true` (default `180.0`; use `90.0` for disclosure).
    pub fn turn_deg(mut self, turn_deg: f32) -> Self {
        self.turn_deg = turn_deg;
        self
    }

    pub fn pointing(mut self, pointing: ChevronPointing) -> Self {
        self.pointing = pointing;
        self
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn rot_pt(x: f32, y: f32, cx: f32, cy: f32, deg: f32) -> (f32, f32) {
    let rad = deg.to_radians();
    let (c, s) = (rad.cos(), rad.sin());
    let dx = x - cx;
    let dy = y - cy;
    (cx + dx * c - dy * s, cy + dx * s + dy * c)
}

#[derive(Clone, Copy)]
struct IconCanvas {
    ox: f32,
    oy: f32,
    scale: f32,
}

impl IconCanvas {
    fn pt(self, x: f32, y: f32) -> gpui_kit::Point<Pixels> {
        point(px(self.ox + x * self.scale), px(self.oy + y * self.scale))
    }

    fn stroke_line(
        self,
        sw: f32,
        p0: (f32, f32),
        p1: (f32, f32),
        color: Hsla,
        window: &mut Window,
    ) {
        if color.a <= 0.005 {
            return;
        }
        let mut b = PathBuilder::stroke(px(sw * self.scale));
        b.move_to(self.pt(p0.0, p0.1));
        b.line_to(self.pt(p1.0, p1.1));
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    fn stroke_polyline(
        self,
        sw: f32,
        pts: &[(f32, f32)],
        closed: bool,
        color: Hsla,
        window: &mut Window,
    ) {
        if color.a <= 0.005 || pts.len() < 2 {
            return;
        }
        let mut b = PathBuilder::stroke(px(sw * self.scale));
        for (i, (x, y)) in pts.iter().enumerate() {
            let p = self.pt(*x, *y);
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        if closed {
            b.close();
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    fn fill_polygon(self, pts: &[(f32, f32)], color: Hsla, window: &mut Window) {
        if color.a <= 0.005 || pts.len() < 3 {
            return;
        }
        let mut b = PathBuilder::fill();
        for (i, (x, y)) in pts.iter().enumerate() {
            let p = self.pt(*x, *y);
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        b.close();
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    fn paint_circle(
        self,
        center: (f32, f32),
        r: f32,
        stroke_w: Option<f32>,
        color: Hsla,
        window: &mut Window,
    ) {
        if color.a <= 0.005 || r <= 0.05 {
            return;
        }
        let segs = 28usize;
        let mut pts = Vec::with_capacity(segs);
        for i in 0..segs {
            let a = std::f32::consts::TAU * (i as f32 / segs as f32);
            pts.push((center.0 + r * a.cos(), center.1 + r * a.sin()));
        }
        if let Some(sw) = stroke_w {
            self.stroke_polyline(sw, &pts, true, color, window);
        } else {
            self.fill_polygon(&pts, color, window);
        }
    }
}

/// Evaluates a piecewise-linear keyframe array at `u in 0..=1`.
fn sample_keyframes(values: &[f32], u: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    if values.len() == 1 || u <= 0.0 {
        return values[0];
    }
    if u >= 1.0 {
        return values[values.len() - 1];
    }
    let scaled = u * (values.len() - 1) as f32;
    let idx = (scaled.floor() as usize).min(values.len() - 2);
    let frac = scaled - idx as f32;
    lerp(values[idx], values[idx + 1], frac)
}

fn heart_points(scale_factor: f32) -> Vec<(f32, f32)> {
    // Smooth parametric heart fitted cleanly inside the 24×24 Lucide icon grid.
    let mut pts = Vec::with_capacity(32);
    for i in 0..32 {
        let t = std::f32::consts::TAU * (i as f32 / 32.0);
        let hx = 16.0 * t.sin().powi(3);
        let hy =
            -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
        let x = 12.0 + hx * 0.60 * scale_factor;
        let y = 11.4 + hy * 0.56 * scale_factor;
        pts.push((x, y));
    }
    pts
}

impl RenderOnce for IconMorph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let oneshot_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-icon-morph-oneshot".into());
        let oneshot = window.use_keyed_state(oneshot_id, cx, |_, _| MorphOneShotState {
            last_state: self.state,
            turned_on_at_secs: now - 10.0,
        });
        {
            let prev = oneshot.read(cx).last_state;
            if prev != self.state {
                oneshot.update(cx, |s, _| {
                    s.last_state = self.state;
                    if self.state {
                        s.turned_on_at_secs = now;
                    }
                });
            }
        }
        let oneshot_elapsed = (now - oneshot.read(cx).turned_on_at_secs).max(0.0);

        let target = if self.state { 1.0_f32 } else { 0.0_f32 };
        let morph_spec = match self.name {
            IconMorphName::Copy | IconMorphName::Bell => motion.spring.smooth,
            _ => motion.spring.morph,
        };
        let t = if reduced {
            target
        } else {
            arc_spring((self.id.clone(), "morph"), target, morph_spec, window, cx)
        };

        let base_color = self.color.unwrap_or_else(|| {
            if self.name == IconMorphName::Heart && self.state {
                colors.danger
            } else {
                colors.foreground
            }
        });

        let name = self.name;
        let state_flag = self.state;
        let sw = self.stroke_width;
        let turn_deg = self.turn_deg;
        let pointing = self.pointing;
        let ease_enter = CubicBezier::from_spec(motion.ease.enter);

        // Request animation frames while Bell ring (0.9s) or Heart burst (0.6s) is playing.
        if !reduced
            && state_flag
            && ((name == IconMorphName::Bell && oneshot_elapsed < 0.94)
                || (name == IconMorphName::Heart && oneshot_elapsed < 0.62))
        {
            window.request_animation_frame();
        }

        div().id(self.id).size(self.size).flex_none().child(
            canvas(
                |_, _, _| {},
                move |rect, _, window, _| {
                    let ox = f32::from(rect.origin.x);
                    let oy = f32::from(rect.origin.y);
                    let s = f32::from(rect.size.width).min(f32::from(rect.size.height)) / 24.0;
                    if s <= 0.0 {
                        return;
                    }
                    let cv = IconCanvas { ox, oy, scale: s };
                    let tc = t.clamp(0.0, 1.0);

                    match name {
                        IconMorphName::Menu => {
                            let y_top = lerp(6.0, 12.0, t);
                            let a_top = 45.0 * t;
                            cv.stroke_line(
                                sw,
                                rot_pt(4.0, y_top, 12.0, y_top, a_top),
                                rot_pt(20.0, y_top, 12.0, y_top, a_top),
                                base_color,
                                window,
                            );
                            let mid_op = (1.0 - tc * 1.4).clamp(0.0, 1.0);
                            let half_w = 8.0 * lerp(1.0, 0.2, tc);
                            cv.stroke_line(
                                sw,
                                (12.0 - half_w, 12.0),
                                (12.0 + half_w, 12.0),
                                Hsla {
                                    a: base_color.a * mid_op,
                                    ..base_color
                                },
                                window,
                            );
                            let y_bot = lerp(18.0, 12.0, t);
                            let a_bot = -45.0 * t;
                            cv.stroke_line(
                                sw,
                                rot_pt(4.0, y_bot, 12.0, y_bot, a_bot),
                                rot_pt(20.0, y_bot, 12.0, y_bot, a_bot),
                                base_color,
                                window,
                            );
                        }
                        IconMorphName::Play => {
                            let play_l = [(7.0, 4.5), (12.0, 7.42), (12.0, 16.58), (7.0, 19.5)];
                            let pause_l = [(6.5, 5.0), (10.0, 5.0), (10.0, 19.0), (6.5, 19.0)];
                            let play_r = [(12.0, 7.42), (19.5, 11.8), (19.5, 12.2), (12.0, 16.58)];
                            let pause_r = [(14.0, 5.0), (17.5, 5.0), (17.5, 19.0), (14.0, 19.0)];

                            let quad_l: Vec<(f32, f32)> = play_l
                                .iter()
                                .zip(pause_l.iter())
                                .map(|(a, b)| (lerp(a.0, b.0, t), lerp(a.1, b.1, t)))
                                .collect();
                            let quad_r: Vec<(f32, f32)> = play_r
                                .iter()
                                .zip(pause_r.iter())
                                .map(|(a, b)| (lerp(a.0, b.0, t), lerp(a.1, b.1, t)))
                                .collect();
                            cv.fill_polygon(&quad_l, base_color, window);
                            cv.fill_polygon(&quad_r, base_color, window);
                        }
                        IconMorphName::Plus => {
                            cv.stroke_line(
                                sw,
                                (lerp(12.0, 20.0, t), lerp(5.0, 6.5, t)),
                                (lerp(12.0, 9.5, t), lerp(19.0, 17.0, t)),
                                base_color,
                                window,
                            );
                            cv.stroke_line(
                                sw,
                                (lerp(5.0, 4.5, t), 12.0),
                                (lerp(19.0, 9.5, t), lerp(12.0, 17.0, t)),
                                base_color,
                                window,
                            );
                        }
                        IconMorphName::Copy => {
                            let sheet_op = (1.0 - tc * 1.4).clamp(0.0, 1.0);
                            let sheet_c = Hsla {
                                a: base_color.a * sheet_op,
                                ..base_color
                            };
                            let shift = 4.0 * tc;
                            cv.stroke_polyline(
                                sw,
                                &[
                                    (4.0 + shift, 16.0 + shift),
                                    (2.0 + shift, 14.0 + shift),
                                    (2.0 + shift, 4.0 + shift),
                                    (4.0 + shift, 2.0 + shift),
                                    (14.0 + shift, 2.0 + shift),
                                    (16.0 + shift, 4.0 + shift),
                                ],
                                false,
                                sheet_c,
                                window,
                            );
                            let r_scale = lerp(1.0, 0.7, tc);
                            let half = 7.0 * r_scale;
                            let cx_r = 15.0;
                            let cy_r = 15.0;
                            cv.stroke_polyline(
                                sw,
                                &[
                                    (cx_r - half, cy_r - half),
                                    (cx_r + half, cy_r - half),
                                    (cx_r + half, cy_r + half),
                                    (cx_r - half, cy_r + half),
                                ],
                                true,
                                sheet_c,
                                window,
                            );
                            let check_t = ((tc - 0.15) / 0.85).clamp(0.0, 1.0);
                            if check_t > 0.01 {
                                let p = PolylinePath::new(vec![
                                    PathPoint::new(5.0 * s, 12.5 * s),
                                    PathPoint::new(9.5 * s, 17.0 * s),
                                    PathPoint::new(19.0 * s, 7.5 * s),
                                ]);
                                let sliced = p.slice(0.0, check_t);
                                if let Some(b) =
                                    sliced.to_stroke_builder(px(ox), px(oy), px(sw * s))
                                    && let Ok(path) = b.build()
                                {
                                    window.paint_path(path, base_color);
                                }
                            }
                        }
                        IconMorphName::Theme => {
                            let r_disc = lerp(4.5, 8.5, t);
                            cv.paint_circle((12.0, 12.0), r_disc, Some(sw), base_color, window);

                            if tc > 0.2 {
                                let bite_op = ((tc - 0.2) / 0.8).clamp(0.0, 1.0);
                                let bx = lerp(24.0, 17.5, tc);
                                let by = lerp(0.0, 6.5, tc);
                                let br = 6.2;
                                let mut arc_pts = Vec::new();
                                for i in 0..=16 {
                                    let a = (115.0_f32 + 125.0 * (i as f32 / 16.0)).to_radians();
                                    let px_v = bx + br * a.cos();
                                    let py_v = by + br * a.sin();
                                    let dist =
                                        ((px_v - 12.0).powi(2) + (py_v - 12.0).powi(2)).sqrt();
                                    if dist <= r_disc + 0.4 {
                                        arc_pts.push((px_v, py_v));
                                    }
                                }
                                cv.stroke_polyline(
                                    sw,
                                    &arc_pts,
                                    false,
                                    Hsla {
                                        a: base_color.a * bite_op,
                                        ..base_color
                                    },
                                    window,
                                );
                            }

                            let ray_op = (1.0 - tc * 1.45).clamp(0.0, 1.0);
                            if ray_op > 0.01 {
                                let ray_scale = lerp(1.0, 0.4, tc);
                                let ray_rot = 90.0 * tc;
                                let ray_c = Hsla {
                                    a: base_color.a * ray_op,
                                    ..base_color
                                };
                                for idx in 0..8 {
                                    let a = (idx as f32) * std::f32::consts::FRAC_PI_4;
                                    let r0 = 7.5 * ray_scale;
                                    let r1 = 10.0 * ray_scale;
                                    let p0 = rot_pt(
                                        12.0 + a.cos() * r0,
                                        12.0 + a.sin() * r0,
                                        12.0,
                                        12.0,
                                        ray_rot,
                                    );
                                    let p1 = rot_pt(
                                        12.0 + a.cos() * r1,
                                        12.0 + a.sin() * r1,
                                        12.0,
                                        12.0,
                                        ray_rot,
                                    );
                                    cv.stroke_line(sw, p0, p1, ray_c, window);
                                }
                            }
                        }
                        IconMorphName::Chevron => {
                            let angle = turn_deg * t;
                            let base_pts = match pointing {
                                ChevronPointing::Down => [(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)],
                                ChevronPointing::Right => [(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)],
                            };
                            let pts: Vec<(f32, f32)> = base_pts
                                .iter()
                                .map(|(x, y)| rot_pt(*x, *y, 12.0, 12.0, angle))
                                .collect();
                            cv.stroke_polyline(sw, &pts, false, base_color, window);
                        }
                        IconMorphName::Bell => {
                            let ring_deg = if !reduced && state_flag && oneshot_elapsed < 0.9 {
                                let u = (oneshot_elapsed / 0.9) as f32;
                                sample_keyframes(&[0.0, 16.0, -13.0, 9.0, -6.0, 3.0, 0.0], u)
                            } else {
                                0.0
                            };
                            let clapper_dx = if !reduced
                                && state_flag
                                && oneshot_elapsed > 0.04
                                && oneshot_elapsed < 0.94
                            {
                                let u = ((oneshot_elapsed - 0.04) / 0.9) as f32;
                                sample_keyframes(&[0.0, -2.2, 2.0, -1.4, 0.9, -0.4, 0.0], u)
                            } else {
                                0.0
                            };
                            let bell_outline = [
                                (6.0, 8.5),
                                (7.5, 4.5),
                                (12.0, 3.0),
                                (16.5, 4.5),
                                (18.0, 8.5),
                                (19.0, 14.0),
                                (21.0, 17.0),
                                (3.0, 17.0),
                                (5.0, 14.0),
                            ];
                            let bell_rot: Vec<(f32, f32)> = bell_outline
                                .iter()
                                .map(|(x, y)| rot_pt(*x, *y, 12.0, 2.0, ring_deg))
                                .collect();
                            cv.stroke_polyline(sw, &bell_rot, true, base_color, window);
                            let clapper = [
                                (10.3 + clapper_dx, 20.2),
                                (12.0 + clapper_dx, 21.5),
                                (13.7 + clapper_dx, 20.2),
                            ];
                            cv.stroke_polyline(sw, &clapper, false, base_color, window);

                            let slash_len = (1.0 - tc).clamp(0.0, 1.0);
                            if slash_len > 0.02 {
                                cv.stroke_line(
                                    sw,
                                    (3.0, 3.0),
                                    (lerp(3.0, 21.0, slash_len), lerp(3.0, 21.0, slash_len)),
                                    base_color,
                                    window,
                                );
                            }
                        }
                        IconMorphName::Heart => {
                            let burst_active = !reduced && state_flag && oneshot_elapsed < 0.6;
                            let heart_scale = if burst_active && oneshot_elapsed < 0.45 {
                                let u = ease_enter.sample((oneshot_elapsed / 0.45) as f32);
                                sample_keyframes(&[0.72, 1.14, 1.0], u)
                            } else {
                                1.0
                            };

                            if burst_active {
                                if oneshot_elapsed < 0.5 {
                                    let u = ease_enter.sample((oneshot_elapsed / 0.5) as f32);
                                    let ring_r = lerp(4.0, 12.5, u);
                                    let ring_sw = lerp(2.5, 0.2, u);
                                    let ring_op = 0.5 * (1.0 - u);
                                    cv.paint_circle(
                                        (12.0, 12.0),
                                        ring_r,
                                        Some(ring_sw),
                                        Hsla {
                                            a: base_color.a * ring_op,
                                            ..base_color
                                        },
                                        window,
                                    );
                                }
                                if oneshot_elapsed > 0.05 && oneshot_elapsed < 0.6 {
                                    let u =
                                        ease_enter.sample(((oneshot_elapsed - 0.05) / 0.55) as f32);
                                    let dist = lerp(7.0, 13.5, u);
                                    let sp_op = (1.0 - u).clamp(0.0, 1.0);
                                    for idx in 0..7 {
                                        let a = -std::f32::consts::FRAC_PI_2
                                            + (idx as f32) * std::f32::consts::TAU / 7.0;
                                        let r = if idx % 2 == 1 { 1.0 } else { 1.35 }
                                            * lerp(1.0, 0.35, u);
                                        cv.paint_circle(
                                            (12.0 + a.cos() * dist, 12.0 + a.sin() * dist),
                                            r,
                                            None,
                                            Hsla {
                                                a: base_color.a * sp_op,
                                                ..base_color
                                            },
                                            window,
                                        );
                                    }
                                }
                            }

                            let pts = heart_points(heart_scale);
                            if tc > 0.01 {
                                cv.fill_polygon(
                                    &pts,
                                    Hsla {
                                        a: base_color.a * tc,
                                        ..base_color
                                    },
                                    window,
                                );
                            }
                            cv.stroke_polyline(sw, &pts, true, base_color, window);
                        }
                    }
                },
            )
            .size_full(),
        )
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, div, test::TestWindowExt as _};

    use super::*;

    struct MorphHost {
        on: bool,
    }

    impl Render for MorphHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let names = [
                IconMorphName::Menu,
                IconMorphName::Play,
                IconMorphName::Plus,
                IconMorphName::Copy,
                IconMorphName::Theme,
                IconMorphName::Chevron,
                IconMorphName::Bell,
                IconMorphName::Heart,
            ];
            div().flex().children(
                names
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| IconMorph::new(format!("im-{i}"), n).state(self.on)),
            )
        }
    }

    #[gpui_kit::test]
    fn icon_morph_renders_all_eight_variants_in_both_states(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| MorphHost { on: false });
        cx.update(|window, cx| {
            window.render_frame(cx);
        });
        view.update(cx, |v, cx| {
            v.on = true;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
        });
    }
}
