//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/badge/badge.tsx` & `.module.css`
//!
//! P2 Component #21: `badge`
//!
//! - One Oklab formula tints every semantic tone and categorical color from `--tone-*`:
//!   - Background: `10%` (light) / `12%` (dark) mixed into `surface`.
//!   - Foreground: `84%` (light; `76%` for warning/amber) / `94%` (dark) toward `foreground`.
//!   - Mark (icon / dot): `88%` tone toward `foreground`.
//!   - Outline border: `14%` (light) / `22%` (dark) mixed into `border`.
//! - Morphing label transitions: when the badge text changes, width springs (`spring.morph`) and
//!   text enters with `BlurFallback::soft`.

use std::{cell::RefCell, rc::Rc};

use arc_motion::{BlurFallback, arc_spring, arc_transition, is_reduced_motion};
use arc_tokens::{ActiveArcTheme as _, Radii, Typography, oklab_mix};
use gpui_kit::{
    App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    assets::IconName, base::StyledExt as _, canvas, component::Icon, div, prelude::*, px,
};

/// Semantic status tone for [`Badge`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BadgeTone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

/// Categorical palette color override for [`Badge`] (HTTP methods, tags, etc.).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BadgeColor {
    Teal,
    Sky,
    Orchid,
    Violet,
    Rose,
    Amber,
}

/// Four-point-grid size presets for [`Badge`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BadgeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone)]
struct BadgeInternal {
    last_label: SharedString,
    generation: u64,
    measured_width: Rc<RefCell<Option<f32>>>,
}

/// Arc `Badge` — status pill / categorical tag with Oklab tint formula and spring width morphing.
#[derive(IntoElement)]
pub struct Badge {
    id: ElementId,
    label: SharedString,
    tone: BadgeTone,
    color: Option<BadgeColor>,
    size: BadgeSize,
    icon: Option<IconName>,
    dot: bool,
    outline: bool,
    pill: bool,
}

