//! AiOrb：用户参考图的十五形态点阵球；动态编排为本地设计。
use crate::doc_page::{
    ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, PreviewAlign, PreviewConfig,
    PreviewScroll, PreviewSize,
};
use arc_tokens::{
    Accent, ActiveArcTheme as _, AiOrbTokens as T, ArcColors, Radii, Spacing, ThemeMode, Typography,
};
use arc_ui::{AiOrb, AiOrbTone, AiOrbVariant, ScrubInput, Select, SelectOption, Switch};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, TestSupportExt as _, Window,
    base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "ai-orb",
    stage: "P5",
    registry_id: "ai-orb",
    name: Bilingual::new("AI 状态光球 AiOrb", "AI orb"),
    description: Bilingual::new(
        "球面点阵状态指示器：按参考图排列的 15 种单色粒子形态，具有前后景点径、明暗与透视纵深；不是实心圆或圆环加载器。",
        "A spherical dot-matrix indicator with 15 monochrome forms, depth lighting and perspective — not solid dots or ring spinners.",
    ),
    preview_code: r#"AiOrb::new("orb")
    .variant(AiOrbVariant::WorkingGyro)
    .size(48.0)"#,
    when_to_use: &[Bilingual::new(
        "Agent 工作、搜索、推理、后台任务及上下文压缩状态。",
        "Agent work, search, reasoning, background tasks and context compaction.",
    )],
    when_not_to_use: &[Bilingual::new(
        "不要代替百分比进度条，也不要仅靠粒子动画传达错误原因。",
        "Not a replacement for quantified progress or explicit error details.",
    )],
    usage_intro: Bilingual::new(
        "variant 指定参考形态，state 保留宿主语义映射；默认单色并跟随主题前景。黑底总览单独传入暗色主题前景，不受全局浅色主题影响。",
        "variant selects a reference form; state preserves semantic mapping. The component defaults to the theme foreground. The black showcase uses a paired dark palette.",
    ),
    usage_code: r#"use arc_ui::{AiOrb, AiOrbState, AiOrbVariant};
AiOrb::new("agent-orb")
    .state(AiOrbState::Reasoning)
    .variant(AiOrbVariant::ReasoningTwins)
    .size(48.0)
    .settle_ms(0.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "variant",
            ty: "AiOrbVariant",
            default: "state.variant()",
            description: Bilingual::new(
                "参考图的 15 种形态，优先于语义自动映射。",
                "One of 15 reference forms; overrides semantic mapping.",
            ),
        },
        ApiPropDoc {
            name: "state",
            ty: "AiOrbState",
            default: "Idle",
            description: Bilingual::new(
                "保留原 10 个会话语义状态；默认统一单色。",
                "Preserves ten conversation states; monochrome by default.",
            ),
        },
        ApiPropDoc {
            name: "tone / color",
            ty: "AiOrbTone / Hsla",
            default: "Neutral",
            description: Bilingual::new(
                "显式覆盖粒子色；默认不再按状态自动染色。",
                "Optional particle color override; states no longer colorize automatically.",
            ),
        },
        ApiPropDoc {
            name: "size",
            ty: "f32",
            default: "48",
            description: Bilingual::new(
                "画布边长，最小 16px；球面和点径同比例缩放。",
                "Canvas size, minimum 16px; sphere and dots scale together.",
            ),
        },
        ApiPropDoc {
            name: "settle_ms",
            ty: "f32",
            default: "state rule",
            description: Bilingual::new(
                "0 持续动画；正数从切态锚点计时后冻结。done 默认 400ms，error 默认 600ms。",
                "Zero loops; positive values freeze relative to the state change. Done defaults to 400ms, error to 600ms.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "Role::Status；variant 或 state 提供默认名称，可用 aria_label 覆盖。",
        "Role::Status with a variant/state-derived name and optional aria_label override.",
    )],
    motion: &[Bilingual::new(
        "统一 MotionClock 驱动球面旋转、亮点与形变；切态从当前粒子位置过渡，减弱动画显示静帧。",
        "Shared MotionClock drives rotation, focus lighting and deformation; transitions start at the current particles. Reduced motion renders stills.",
    )],
    responsive: &[Bilingual::new(
        "组件按 size 等比缩放；五列总览在窄预览框内滚动，不挤成一行圆点。",
        "Component scales by size; the five-column showcase scrolls inside narrow preview frames.",
    )],
    performance: &[Bilingual::new(
        "每球 256 个稳定粒子，按深度绘制圆角 quad；静止后停止请求动画帧。",
        "256 stable particles per orb, depth-sorted rounded quads; settled orbs stop requesting animation frames.",
    )],
    ai_notes: &[Bilingual::new(
        "以用户第二张静态图为外观依据，本地没有对应上游源码；动态节奏为本地设计，未声称原动画曲线、像素差或 120fps 已验收。",
        "Appearance follows the user's second still reference. No matching upstream source is available locally; motion is locally designed, not certified for source-curve parity, pixel difference or 120fps.",
    )],
};

