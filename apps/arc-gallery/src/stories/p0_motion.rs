//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Interactive P0 motion sandbox verifying Spring, Presence, BlurFallback, and Path slicing.

use arc_motion::{
    ArcPresence, BlurFallback, PathPoint, PolylinePath, arc_spring, is_reduced_motion,
};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Shadows, Spacing, Typography};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window,
    base::StyledExt as _, canvas, div, prelude::*, px,
};

pub struct P0MotionStory {
    toggled: bool,
    visible: bool,
}

impl P0MotionStory {
    pub fn new() -> Self {
        Self {
            toggled: false,
            visible: true,
        }
    }
}

impl Render for P0MotionStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let locale = cx.arc_locale();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);

        let slide_x = arc_spring(
            ("p0-motion", "slide-x"),
            if self.toggled { 220.0 } else { 0.0 },
            motion.spring.snappy,
            window,
            cx,
        );
        let draw_progress = arc_spring(
            ("p0-motion", "path-length"),
            if self.toggled { 1.0 } else { 0.25 },
            motion.spring.smooth,
            window,
            cx,
        );
        let presence = ArcPresence::new(("p0-motion", "presence-card"), self.visible)
            .animate_initial(false)
            .sample(window, cx);
        let blur = BlurFallback::evaluate(
            px((1.0 - presence.progress) * f32::from(motion.blur.soft)),
            reduced,
        );

        let check_path = PolylinePath::new(vec![
            PathPoint::new(12.0, 26.0),
            PathPoint::new(22.0, 36.0),
            PathPoint::new(44.0, 14.0),
        ]);
        let stroke_color = colors.accent;

        div()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XL)
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(locale.text("P0 动效原语验证台", "P0 Motion Primitives")),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "配合顶部 0.25x 慢放与减弱动画开关，直观检验弹簧、路径截断与退场降级。",
                                "Combine with 0.25x slow-mo and Reduce Motion toggles to inspect spring, pathLength, and Presence.",
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .id("p0-trigger-spring")
                            .test_support()
                            .px(Spacing::S4)
                            .py(Spacing::S2)
                            .rounded(Radii::PILL)
                            .bg(colors.control_on)
                            .text_color(colors.control_glyph)
                            .text_size(Typography::TEXT_SM)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggled = !this.toggled;
                                cx.notify();
                            }))
                            .child(locale.text(
                                "触发弹簧 + 路径绘制",
                                "Toggle Spring + PathLength",
                            )),
                    )
                    .child(
                        div()
                            .id("p0-trigger-presence")
                            .test_support()
                            .px(Spacing::S4)
                            .py(Spacing::S2)
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface)
                            .text_color(colors.foreground)
                            .text_size(Typography::TEXT_SM)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.visible = !this.visible;
                                cx.notify();
                            }))
                            .child(if self.visible {
                                locale.text("隐藏 Presence 卡片", "Hide Presence Card")
                            } else {
                                locale.text("显示 Presence 卡片", "Show Presence Card")
                            }),
                    ),
            )
            .child(
                div()
                    .w(px(280.0))
                    .h(px(48.0))
                    .p(Spacing::S2)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_muted)
                    .border_1()
                    .border_color(colors.border)
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .top(Spacing::S2)
                            .left(px(8.0 + slide_x))
                            .w(px(32.0))
                            .h(px(32.0))
                            .rounded(Radii::PILL)
                            .bg(colors.accent)
                            .shadow(Shadows::control_thumb(theme.mode)),
                    ),
            )
            .child(
                div()
                    .w(px(64.0))
                    .h(px(52.0))
                    .rounded(Radii::CONTROL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                let sliced = check_path.slice(0.0, draw_progress.clamp(0.0, 1.0));
                                if let Some(builder) = sliced.to_stroke_builder(
                                    bounds.origin.x,
                                    bounds.origin.y,
                                    px(3.0),
                                ) && let Ok(path) = builder.build()
                                {
                                    window.paint_path(path, stroke_color);
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .when(presence.should_render(), |this| {
                this.child(
                    div()
                        .w(px(340.0))
                        .p(Spacing::S4)
                        .mt(blur.offset_y)
                        .rounded(Radii::PANEL)
                        .bg(colors.surface_raised)
                        .border_1()
                        .border_color(colors.border)
                        .shadow(Shadows::raised(theme.mode))
                        .opacity((presence.progress * blur.opacity_multiplier).clamp(0.0, 1.0))
                        .text_size(Typography::TEXT_SM)
                        .text_color(colors.text_secondary)
                        .child(locale.text(
                            "ArcPresence 非对称进退场 + BlurFallback 透明度微移降级卡片",
                            "ArcPresence asymmetric enter/exit + BlurFallback opacity/offset panel",
                        )),
                )
            })
    }
}
