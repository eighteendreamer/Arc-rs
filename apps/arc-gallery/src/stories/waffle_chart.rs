//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `WaffleChart`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, WaffleCategory, WaffleChart};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static WAFFLE_CHART_DOC: ComponentDoc = ComponentDoc {
    id: "waffle-chart",
    stage: "P6",
    registry_id: "waffle-chart",
    name: Bilingual::new("华夫饼图 Waffle chart", "Waffle chart"),
    description: Bilingual::new(
        "单位网格占比图（默认 10×10 = 100 格，每格代表 1%）：采用最大余数法无舍入偏差分配、最小移动持久单元重排、无色差次级形状编码与交互式图例预览/锁定。",
        "Unit grid proportion chart (default 10×10 = 100 cells, 1 cell = 1%) featuring Hamilton's largest-remainder allocation, minimal-movement cell reassignment, color-free secondary shape encoding, and interactive legend preview/pinning.",
    ),
    preview_code: r#"WaffleChart::new("survey", "Team engineering allocation", categories)
    .unit("hrs")
    .grid(10, 10)"#,
    when_to_use: &[
        Bilingual::new(
            "以直观可数的整数百分比展示构成比例（例如每 100 份中占多少份），比环形图更容易精确估计。",
            "Use when countable integer proportions (e.g. out of 100) communicate ratios more intuitively than circular arcs.",
        ),
        Bilingual::new(
            "需要在数据集切换时通过最小移动单元重排，让用户一眼看出份额如何增减转移。",
            "Use when switching snapshots so minimal-movement cell reassignment visually conveys share shifts.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要表达 0.1% 级高精度小数差异或超过 6 个类别时，请使用 `BarChart` 或表格。",
        "Use `BarChart` or a table when sub-1% precision or more than 6 categories are needed.",
    )],
    usage_intro: Bilingual::new(
        "默认使用 `emphasis` 突出核心类别，其余中性类别自动分配不同灰度与次级几何形状（方形/圆角/描边框），在无色彩或色弱环境下依然清晰可辨。",
        "Mark key categories with `.emphasis(true)`; neutral categories automatically receive distinct shades and secondary shapes (square, round, framed) for color-blind clarity.",
    ),
    usage_code: r#"WaffleChart::new("nps", "Customer sentiment", vec![
    WaffleCategory::new("promoters", "Promoters", 64.0).emphasis(true),
    WaffleCategory::new("passive", "Passive", 24.0),
    WaffleCategory::new("detractors", "Detractors", 12.0),
])"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "Vec<WaffleCategory>",
            default: "required",
            description: Bilingual::new(
                "类别数组（含稳定 id、标签、数值、可选颜色与 `emphasis` 标记）。",
                "Categories with stable id, label, numeric value, optional color, and `emphasis` flag.",
            ),
        },
        ApiPropDoc {
            name: "columns / rows",
            ty: "usize / usize",
            default: "10 / 10",
            description: Bilingual::new(
                "网格列数与行数（总格数 = columns × rows，默认 100 格）。",
                "Grid columns and rows (total cells = columns × rows, default 100).",
            ),
        },
        ApiPropDoc {
            name: "unit",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "图例与浮窗数值单位后缀。",
                "Unit suffix shown in legend and hover tooltip.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight / ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在单位网格中逐格移动焦点。",
                "Move cell focus across the unit grid.",
            ),
        },
        KeyBindingDoc {
            key: "PageUp / PageDown",
            action: Bilingual::new("按类别快速跳转高亮。", "Jump focus category by category."),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "解除图例锁定并清除焦点。",
                "Unpin locked legend category and clear focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "采用颜色 + 形状双通道编码，悬停预览与点击锁定状态分离，方便键盘与屏幕阅读器核对比例。",
        "Dual color + shape channels distinguish categories without color alone; hover preview and click pinning work independently.",
    )],
    motion: &[Bilingual::new(
        "切换数据集时仅重新分配发生变化的单元格并按波浪错峰过渡，稳定格块保持原地不动。",
        "On dataset updates only changed cells reassign in a gentle wave while unchanged cells stay anchored.",
    )],
    responsive: &[Bilingual::new(
        "网格与右侧图例采用自适应换行排版，窄视口下自动上下排列。",
        "Grid and legend wrap seamlessly from side-by-side to stacked layout on narrow containers.",
    )],
    performance: &[Bilingual::new(
        "Hamilton 最大余数算法 O(N log N) 保证总格数严格恒等于 `columns * rows`，单画布绘制 100 格开销极低。",
        "Hamilton largest-remainder allocation guarantees exact cell totals in O(N log N) with single-canvas rendering.",
    )],
    ai_notes: &[Bilingual::new(
        "推荐将最重要的 1 个类别设为 `.emphasis(true)` 以利用主题强调色聚焦视线，其余作为中性对比。",
        "Highlight 1 focal category with `.emphasis(true)` so accent color draws immediate attention against neutral peers.",
    )],
};

pub struct WaffleChartStory {
    quarter: usize,
}

impl WaffleChartStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { quarter: 0 }
    }
}

impl Render for WaffleChartStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_q = cx.entity().clone();

        let data = if self.quarter == 0 {
            vec![
                WaffleCategory::new("product", "Product Features", 46.0),
                WaffleCategory::new("infra", "Platform & Infra", 26.0),
                WaffleCategory::new("quality", "Quality & Perf", 17.0),
                WaffleCategory::new("support", "Customer Support", 11.0),
            ]
        } else {
            vec![
                WaffleCategory::new("product", "Product Features", 54.0),
                WaffleCategory::new("infra", "Platform & Infra", 21.0),
                WaffleCategory::new("quality", "Quality & Perf", 18.0),
                WaffleCategory::new("support", "Customer Support", 7.0),
            ]
        };

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().items_center().gap(Spacing::S2).child(
                    Button::new("story-waffle-quarter")
                        .label(if self.quarter == 0 {
                            if locale == Locale::ZhCn {
                                "切换到 Q4 分配（观察最小移动重排）"
                            } else {
                                "Switch to Q4 (watch minimal reassignment)"
                            }
                        } else if locale == Locale::ZhCn {
                            "切回 Q3 分配"
                        } else {
                            "Switch back to Q3"
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_q.update(cx, |this, cx| {
                                this.quarter = 1 - this.quarter;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                WaffleChart::new(
                    "story-waffle-demo",
                    data,
                    if locale == Locale::ZhCn {
                        "研发工时构成（每格 = 1%）"
                    } else {
                        "Engineering capacity mix (1 cell = 1%)"
                    },
                )
                .accent_key(Some("product"))
                .unit("%"),
            );

        ComponentDocPage::new(&WAFFLE_CHART_DOC, preview).into_any_element()
    }
}
