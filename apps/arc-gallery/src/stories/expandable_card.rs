//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `expandable-card`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, ExpandableCard};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div,
};

use crate::doc_page::{
    ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc, PreviewConfig,
};

const EXPANDABLE_CARD_DOC: ComponentDoc = ComponentDoc {
    id: "expandable-card",
    stage: "P3",
    registry_id: "expandable-card",
    name: Bilingual::new("可展开形变卡片 Expandable card", "Expandable card"),
    description: Bilingual::new(
        "宽高双轴同步形变卡片：以真实像素尺寸（而非缩放变换）在 `spring.smooth (0.35s, bounce 0)` 上同时拉伸宽度（`width -> expanded_width`）与高度（`0 -> auto`），保证文字、边框与圆角全程不变形；内层详情始终按最终展开宽度排版以避免折行跳动；打开时延时 120ms 淡入详情，从已停稳状态关闭时先让详情 100ms 淡出并保持外框 60ms（中途反悔则跳过等待立即反转）。",
        "Two-axis morphing card: animates real pixel width (`width -> expanded_width`) and height (`0 -> auto`) on `spring.smooth (0.35s, bounce 0)` so text, borders, and corner radii never distort; inner details stay laid out at the final expanded width to prevent reflow; open delays detail fade-in by 120ms, while a settled close fades details out in 100ms with a 60ms box hold (skipped on mid-flight reversal).",
    ),
    preview_code: r#"ExpandableCard::new("build-card", "生产环境构建 #1042")
    .description("3 个阶段已完成 · 耗时 42.8s")
    .width(420.0)
    .expanded_width(600.0)
    .content(details_body)"#,
    when_to_use: &[Bilingual::new(
        "摘要卡片点击后需要同时横向拓宽并纵向展开以容纳日志、表格或分步详情。",
        "Summary cards that need to widen sideways and expand downward to reveal logs, metrics, or detail rows.",
    )],
    when_not_to_use: &[Bilingual::new(
        "多个并列条目互斥展开的垂直列表——请改用 `Accordion`。",
        "Vertical lists of mutually exclusive rows — use `Accordion` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `ExpandableCard::new(id, title)` 创建卡片，使用 `.width(collapsed_px)` 与 `.expanded_width(expanded_px)` 设置收起与展开宽度上限；副标题动态变更时会自动触发垂直切换过渡。",
        "Create with `ExpandableCard::new(id, title)`, configure `.width(collapsed_px)` and `.expanded_width(expanded_px)` caps, and pass detail content via `.content(...)`.",
    ),
    usage_code: r#"use arc_ui::ExpandableCard;

ExpandableCard::new("deploy-card", "边缘节点集群 us-east")
    .description(live_summary)
    .width(420.0)
    .expanded_width(600.0)
    .default_expanded(false)
    .content(cluster_metrics)"#,
    api_props: &[
        ApiPropDoc {
            name: "ExpandableCard::new(id, title)",
            ty: "(impl Into<ElementId>, impl Into<SharedString>)",
            default: "—",
            description: Bilingual::new(
                "创建可展开卡片并设置主标题。",
                "Creates an expandable card with the given ID and title.",
            ),
        },
        ApiPropDoc {
            name: ".description(SharedString)",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "卡片副标题（等宽数字友好），文本变更时自动触发滚动切换动画。",
                "Summary subtitle; live text updates animate smoothly.",
            ),
        },
        ApiPropDoc {
            name: ".width(f32) / .expanded_width(f32)",
            ty: "Option<f32>",
            default: "container width",
            description: Bilingual::new(
                "收起状态与展开状态的宽度上限（px），自动居中并受父容器可用宽度夹取。",
                "Collapsed and expanded width caps in `px`, centered and clamped to available track width.",
            ),
        },
        ApiPropDoc {
            name: ".default_expanded(bool) / .expanded(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "初始展开状态或受控展开状态。",
                "Uncontrolled initial expanded state or controlled expanded state.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Esc",
        action: Bilingual::new(
            "在展开状态下收起卡片并将焦点移回头部触发器。",
            "Collapses an expanded card and returns focus to the header trigger.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "头部触发器声明 `Role::Button` 与 `aria_expanded(is_expanded)`；收起完成后内部详情面板从树中卸载。",
        "Header trigger exposes `Role::Button` and `aria_expanded(is_expanded)`; closed details unmount once collapsed.",
    )],
    motion: &[Bilingual::new(
        "外框宽高与箭头旋转共享 `spring.smooth (0.35s, bounce 0)`；展开时详情延时 `120ms` 后在 `220ms` 内淡入；停稳后（`> 450ms`）关闭时详情先在 `100ms` 内淡出，外框延迟 `60ms` 再收缩；若在动画途中（`<= 450ms`）再次点击，则跳过 `60ms` 延迟直接带着当前弹簧速度反向。",
        "Width, height, and arrow share `spring.smooth (0.35s, bounce 0)`; open fades details in after a `120ms` delay over `220ms`; a settled close (`> 450ms`) fades details in `100ms` while holding the box for `60ms` (skipped on mid-flight reversal).",
    )],
    responsive: &[Bilingual::new(
        "外层轨道实时测量可用宽度 `room`，自动将 `width` 与 `expanded_width` 夹取在容器范围内。",
        "The centering track measures available room and clamps both `width` and `expanded_width` automatically.",
    )],
    performance: &[Bilingual::new(
        "内层详情固定为 `expanded_width - 2px` 布局，宽高弹簧过渡期间零文本重排（Zero Reflow）。",
        "Inner details remain fixed at `expanded_width - 2px` so width morphing causes zero text reflow.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/expandable-card/expandable-card.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/expandable-card/expandable-card.tsx` & `.module.css`.",
    )],
};

pub struct ExpandableCardStory {
    summary_idx: usize,
}

impl ExpandableCardStory {
    pub fn new() -> Self {
        Self { summary_idx: 0 }
    }
}

impl Render for ExpandableCardStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let summary_idx = self.summary_idx;
        let view_cycle = cx.entity().downgrade();

        let summaries = [
            locale.text(
                "4 个边缘区域在线 · P99 延迟 18.4ms",
                "4 edge regions online · P99 latency 18.4ms",
            ),
            locale.text(
                "正在重平衡东京节点 · P99 延迟 21.2ms",
                "Rebalancing Tokyo edge · P99 latency 21.2ms",
            ),
            locale.text(
                "全部节点健康同步 · P99 延迟 14.9ms",
                "All nodes synchronized · P99 latency 14.9ms",
            ),
        ];

        let metrics = [
            (
                "us-east-1 (Virginia)",
                locale.text(
                    "正常 · 12.1ms · 4,820 req/s",
                    "Healthy · 12.1ms · 4,820 req/s",
                ),
            ),
            (
                "eu-central-1 (Frankfurt)",
                locale.text(
                    "正常 · 16.4ms · 3,190 req/s",
                    "Healthy · 16.4ms · 3,190 req/s",
                ),
            ),
            (
                "ap-northeast-1 (Tokyo)",
                locale.text(
                    "正常 · 18.4ms · 2,640 req/s",
                    "Healthy · 18.4ms · 2,640 req/s",
                ),
            ),
        ];

        let details = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_secondary)
                    .child(locale.text(
                        "外框从 420px 横向拓宽至 580px 并同时展开高度，内层始终按 578px 固定宽度排版，因此展开与收起途中文字绝不重新折行。",
                        "The card morphs from 420px to 580px wide while opening vertically; inner content stays laid out at 578px so lines never wrap or jump mid-flight.",
                    )),
            )
            .children(metrics.into_iter().map(|(region, stat)| {
                div()
                    .w_full()
                    .px(Spacing::S3)
                    .py(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .bg(colors.surface)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(region),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(stat),
                    )
            }));

        let controls = Button::new("expandable-card-cycle-desc")
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Ghost)
            .label(locale.text("切换实时摘要文案 (RollingText)", "Cycle live summary copy"))
            .on_click(move |_, _, cx| {
                if let Some(v) = view_cycle.upgrade() {
                    v.update(cx, |this, cx| {
                        this.summary_idx = (this.summary_idx + 1) % 3;
                        cx.notify();
                    });
                }
            });
        let preview = ExpandableCard::new(
            "demo-expandable-card",
            locale.text("全球边缘路由网关 v2.4", "Global Edge Routing Mesh v2.4"),
        )
        .description(summaries[summary_idx % summaries.len()])
        .width(420.0)
        .expanded_width(580.0)
        .content(details);

        ComponentDocPage::new(&EXPANDABLE_CARD_DOC, preview)
            .preview_frame(PreviewConfig::default())
            .preview_controls(controls)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{ElementId, TestAppContext, px, size, test::TestWindowExt as _};

    fn child(name: &'static str) -> ElementId {
        ElementId::NamedChild(ElementId::from("demo-expandable-card").into(), name.into())
    }

    #[gpui_kit::test]
    fn fixed_preview_keeps_bounds_and_external_controls_work(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| ExpandableCardStory::new());
        for width in [900.0, 420.0] {
            cx.simulate_resize(size(px(width), px(1000.0)));
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
                cx.update(|w, cx| {
                    install_arc_theme(mode, Accent::Neutral, cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    let frame = w.find("doc-preview-frame-expandable-card").bounds();
                    assert_eq!(frame.size.height, px(360.0));
                    assert!(frame.size.width <= px(width));
                    let controls = w.find("doc-preview-controls-expandable-card").bounds();
                    assert!(controls.bottom() <= frame.top());
                    let initial = view.read(cx).summary_idx;
                    w.click("expandable-card-cycle-desc", cx);
                    w.render_frame(cx);
                    assert_eq!(view.read(cx).summary_idx, (initial + 1) % 3);
                    w.click(child("trigger"), cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    assert!(w.try_find(child("panel")).is_some());
                    assert_eq!(w.find("doc-preview-frame-expandable-card").bounds(), frame);
                    let card = w.find("demo-expandable-card").bounds();
                    assert!(card.left() >= frame.left());
                    assert!(card.right() <= frame.right());
                    w.press("escape", cx);
                    w.render_frame(cx);
                    assert!(w.try_find(child("panel")).is_none());
                    assert_eq!(w.find("doc-preview-frame-expandable-card").bounds(), frame);
                });
            }
        }
    }
}
