//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `SlopeChart`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, SlopeChart, SlopeItem};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static SLOPE_CHART_DOC: ComponentDoc = ComponentDoc {
    id: "slope-chart",
    stage: "P6",
    registry_id: "slope-chart",
    name: Bilingual::new("斜率图 Slope chart", "Slope chart"),
    description: Bilingual::new(
        "双时刻排名与数值对比图：内置一维标签防重叠扩散算法、细引导线、排名升降徽标（↑/↓/=）、高亮主题项、最近斜线命中检测与终点排名序键盘遍历。",
        "Two-moment rank and magnitude comparison chart with 1D collision-avoiding label spreading, leader lines, rank-delta badges (↑/↓/=), highlighted focus items, nearest-line pointer hit testing, and end-rank keyboard traversal.",
    ),
    preview_code: r#"SlopeChart::new("adoption", "Framework adoption", "2024", "2026", items)
    .unit("%")
    .highlight("rust")
    .show_rank_change(true)"#,
    when_to_use: &[
        Bilingual::new(
            "对比多个对象在两个关键时间点（如去年 vs 今年、改版前 vs 改版后）的数值变化与排名超越。",
            "Use to compare both magnitude changes and rank crossings across two key moments (before vs after, YoY).",
        ),
        Bilingual::new(
            "希望突出 1–2 个主角条目，其余条目作为灰阶参照背景时。",
            "Use when spotlighting 1–2 hero series while keeping peers as quiet contextual slopes.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要观察 3 个以上连续时间点的中间波动轨迹时，请改用 `LineChart`。",
        "Use `LineChart` when intermediate trajectory across 3+ timestamps matters.",
    )],
    usage_intro: Bilingual::new(
        "当多个条目在左列或右列数值非常接近时，组件自动通过约束扩散算法错开标签并绘制细引导线连接至真实端点，确保零重叠；悬停任意斜线或标签都会即时联动。",
        "Close values automatically spread labels apart with leader lines back to their true anchor coordinates so labels never collide; hovering lines or labels stays synced.",
    ),
    usage_code: r#"SlopeChart::new("scores", "NPS benchmark", "Q1", "Q4", items)
    .highlight("arc")
    .height(340.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "start_label / end_label",
            ty: "SharedString / SharedString",
            default: "required",
            description: Bilingual::new(
                "左右两列的时期表头文案。",
                "Column header labels for start and end moments.",
            ),
        },
        ApiPropDoc {
            name: "data",
            ty: "Vec<SlopeItem>",
            default: "required",
            description: Bilingual::new(
                "对比项数组（id、名称、start 值与 end 值）。",
                "Items with id, label, start value, and end value.",
            ),
        },
        ApiPropDoc {
            name: "highlight / show_rank_change",
            ty: "Option<SharedString> / bool",
            default: "None / true",
            description: Bilingual::new(
                "高亮聚焦的条目 ID 与是否在右侧展示排名变化标记。",
                "Optional accented item ID and toggle for rank-change indicators.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "按终点列排名从高到低遍历各条目。",
                "Step through items ordered by end-column rank.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("清除当前聚焦条目。", "Clear focused slope item."),
        },
    ],
    accessibility: &[Bilingual::new(
        "斜率方向由直线倾角、数值差值与排名徽标三重冗余表达，不依赖颜色区分涨跌。",
        "Changes are redundantly encoded via slope angle, explicit start/end numbers, and rank-delta badges.",
    )],
    motion: &[Bilingual::new(
        "斜线从左端向右端按弹簧进度平滑绘出，悬停聚焦时平滑压暗非激活线条。",
        "Slopes draw smoothly from start to end via spring progress while hover dims non-focused peers.",
    )],
    responsive: &[Bilingual::new(
        "左右标签槽与中间斜线跨度按容器宽度自适应分配，引导线在发生扩散偏移时才自动出现。",
        "Label gutters and slope span adapt to container width, drawing leader lines only when labels are nudged.",
    )],
    performance: &[Bilingual::new(
        "点到线段最近距离命中检测在单画布内 O(N) 完成，无需复杂 DOM 叠加。",
        "O(N) point-to-segment distance hit testing runs cleanly inside a single canvas.",
    )],
    ai_notes: &[Bilingual::new(
        "条目数建议控制在 4–9 条；若存在特别关注的对象，通过 `.highlight(id)` 赋予主题强调色效果最佳。",
        "Works best with 4–9 items; pass `.highlight(id)` when one item is the narrative anchor.",
    )],
};

pub struct SlopeChartStory {
    show_ranks: bool,
}

impl SlopeChartStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { show_ranks: true }
    }
}

impl Render for SlopeChartStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_rk = cx.entity().clone();

        let items = vec![
            SlopeItem::new("rust", "Rust", 28.0, 62.0),
            SlopeItem::new("ts", "TypeScript", 68.0, 74.0),
            SlopeItem::new("python", "Python", 71.0, 73.0),
            SlopeItem::new("go", "Go", 46.0, 51.0),
            SlopeItem::new("swift", "Swift", 34.0, 39.0),
            SlopeItem::new("cpp", "C++", 49.0, 41.0),
            SlopeItem::new("java", "Java", 54.0, 44.0),
        ];

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().items_center().gap(Spacing::S2).child(
                    Button::new("story-slope-ranks")
                        .label(if self.show_ranks {
                            if locale == Locale::ZhCn {
                                "隐藏排名变化徽标"
                            } else {
                                "Hide rank deltas"
                            }
                        } else if locale == Locale::ZhCn {
                            "显示排名变化徽标"
                        } else {
                            "Show rank deltas"
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_rk.update(cx, |this, cx| {
                                this.show_ranks = !this.show_ranks;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                SlopeChart::new(
                    "story-slope-demo",
                    items,
                    if locale == Locale::ZhCn {
                        "开发者最喜爱语言占比变化"
                    } else {
                        "Most admired languages shift"
                    },
                    "2023",
                    "2026",
                )
                .format_value(|v| format!("{v:.0}%"))
                .highlight_key("rust")
                .ranks(self.show_ranks)
                .height(330.0),
            );

        ComponentDocPage::new(&SLOPE_CHART_DOC, preview).into_any_element()
    }
}