impl Badge {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: BadgeTone::Neutral,
            color: None,
            size: BadgeSize::Md,
            icon: None,
            dot: false,
            outline: false,
            pill: false,
        }
    }

    pub fn tone(mut self, tone: BadgeTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = Some(color);
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn outline(mut self, outline: bool) -> Self {
        self.outline = outline;
        self
    }

    pub fn pill(mut self, pill: bool) -> Self {
        self.pill = pill;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let is_dark = theme.mode.is_dark();

        let state_id = ElementId::NamedChild(self.id.clone().into(), "__arc-badge-state".into());
        let initial_label = self.label.clone();
        let internal = window.use_keyed_state(state_id, cx, |_, _| BadgeInternal {
            last_label: initial_label,
            generation: 0,
            measured_width: Rc::new(RefCell::new(None)),
        });

        let changed = internal.read(cx).last_label != self.label;
        if changed {
            internal.update(cx, |s, _| {
                s.last_label = self.label.clone();
                s.generation = s.generation.wrapping_add(1);
            });
        }
        let snap = internal.read(cx).clone();

        let base_tone = match self.color {
            Some(BadgeColor::Teal) => colors.tone_teal,
            Some(BadgeColor::Sky) => colors.tone_sky,
            Some(BadgeColor::Orchid) => colors.tone_orchid,
            Some(BadgeColor::Violet) => colors.tone_violet,
            Some(BadgeColor::Rose) => colors.tone_rose,
            Some(BadgeColor::Amber) => colors.tone_amber,
            None => match self.tone {
                BadgeTone::Neutral => colors.text_secondary,
                BadgeTone::Info => colors.info,
                BadgeTone::Success => colors.success,
                BadgeTone::Warning => colors.warning,
                BadgeTone::Danger => colors.danger,
            },
        };

        let is_amber_like = matches!(self.color, Some(BadgeColor::Amber))
            || (self.color.is_none() && self.tone == BadgeTone::Warning);
        let tint_weight = if is_dark { 0.12 } else { 0.10 };
        let ink_weight = if is_dark {
            0.94
        } else if is_amber_like {
            0.76
        } else {
            0.84
        };

        let bg = oklab_mix(base_tone, colors.surface, tint_weight);
        let fg = oklab_mix(base_tone, colors.foreground, ink_weight);
        let mark_color = oklab_mix(base_tone, colors.foreground, 0.88);
        let border_color = if self.outline {
            oklab_mix(base_tone, colors.border, if is_dark { 0.22 } else { 0.14 })
        } else {
            Hsla::transparent_black()
        };

        let (height, default_radius, pad, gap, icon_sz, dot_sz, font_sz) = match self.size {
            BadgeSize::Sm => (20.0, 5.0, 8.0, 4.0, 12.0, 5.0, px(11.0)),
            BadgeSize::Md => (24.0, 6.0, 10.0, 5.0, 14.0, 6.0, Typography::TEXT_XS),
            BadgeSize::Lg => (28.0, 7.0, 12.0, 6.0, 16.0, 7.0, Typography::TEXT_SM),
        };
        let radius = if self.pill {
            Radii::PILL
        } else {
            px(default_radius)
        };
        let pl = if self.icon.is_some() {
            pad - 2.0
        } else if self.dot {
            pad - 1.0
        } else {
            pad
        };

        let enter_p = if snap.generation == 0 || reduced {
            1.0
        } else {
            arc_transition(
                (self.id.clone(), format!("enter-{}", snap.generation)),
                1.0,
                motion.duration.standard,
                motion.ease.enter,
                window,
                cx,
            )
        };
        let blur = BlurFallback::evaluate(motion.blur.soft * (1.0 - enter_p), reduced);

        let measured_w = *snap.measured_width.borrow();
        let animated_w = if let Some(target_w) = measured_w {
            if reduced || snap.generation == 0 {
                None
            } else {
                let cur_w = arc_spring(
                    (self.id.clone(), "badge-width"),
                    target_w,
                    motion.spring.morph,
                    window,
                    cx,
                );
                if (cur_w - target_w).abs() > 0.4 {
                    Some(cur_w)
                } else {
                    None
                }
            }
        } else {
            None
        };

        let width_ref = snap.measured_width.clone();
        let probe = canvas(
            move |rect, _, _| {
                let w = f32::from(rect.size.width);
                if w > 1.0 {
                    *width_ref.borrow_mut() = Some(w);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        div()
            .id(self.id)
            .relative()
            .min_h(px(height))
            .when_some(animated_w, |this, w| this.w(px(w)))
            .pl(px(pl))
            .pr(px(pad))
            .rounded(radius)
            .border_1()
            .border_color(border_color)
            .bg(bg)
            .overflow_hidden()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(gap))
            .text_size(font_sz)
            .font_medium()
            .text_color(fg)
            .child(probe)
            .when(self.icon.is_none() && self.dot, |this| {
                this.child(
                    div()
                        .w(px(dot_sz))
                        .h(px(dot_sz))
                        .rounded(Radii::PILL)
                        .bg(mark_color)
                        .flex_none(),
                )
            })
            .when_some(self.icon, |this, ic| {
                this.child(Icon::new(ic).text_size(px(icon_sz)).text_color(mark_color))
            })
            .child(
                div()
                    .opacity((enter_p * blur.opacity_multiplier).clamp(0.0, 1.0))
                    .child(self.label),
            )
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, Spacing, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, div, px, test::TestWindowExt as _};

    use super::*;

    struct BadgeHost {
        label: SharedString,
        tone: BadgeTone,
    }

    impl Render for BadgeHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(360.0))
                .p(Spacing::S4)
                .flex()
                .gap(Spacing::S2)
                .child(
                    Badge::new("status-badge", self.label.clone())
                        .tone(self.tone)
                        .dot(true)
                        .outline(true),
                )
                .child(
                    Badge::new("method-badge", "POST")
                        .color(BadgeColor::Violet)
                        .size(BadgeSize::Sm)
                        .pill(true),
                )
        }
    }

    #[gpui_kit::test]
    fn badge_renders_tones_colors_and_label_morph_without_panicking(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| BadgeHost {
            label: "Queued".into(),
            tone: BadgeTone::Warning,
        });

        cx.update(|window, cx| {
            window.render_frame(cx);
            view.update(cx, |v, cx| {
                v.label = "Deployed".into();
                v.tone = BadgeTone::Success;
                cx.notify();
            });
            window.render_frame(cx);
        });
    }
}
