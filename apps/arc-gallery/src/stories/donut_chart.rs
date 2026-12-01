//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `DonutChart`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, DonutChart, DonutChartDatum, DonutLegendAction};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static DONUT_CHART_DOC: ComponentDoc = ComponentDoc {
    id: "donut-chart",
    stage: "P6",
    registry_id: "donut-chart",
    name: Bilingual::new("环形图 Donut chart", "Donut chart"),
    description: Bilingual::new(
        "占比环形图：自动归并细小分组为 Other、等宽像素扇区缝隙、悬停/选中径向抬升、中心实时读数与图例联动开关。",
        "Part-of-a-whole ring chart with automatic Other grouping, uniform sector gaps, radial lift on hover/select, synced center readout, and interactive legend.",
    ),
    preview_code: r#"DonutChart::new("sources", "Visits by source", data)
    .unit("visits")
    .total_label("Total")
    .legend_action(DonutLegendAction::Toggle)"#,
    when_to_use: &[
        Bilingual::new(
            "展示单一整体拆分为 2–6 个主要部分的占比关系，并配合图例逐项查看数值与百分比。",
            "Use to show how a single whole splits into 2–6 primary parts with interactive share inspection.",
        ),
        Bilingual::new(
            "需要用户临时隐藏某个大项后重新观察其余分组的相对比例。",
            "Use when users should toggle categories off in the legend and watch remaining slices smoothly redistribute.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要精确比较十余项细微数值差异或随时间变化趋势时，请改用 `BarChart` 或 `LineChart`。",
        "Use `BarChart` for precise comparison across many categories or `LineChart` for time trends.",
    )],
    usage_intro: Bilingual::new(
        "默认自动将占比低于 `4%` 且超过 1 个的零碎分片合并为 `Other`；点击图例默认切换显隐（至少保留 1 项），也可通过 `.legend_action(DonutLegendAction::Select)` 改为锁定选中。",
        "Slices below `4%` (when 2+ qualify) collapse into `Other`; clicking legend rows toggles visibility by default or pins selection with `DonutLegendAction::Select`.",
    ),
    usage_code: r#"DonutChart::new("mix", "Revenue mix", slices)
    .size(208.0)
    .thickness(24.0)
    .group_below(0.04)
    .max_segments(6)"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "Vec<DonutChartDatum>",
            default: "required",
            description: Bilingual::new(
                "分组数组（含稳定 key、标签、正数值与可选颜色）。",
                "Slice items with stable key, label, positive value, and optional color.",
            ),
        },
        ApiPropDoc {
            name: "size / thickness",
            ty: "f32 / f32",
            default: "208.0 / 24.0",
            description: Bilingual::new(
                "圆环外径与环带厚度（像素）。",
                "Ring outer diameter and thickness in pixels.",
            ),
        },
        ApiPropDoc {
            name: "group_below / max_segments",
            ty: "f64 / usize",
            default: "0.04 / 6",
            description: Bilingual::new(
                "自动合并进 Other 的最小占比阈值与最大扇区数。",
                "Small-slice share threshold and maximum drawn segment count.",
            ),
        },
        ApiPropDoc {
            name: "legend_action",
            ty: "DonutLegendAction",
            default: "Toggle",
            description: Bilingual::new(
                "点击图例行的行为：`Toggle`（隐藏/显示）或 `Select`（锁定选中）。",
                "Legend row click behavior: `Toggle` visibility or `Select` slice.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight / ArrowUp / ArrowDown",
            action: Bilingual::new(
                "顺时针或逆时针遍历各可见扇区。",
                "Cycle selected slice clockwise or counter-clockwise.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "取消扇区选中并恢复中心总计读数。",
                "Clear selected slice and restore center total.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "图例与环体双向高亮同步，文字数值与百分比读数始终伴随色点出现。",
        "Ring and legend stay bidirectionally synced with explicit numeric values and percentages beside swatches.",
    )],
    motion: &[Bilingual::new(
        "各扇区起止角度以 `0.48s` 临界阻尼弹簧平滑重排；激活扇区沿中轴向外抬升 `4.5px` 并加厚 `2px`。",
        "Sector arcs redistribute via a `0.48s` critically damped spring; active slices lift `4.5px` radially and thicken `2px`.",
    )],
    responsive: &[Bilingual::new(
        "圆环与图例采用自适应换行布局，宽屏并排展示，窄屏自动上下堆叠。",
        "Ring and legend sit side-by-side on wide viewports and wrap cleanly vertically on narrow containers.",
    )],
    performance: &[Bilingual::new(
        "单画布按圆心极角命中测试，指针滑过扇区缝隙不会抖动闪烁。",
        "Single-canvas polar-angle hit testing prevents hover flicker across inter-slice gaps.",
    )],
    ai_notes: &[Bilingual::new(
        "数据项超过 6 项时依赖内置 `group_below` 归并 `Other`，切勿强行塞入十几条细丝扇区。",
        "Rely on built-in `group_below` / `max_segments` grouping rather than rendering a dozen razor-thin slices.",
    )],
};

pub struct DonutChartStory {
    dataset: usize,
    legend_action: DonutLegendAction,
}

impl DonutChartStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            dataset: 0,
            legend_action: DonutLegendAction::Toggle,
        }
    }
}

impl Render for DonutChartStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_ds = cx.entity().clone();
        let e_act = cx.entity().clone();

        let data = if self.dataset == 0 {
            vec![
                DonutChartDatum::new("org", "Organic search", 4820.0),
                DonutChartDatum::new("dir", "Direct", 3140.0),
                DonutChartDatum::new("ref", "Referral", 1860.0),
                DonutChartDatum::new("paid", "Paid campaigns", 1120.0),
                DonutChartDatum::new("mail", "Email", 260.0),
                DonutChartDatum::new("soc", "Social", 190.0),
            ]
        } else {
            vec![
                DonutChartDatum::new("org", "Organic search", 3610.0),
                DonutChartDatum::new("dir", "Direct", 4280.0),
                DonutChartDatum::new("ref", "Referral", 2490.0),
                DonutChartDatum::new("paid", "Paid campaigns", 1950.0),
                DonutChartDatum::new("mail", "Email", 420.0),
                DonutChartDatum::new("soc", "Social", 180.0),
            ]
        };

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("story-donut-ds")
                            .label(if self.dataset == 0 {
                                if locale == Locale::ZhCn {
                                    "切换到 Q4 数据"
                                } else {
                                    "Switch to Q4 data"
                                }
                            } else if locale == Locale::ZhCn {
                                "切换到 Q3 数据"
                            } else {
                                "Switch to Q3 data"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_ds.update(cx, |this, cx| {
                                    this.dataset = 1 - this.dataset;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("story-donut-action")
                            .label(if self.legend_action == DonutLegendAction::Toggle {
                                if locale == Locale::ZhCn {
                                    "图例模式：切换显隐"
                                } else {
                                    "Legend: Toggle"
                                }
                            } else if locale == Locale::ZhCn {
                                "图例模式：锁定选中"
                            } else {
                                "Legend: Select"
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_act.update(cx, |this, cx| {
                                    this.legend_action =
                                        if this.legend_action == DonutLegendAction::Toggle {
                                            DonutLegendAction::Select
                                        } else {
                                            DonutLegendAction::Toggle
                                        };
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                DonutChart::new("story-donut-demo", "Visits by acquisition source", data)
                    .unit("visits")
                    .total_label("Total")
                    .legend_action(self.legend_action),
            );

        ComponentDocPage::new(&DONUT_CHART_DOC, preview).into_any_element()
    }
}
