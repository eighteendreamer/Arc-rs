//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P0 `arc-motion` primitives.

use arc_motion::{
    ArcPresence, BlurFallback, PathPoint, PolylinePath, arc_spring, is_reduced_motion,
};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Shadows, Spacing, Typography};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window, canvas, div,
    prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const P0_MOTION_DOC: ComponentDoc = ComponentDoc {
    id: "p0-motion",
    stage: "P0",
    registry_id: "arc-motion",
    name: Bilingual::new("动效原语 Motion Primitives", "Motion Primitives"),
    description: Bilingual::new(
        "Arc-rs 全库唯一的物理动效与退场原语层：解析弹簧求解、路径进度截断（pathLength）、非对称进退场（ArcPresence）与模糊降级（BlurFallback）。",
        "The single shared motion substrate powering all Arc-rs components: analytic spring solver, pathLength slicing, asymmetric ArcPresence, and BlurFallback.",
    ),
    preview_code: r#"let slide_x = arc_spring(("demo", "x"), target_x, motion.spring.snappy, window, cx);
let presence = ArcPresence::new(("demo", "card"), self.visible).sample(window, cx);
let blur = BlurFallback::evaluate(px((1.0 - presence.progress) * 4.0), is_reduced_motion(cx));"#,
    when_to_use: &[
        Bilingual::new(
            "在 `arc-ui` 内构建任意需要物理弹簧、共享布局 FLIP、手势惯性或进退场动画的组件时。",
            "Authoring any `arc-ui` component requiring spring physics, shared-layout FLIP, drag inertia, or presence mount/unmount transitions.",
        ),
        Bilingual::new(
            "配合画廊顶部 0.25x 慢放与减弱动画开关，逐帧校验动效手感与收尾平滑度。",
            "Inspecting frame-by-frame motion feel alongside the gallery's 0.25x slow-mo and Reduce Motion toggles.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "禁止在单组件内手写第二套弹簧数学或自定义定时器——所有组件都必须复用本层原语。",
        "Never hand-roll a second spring solver or ad-hoc timer inside components — always build on `arc-motion`.",
    )],
    usage_intro: Bilingual::new(
        "通过稳定二元组 channel ID 调用 `arc_spring` / `arc_transition` / `ArcPresence`；所有时钟统一受 `set_time_scale`（慢放）与 `set_reduced_motion` 控制。",
        "Drive animated properties via stable tuple channel IDs (`arc_spring`, `arc_transition`, `ArcPresence`). All primitives honor global `set_time_scale` and `set_reduced_motion` automatically.",
    ),
    usage_code: r#"use arc_motion::{ArcPresence, BlurFallback, arc_spring, is_reduced_motion};
use arc_tokens::ActiveArcTheme as _;

let motion = cx.arc_theme().motion;
let x = arc_spring(("panel", "slide-x"), target, motion.spring.smooth, window, cx);
let presence = ArcPresence::new(("panel", "visible"), open).sample(window, cx);
if presence.should_render() {
    let blur = BlurFallback::evaluate(motion.blur.soft, is_reduced_motion(cx));
    // render with presence.progress & blur.opacity_multiplier
}"#,
    api_props: &[
        ApiPropDoc {
            name: "arc_spring(id, target, spec, window, cx)",
            ty: "f32",
            default: "—",
            description: Bilingual::new(
                "按 `SpringSpec` 求解当前帧值，支持欠阻尼/临界阻尼/过阻尼并保持中断速度连续。",
                "Evaluates an analytic spring (under/critically/over-damped) while preserving velocity across mid-flight retargets.",
            ),
        },
        ApiPropDoc {
            name: "arc_spring_with_options(...)",
            ty: "SpringSample",
            default: "—",
            description: Bilingual::new(
                "支持自定义初始位置 `with_initial_value`、初始速度脉冲与速度读数返回。",
                "Extended spring hook supporting off-target initial values, velocity impulses, and velocity readback.",
            ),
        },
        ApiPropDoc {
            name: "ArcPresence::new(id, present)",
            ty: "PresenceSample",
            default: "—",
            description: Bilingual::new(
                "管理挂载/退场生命周期，退场完成前保持 `should_render() == true`，支持中途无缝反转。",
                "Tracks mount/exit lifecycles, keeping `should_render()` true until exit settles with seamless mid-flight reversal.",
            ),
        },
        ApiPropDoc {
            name: "BlurFallback::evaluate(radius, reduced)",
            ty: "BlurFallback",
            default: "—",
            description: Bilingual::new(
                "在 GPUI 无每元素高斯模糊时，按 `P0-DECISIONS.md` 将模糊半径映射为透明度与 2px 微移降级。",
                "Maps Arc blur radii to opacity + subtle vertical offset fallback when per-element GPU blur is unavailable.",
            ),
        },
        ApiPropDoc {
            name: "PolylinePath::slice(start, end)",
            ty: "PolylinePath",
            default: "—",
            description: Bilingual::new(
                "按弧长比例截断折线并生成描边路径，等效 SVG `pathLength` 动画。",
                "Arc-length polyline slicing equivalent to SVG `pathLength` stroke reveal animations.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "顶部 慢放 0.25x",
            action: Bilingual::new(
                "将全局 `motion_now` 时钟缩放至 0.25×，便于肉眼核对弹簧与退场细节。",
                "Scales the global `motion_now` clock to 0.25× to inspect spring and exit curves.",
            ),
        },
        KeyBindingDoc {
            key: "顶部 减弱动画",
            action: Bilingual::new(
                "切换全局 `ReducedMotionChoice::Reduce`，验证全部原语的即时落位/柔和降级分支。",
                "Toggles `ReducedMotionChoice::Reduce` to verify instant snap and reduced-motion fallbacks.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "内置全局 `ReducedMotionChoice` 状态并可桥接操作系统减弱动画偏好，所有组件只需读取 `is_reduced_motion(cx)`。",
        "Centralizes `ReducedMotionChoice` so every component honors reduced-motion preferences via a single `is_reduced_motion(cx)` call.",
    )],
    motion: &[
        Bilingual::new(
            "弹簧解析解逐帧对比 Motion/Framer 曲线误差 < 0.5px，覆盖 `snappy`、`smooth`、`morph`、`bouncy`、`gentle` 全部预设。",
            "Analytic spring solver matches Motion reference curves within 0.5px across all Arc presets (`snappy`, `smooth`, `morph`, `bouncy`, `gentle`).",
        ),
        Bilingual::new(
            "内置 `CurveTrace` 与 `max_curve_error_pct` 校验器，保障每个组件满足 DoD < 5% 动效曲线误差阈值。",
            "Includes `CurveTrace` and `max_curve_error_pct` to enforce the < 5% curve-error DoD gate in unit tests.",
        ),
    ],
    responsive: &[Bilingual::new(
        "所有几何插值与手势速度均基于逻辑像素（`Pixels`），跨 Windows / macOS / Linux 不同 DPI 缩放保持一致物理手感。",
        "All geometry and velocity calculations operate in logical `Pixels`, maintaining consistent physical feel across DPI scales on Windows, macOS, and Linux.",
    )],
    performance: &[
        Bilingual::new(
            "纯解析闭式公式求解（O(1) 每通道），不依赖固定步长数值积分，帧率波动下无发散或抖动。",
            "Closed-form O(1) analytic evaluation per channel — immune to frame-rate jitter or numerical instability.",
        ),
        Bilingual::new(
            "静止通道不触发 `request_animation_frame()`，保持空闲 0% 唤醒。",
            "Settled channels stop requesting frames immediately for 0% idle wakeups.",
        ),
    ],
    ai_notes: &[
        Bilingual::new(
            "本层包含全部 12 项 P0 能力（弹簧、贝塞尔、Presence、FLIP 共享布局、拖拽与橡胶阻力、惯性投影、路径截断/变形、梯度遮罩、视口入场等）。",
            "Contains all 12 P0 capabilities (springs, cubic beziers, Presence, shared-layout FLIP, drag & rubber-band, inertia projection, path slice/morph, gradients, in-view).",
        ),
        Bilingual::new(
            "若某组件出现跨组件通用动效缺口，应按 AGENTS.md 铁律回灌到 `arc-motion`，而非在单组件里堆临时补丁。",
            "Any reusable motion gap discovered during porting must be promoted into `arc-motion` rather than patched ad-hoc inside a single component.",
        ),
    ],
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

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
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
                            .child(
                                locale.text("触发弹簧 + 路径绘制", "Toggle Spring + PathLength"),
                            ),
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
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S4)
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
                            .bg(colors.surface)
                            .border_1()
                            .border_color(colors.border)
                            .child(
                                canvas(
                                    |_, _, _| {},
                                    move |bounds, _, window, _| {
                                        let sliced =
                                            check_path.slice(0.0, draw_progress.clamp(0.0, 1.0));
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
                    ),
            )
            .when(presence.should_render(), |this| {
                this.child(
                    div()
                        .w(px(360.0))
                        .p(Spacing::S4)
                        .mt(blur.offset_y)
                        .rounded(Radii::CONTROL)
                        .bg(colors.surface)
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
            });

        ComponentDocPage::new(&P0_MOTION_DOC, preview)
    }
}