pub struct AiOrbStory {
    variant: AiOrbVariant,
    size: f64,
    settle: f64,
    tone_override: bool,
}
impl AiOrbStory {
    pub fn new() -> Self {
        Self {
            variant: AiOrbVariant::Working,
            size: T::SIZE as f64,
            settle: 0.0,
            tone_override: false,
        }
    }
}
fn cell(element: impl IntoElement) -> gpui_kit::AnyElement {
    div().flex_1().min_w_0().child(element).into_any_element()
}
impl Render for AiOrbStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let dark = ArcColors::resolve(ThemeMode::Dark, Accent::Neutral);
        // 固定五列三行，不另放一个大 orb，也不嵌套白色卡片。
        let preview = div()
            .id("orb-reference-grid")
            .test_support()
            .w_full()
            .min_w(T::PREVIEW_MIN_WIDTH)
            .flex()
            .flex_col()
            .py(Spacing::S8)
            .px(Spacing::S4)
            .bg(T::preview_background())
            .text_color(dark.text_secondary)
            .children(AiOrbVariant::ALL.chunks(5).map(|variants| {
                div()
                    .w_full()
                    .flex()
                    .children(variants.iter().map(|variant| {
                        div()
                            .flex_1()
                            .min_w_0()
                            .h(T::PREVIEW_ROW_HEIGHT)
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(Spacing::S3)
                            .child(
                                AiOrb::new(SharedString::from(format!(
                                    "orb-gallery-{}",
                                    *variant as usize
                                )))
                                .variant(*variant)
                                .color(dark.foreground)
                                .size(T::SIZE),
                            )
                            .child(
                                div()
                                    .text_size(T::PREVIEW_LABEL)
                                    .font_family(T::PREVIEW_FONT)
                                    .whitespace_nowrap()
                                    .child(variant.label()),
                            )
                    }))
            }));
        let variant_select = Select::new("orb-variant", "variant")
            .options(
                AiOrbVariant::ALL
                    .map(|v| SelectOption::new(v.label(), v.label()))
                    .to_vec(),
            )
            .value(self.variant.label())
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                if let Some(variant) = AiOrbVariant::ALL
                    .into_iter()
                    .find(|v| v.label() == value.as_ref())
                {
                    this.variant = variant;
                    cx.notify();
                }
            }));
        let panel = div()
            .id("ai-orb-panel")
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .p(Spacing::S4)
            .rounded(Radii::CONTROL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_raised)
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_semibold()
                    .child("Customize · 单独形态"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S4)
                    .child(
                        AiOrb::new("orb-demo")
                            .variant(self.variant)
                            .size(self.size as f32)
                            .tone(if self.tone_override {
                                AiOrbTone::Violet
                            } else {
                                AiOrbTone::Neutral
                            })
                            .settle_ms(self.settle as f32),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .child(self.variant.label()),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_end()
                    .gap(Spacing::S3)
                    .children([
                        cell(variant_select),
                        cell(
                            ScrubInput::new("orb-size", "Size")
                                .value(self.size)
                                .min(24.)
                                .max(96.)
                                .step(2.)
                                .precision(0)
                                .unit("px")
                                .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                                    this.size = *value;
                                    cx.notify();
                                })),
                        ),
                    ]),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_end()
                    .gap(Spacing::S3)
                    .children([
                        cell(
                            ScrubInput::new("orb-settle", "Settle")
                                .value(self.settle)
                                .min(0.)
                                .max(2000.)
                                .step(50.)
                                .precision(0)
                                .unit("ms")
                                .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                                    this.settle = *value;
                                    cx.notify();
                                })),
                        ),
                        cell(
                            Switch::new("orb-tone")
                                .label("Tone override (violet)")
                                .checked(self.tone_override)
                                .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                    this.tone_override = *value;
                                    cx.notify();
                                })),
                        ),
                    ]),
            );
        ComponentDocPage::new(&DOC, preview)
            .preview_frame(PreviewConfig {
                size: PreviewSize::Large,
                vertical: PreviewAlign::Center,
                horizontal: PreviewAlign::Center,
                scroll: PreviewScroll::Both,
            })
            .preview_panel(panel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt as _};
    #[gpui_kit::test]
    fn ai_orb_reference_has_fifteen_cells_and_external_controls(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let (view, window) = cx.add_window_view(|_, _| AiOrbStory::new());
        window.update(|w, cx| {
            w.render_frame(cx);
            let grid = w.find("orb-reference-grid").bounds();
            for i in 0..15 {
                let bounds = w
                    .find(SharedString::from(format!("orb-gallery-{i}")))
                    .bounds();
                assert!(bounds.top() >= grid.top() && bounds.bottom() <= grid.bottom());
                if i % 5 > 0 {
                    let previous = w
                        .find(SharedString::from(format!("orb-gallery-{}", i - 1)))
                        .bounds();
                    assert!((bounds.top() - previous.top()).abs() < gpui_kit::px(1.0));
                    assert!(bounds.left() > previous.right());
                }
            }
            assert!(w.find("ai-orb-panel").bounds().top() > grid.bottom());
            w.click("orb-tone", cx);
            assert!(view.read(cx).tone_override);
        });
    }
}
