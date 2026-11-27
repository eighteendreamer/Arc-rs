//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `segmented-control`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Segment, SegmentedControl};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SEGMENTED_CONTROL_DOC: ComponentDoc = ComponentDoc {
    id: "segmented-control",
    stage: "P2",
    registry_id: "segmented-control",
    name: Bilingual::new("分段控制器 Segmented control", "Segmented control"),
    description: Bilingual::new(
        "沉降轨道上的抬升高亮胶囊：单枚表面胶囊沿 `motion.spring.morph` 在选项间滑行，支持悬停意图预加载（`on_option_intent`）与窄屏水平溢出渐隐。",
        "Raised selection pill on a sunken track gliding on `motion.spring.morph`, with hover preloading (`on_option_intent`) and 20px overflow edge fades.",
    ),
    preview_code: r#"SegmentedControl::new("timeframe")
    .value(self.range.clone())
    .options([
        Segment::new("day", "按日"),
        Segment::new("week", "按周").accessory("7"),
        Segment::new("month", "按月"),
    ])
    .on_option_intent(|val, _, _| { /* prefetch data */ })
    .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
        this.range = v.clone();
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "2–5 个互斥视图或时间粒度切换（日/周/月、列表/网格、代码/预览）。",
        "2–5 mutually exclusive view modes or timeframes (Day/Week/Month, List/Grid).",
    )],
    when_not_to_use: &[
        Bilingual::new(
            "需要同时开启多个开关状态——应使用 Toggle group（多选模式）。",
            "Multiple simultaneous active options — use Toggle group in Multiple mode.",
        ),
        Bilingual::new(
            "每个分段都需要独立的内容面板与复杂切换动画——应使用 Tabs。",
            "Full tab panels with directional transitions — use Tabs.",
        ),
    ],
    usage_intro: Bilingual::new(
        "用 `Segment::new(value, label)` 构造选项（可附加 `.accessory(...)` 徽标），传入 `SegmentedControl` 并监听 `.on_value_change(...)`。",
        "Construct `Segment` options with optional `.accessory(...)` badges and bind `.value(...)` + `.on_value_change(...)`.",
    ),
    usage_code: r#"use arc_ui::{Segment, SegmentedControl};

SegmentedControl::new("view-switch")
    .default_value("grid")
    .options([Segment::new("list", "列表"), Segment::new("grid", "网格")])"#,
    api_props: &[
        ApiPropDoc {
            name: ".options(iter)",
            ty: "Vec<Segment>",
            default: "[]",
            description: Bilingual::new(
                "分段列表，每项含 `value`、`label` 与可选 `accessory` 附属标签。",
                "Segment items with value, label, and optional accessory badge.",
            ),
        },
        ApiPropDoc {
            name: ".value / .default_value",
            ty: "SharedString",
            default: "首项",
            description: Bilingual::new(
                "受控或非受控当前选中分段。",
                "Controlled or uncontrolled selected segment.",
            ),
        },
        ApiPropDoc {
            name: ".on_option_intent(fn)",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "指针移入分段时立即触发，用于在点击前预加载目标视图数据。",
                "Fired on pointer hover before click to warm caches or prefetch data.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在分段间循环切换并驱动高亮胶囊滑行。",
                "Cycles active segment left/right with FLIP pill glide.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new("跳转至首段或末段。", "Selects the first or last segment."),
        },
    ],
    accessibility: &[Bilingual::new(
        "每个分段采用 `gpui_kit::base::Button` 暴露 `Role::Button` 与清晰文本名称，且字重恒定避免选中抖动。",
        "Each segment uses `gpui_kit::base::Button` (`Role::Button`) with constant font weight so labels never shift.",
    )],
    motion: &[Bilingual::new(
        "单枚抬升胶囊（`surface` 背景 + `1px` 边框）通过 `sample_shared_layout` 与 `motion.spring.morph` 在所有文字下方物理滑行。",
        "One raised highlight pill glides beneath labels via `sample_shared_layout` (`motion.spring.morph`).",
    )],
    responsive: &[Bilingual::new(
        "宽度受限时轨道支持滚轮水平滚动，并在有隐藏内容的一侧绘制 `20px` `EdgeFadeMask` 渐隐。",
        "Scrolls horizontally on narrow containers with `20px` `EdgeFadeMask` fades on overflowing sides.",
    )],
    performance: &[Bilingual::new(
        "底层单 Canvas 渲染滑行高亮，静止态零重绘帧。",
        "Single backdrop canvas paints the gliding pill with zero idle frame requests.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/segmented-control/segmented-control.tsx`；已单测验证点击切换与按钮角色。",
        "Upstream reference: `Arc源码/arc-library/registry/components/segmented-control/segmented-control.tsx`; click selection is unit-tested.",
    )],
};

pub struct SegmentedControlStory {
    range: SharedString,
    last_intent: Option<SharedString>,
}

impl SegmentedControlStory {
    pub fn new() -> Self {
        Self {
            range: "week".into(),
            last_intent: None,
        }
    }
}

impl Render for SegmentedControlStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                SegmentedControl::new("story-segmented-range")
                    .label(locale.text("统计周期", "Timeframe"))
                    .value(self.range.clone())
                    .options([
                        Segment::new("day", locale.text("今日", "Day")),
                        Segment::new("week", locale.text("本周", "Week")).accessory("7d"),
                        Segment::new("month", locale.text("本月", "Month")).accessory("30d"),
                        Segment::new("quarter", locale.text("季度", "Quarter")),
                    ])
                    .on_option_intent(cx.listener(|this, v: &SharedString, _, cx| {
                        if this.last_intent.as_ref() != Some(v) {
                            this.last_intent = Some(v.clone());
                            cx.notify();
                        }
                    }))
                    .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                        this.range = v.clone();
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{}: {}  ·  {}: {}",
                        locale.text("当前选中", "Selected"),
                        self.range,
                        locale.text("悬停预加载意图", "Hover intent"),
                        self.last_intent.as_deref().unwrap_or("—"),
                    )),
            )
            .child(
                div()
                    .max_w(px(230.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "230px 窄容器溢出（滚轮可横向滚动）：",
                                "230px overflow container (scroll horizontally):",
                            )),
                    )
                    .child(
                        SegmentedControl::new("story-segmented-overflow")
                            .default_value("mon")
                            .options([
                                Segment::new("mon", locale.text("周一", "Mon")),
                                Segment::new("tue", locale.text("周二", "Tue")),
                                Segment::new("wed", locale.text("周三", "Wed")),
                                Segment::new("thu", locale.text("周四", "Thu")),
                                Segment::new("fri", locale.text("周五", "Fri")),
                                Segment::new("sat", locale.text("周六", "Sat")),
                            ]),
                    ),
            );

        ComponentDocPage::new(&SEGMENTED_CONTROL_DOC, preview)
    }
}
