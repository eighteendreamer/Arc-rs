//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `expandable-text`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, ExpandableText};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const EXPANDABLE_TEXT_DOC: ComponentDoc = ComponentDoc {
    id: "expandable-text",
    stage: "P3",
    registry_id: "expandable-text",
    name: Bilingual::new("可展开段落文本 Expandable text", "Expandable text"),
    description: Bilingual::new(
        "将长文本截断至指定行数（默认 3 行）并在末行叠加 `1.6lh` 柔和底部渐隐遮罩：点击「阅读更多」沿 `cubic-bezier(0.32, 0.5, 0.2, 1)` 以按展开距离自适应的时长（展开 500–600ms、收起 400–450ms）平滑推开高度，遮罩随 `(1 - p)^1.35 * 0.96` 同步退去；「阅读更多 / 收起段落」共用同一宽度槽位，切换时右侧 16px 尖角绝不水平跳动。",
        "Clamps long paragraphs to `lines` (default 3) with a `1.6lh` soft bottom fade: opening glides along `cubic-bezier(0.32, 0.5, 0.2, 1)` over a distance-scaled duration (500–600ms open, 400–450ms close) while the fade lifts via `(1 - p)^1.35 * 0.96`; dual labels share one fixed-width slot so the 16px rotating chevron never jumps horizontally.",
    ),
    preview_code: r#"ExpandableText::new("release-notes", paragraph)
    .lines(3)
    .more_label("阅读更多")
    .less_label("收起段落")"#,
    when_to_use: &[Bilingual::new(
        "发行说明、评论正文、商品描述或作者简介——前几行足以传达主旨，读者按需展开全文。",
        "Release notes, reviews, bios, or descriptions where the opening lines give context and full copy is opt-in.",
    )],
    when_not_to_use: &[Bilingual::new(
        "带独立标题栏的整块折叠区域——请改用 `Accordion` 或 `ExpandableCard`。",
        "Titled sections or structured cards — use `Accordion` or `ExpandableCard` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `ExpandableText::new(id, content)` 包裹长段落，调用 `.lines(3)` 指定收起时保留的行数；若实际文本高度未超过截断高度，底部渐变与切换按钮会自动隐藏。",
        "Wrap copy in `ExpandableText::new(id, content)` and configure `.lines(3)`. If the text fits within the clamp, both the fade and toggle button hide automatically.",
    ),
    usage_code: r#"use arc_ui::ExpandableText;

ExpandableText::new("article-excerpt", body_view)
    .lines(3)
    .more_label("Read more")
    .less_label("Show less")
    .on_expanded_change(|open, _, cx| { /* optional callback */ })"#,
    api_props: &[
        ApiPropDoc {
            name: "ExpandableText::new(id, content)",
            ty: "(impl Into<ElementId>, impl IntoElement)",
            default: "—",
            description: Bilingual::new(
                "创建可展开文本容器并传入段落内容。",
                "Creates an expandable text block wrapping `content`.",
            ),
        },
        ApiPropDoc {
            name: ".lines(usize)",
            ty: "usize",
            default: "3",
            description: Bilingual::new(
                "收起状态下展示的行数（每行 21px 标准正文行高）。",
                "Number of visible lines while collapsed (`21px` body line height per line).",
            ),
        },
        ApiPropDoc {
            name: ".more_label(SharedString) / .less_label(SharedString)",
            ty: "SharedString",
            default: "\"Read more\" / \"Show less\"",
            description: Bilingual::new(
                "收起与展开状态的按钮文案，共享最大宽度槽位并带 ±4px 垂直交叉淡入淡出。",
                "Collapsed and expanded toggle labels sharing one width slot with ±4px vertical crossfade.",
            ),
        },
        ApiPropDoc {
            name: ".default_expanded(bool) / .expanded(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "初始展开状态或受控展开状态。",
                "Initial or controlled expanded state.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Enter / Space",
        action: Bilingual::new(
            "展开或收起文本段落（中途按键可从当前高度平滑反向）。",
            "Toggles the text open or closed, reversing smoothly from the current height if mid-flight.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "切换按钮声明 `Role::Button` 与 `aria_expanded(is_expanded)`；文本未溢出时自动移除按钮。",
        "Toggle button exposes `Role::Button` and `aria_expanded(is_expanded)` and is omitted when text fits.",
    )],
    motion: &[Bilingual::new(
        "单一归一化进度 `progress (0..=1)` 同时驱动高度、底部 `1.6lh` 渐变遮罩 `(1 - p)^1.35 * 0.96`、按钮双标签交叉漂移（`±4px` + `BlurFallback 2px`）以及 `16px` 尖角 `0°..=180°` 旋转；展开时长 `0.50 + min(d/1600, 0.10)s`，收起时长 `0.40 + min(d/2000, 0.05)s`。",
        "A single `progress (0..=1)` value drives height, the `1.6lh` bottom fade `(1 - p)^1.35 * 0.96`, dual-label `±4px` crossfade, and `0°..=180°` chevron rotation along `cubic-bezier(0.32, 0.5, 0.2, 1)`.",
    )],
    responsive: &[Bilingual::new(
        "实时测量内容完整高度，仅当 `full_height > clamp_height + 1px` 时才激活截断与切换按钮。",
        "Measures full content height on layout and only clamps when `full_height > clamp_height + 1px`.",
    )],
    performance: &[Bilingual::new(
        "过渡完成后停止动画帧请求；完全展开后底部渐变遮罩强度归零并不再绘制。",
        "Requests animation frames only while transitioning; omits the gradient overlay once fully open.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/expandable-text/expandable-text.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/expandable-text/expandable-text.tsx` & `.module.css`.",
    )],
};

pub struct ExpandableTextStory {
    lines: usize,
}

impl ExpandableTextStory {
    pub fn new() -> Self {
        Self { lines: 3 }
    }
}

impl Render for ExpandableTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let lines = self.lines;
        let view_2 = cx.entity().downgrade();
        let view_3 = cx.entity().downgrade();
        let view_4 = cx.entity().downgrade();

        let p1 = locale.text(
            "在界面排版中，长段落如果直接以硬边界截断，最后一行文字常常像被刀锋切开一样突兀。ExpandableText 在截断窗口底部铺设了一层 1.6 倍行高的柔和渐变遮罩，让末尾行自然溶入卡片背景。",
            "In editorial interfaces, clamping a long paragraph with a hard clip leaves the last visible line looking abruptly sliced. ExpandableText lays a 1.6-line soft gradient over the bottom edge so the trailing line dissolves calmly into the surface.",
        );
        let p2 = locale.text(
            "当读者点击「阅读更多」时，高度、遮罩浓度、双标签交叉位移与 16px 旋转尖角全部绑定在同一条归一化进度 progress (0..=1) 上。随着高度沿 cubic-bezier(0.32, 0.5, 0.2, 1) 柔和推开，新露出的文字从渐变雾气中浮现，而不是被硬生生揭开。",
            "When the reader clicks 'Read more', height, mask strength, dual-label crossfade, and the 16px chevron rotation all follow a single normalized progress value along cubic-bezier(0.32, 0.5, 0.2, 1). Newly revealed lines rise through the soft edge instead of being uncovered by a hard line.",
        );
        let p3 = locale.text(
            "展开耗时（500–600ms）与收起耗时（400–450ms）会根据文本跨越的像素距离微幅调整，且中途再次点击会直接从当前高度与进度平滑反向，绝不跳帧。下方的短文本对照卡片由于总高度未超出 3 行，会自动隐藏渐变与切换按钮。",
            "Opening (500–600ms) and closing (400–450ms) scale gently with travel distance, and a click mid-flight reverses smoothly from the current height. The short comparison note below fits within 3 lines, so its fade and toggle button hide automatically.",
        );

        let long_body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(div().w_full().child(p1))
            .child(div().w_full().child(p2))
            .child(div().w_full().child(p3));

        let short_body = div().w_full().child(locale.text(
            "这段简短说明不足两行，因此组件自动判定无需截断，不显示底部渐隐与「阅读更多」按钮。",
            "This short note fits easily within two lines, so the component omits the fade mask and toggle button automatically.",
        ));

        let controls = div()
            .w_full()
            .max_w(px(580.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("exp-text-lines-2")
                            .size(ButtonSize::Sm)
                            .variant(if lines == 2 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("截断 2 行", "2 lines"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_2.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.lines = 2;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("exp-text-lines-3")
                            .size(ButtonSize::Sm)
                            .variant(if lines == 3 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("截断 3 行", "3 lines"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_3.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.lines = 3;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("exp-text-lines-4")
                            .size(ButtonSize::Sm)
                            .variant(if lines == 4 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("截断 4 行", "4 lines"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_4.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.lines = 4;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );
        let preview = div()
            .w_full()
            .max_w(px(580.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .w_full()
                    .p(Spacing::S5)
                    .rounded(Radii::SURFACE)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(locale.text(
                                "设计札记：柔和边缘与距离自适应缓动",
                                "Design Note: Soft Edge Mask & Distance-Adaptive Ease",
                            )),
                    )
                    .child(
                        ExpandableText::new("demo-expandable-text-long", long_body)
                            .lines(lines)
                            .surface_color(colors.surface)
                            .more_label(locale.text("阅读更多", "Read more"))
                            .less_label(locale.text("收起段落", "Show less")),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .p(Spacing::S4)
                    .rounded(Radii::SURFACE)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "未溢出短文本对照（自动隐藏按钮）",
                                "Non-overflowing short text (toggle auto-hidden)",
                            )),
                    )
                    .child(
                        ExpandableText::new("demo-expandable-text-short", short_body)
                            .lines(3)
                            .surface_color(colors.surface_muted)
                            .more_label(locale.text("阅读更多", "Read more"))
                            .less_label(locale.text("收起段落", "Show less")),
                    ),
            );

        ComponentDocPage::new(&EXPANDABLE_TEXT_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
