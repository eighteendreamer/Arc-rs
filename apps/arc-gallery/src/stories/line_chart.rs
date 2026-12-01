//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `LineChart`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, LineChart, LineChartDatum, LineChartSeries, LineCurve,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static LINE_CHART_DOC: ComponentDoc = ComponentDoc {
    id: "line-chart",
    stage: "P6",
    registry_id: "line-chart",
    name: Bilingual::new("折线图 Line chart", "Line chart"),
    description: Bilingual::new(
        "多序列趋势折线图：单调平滑/折线模式、虚线对照序列、可开关图例与纵轴重算、弹簧十字准星与自动翻边浮窗。",
        "Multi-series trend chart with monotone smooth or linear curves, dashed reference series, interactive legend rescaling, spring crosshair, and auto-flipping tooltip.",
    ),
    preview_code: r#"LineChart::new("signups", "Weekly signups", series, data)
    .unit("users")
    .curve(LineCurve::Smooth)
    .height(220.0)"#,
    when_to_use: &[
        Bilingual::new(
            "需要在同一时间轴上比较 1–4 条连续趋势，或将本期走势与上期虚线基线叠加对比。",
            "Use when comparing 1–4 continuous trends over time or overlaying a dashed prior-period baseline.",
        ),
        Bilingual::new(
            "允许用户点击图例隐藏/恢复某条序列，并自动缩放纵轴查看剩余曲线细节。",
            "Use when users should toggle series in the legend and watch the Y-axis rescale around remaining curves.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "仅展示空间受限的单指标摘要趋势时改用 `Sparkline`；强调离散日/周柱体对比时改用 `BarChart`。",
        "Use `Sparkline` for compact inline summaries or `BarChart` for discrete interval comparisons.",
    )],
    usage_intro: Bilingual::new(
        "每条序列可配置 `.dashed(true)` 与 `.area(true/false)`，默认使用 Arc `--series-1..4` 语义色板；点击顶部图例即可平滑压平隐藏并重算刻度。",
        "Configure `.dashed(true)` and `.area(...)` per series; clicking legend chips smoothly flattens hidden series and rescales the axis.",
    ),
    usage_code: r#"let series = vec![
    LineChartSeries::new("cur", "This week").area(true),
    LineChartSeries::new("prev", "Last week").dashed(true).area(false),
];
LineChart::new("traffic", "Requests", series, data).unit("req/s")"#,
    api_props: &[
        ApiPropDoc {
            name: "series",
            ty: "Vec<LineChartSeries>",
            default: "required",
            description: Bilingual::new(
                "序列定义（key、标签、颜色、虚线与面积填充）。",
                "Series descriptors with key, label, color, dashed, and area flags.",
            ),
        },
        ApiPropDoc {
            name: "data",
            ty: "Vec<LineChartDatum>",
            default: "required",
            description: Bilingual::new(
                "时间点数组，每项包含各序列数值映射。",
                "Ordered data points mapping series keys to numeric values.",
            ),
        },
        ApiPropDoc {
            name: "curve",
            ty: "LineCurve",
            default: "Smooth",
            description: Bilingual::new(
                "单调三次平滑曲线 (`Smooth`) 或直线段 (`Linear`)。",
                "Monotone cubic smooth curve or straight segments.",
            ),
        },
        ApiPropDoc {
            name: "legend / loading",
            ty: "bool",
            default: "auto / false",
            description: Bilingual::new(
                "是否显示交互图例以及加载暗淡态。",
                "Show interactive legend chips and dimmed loading state.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "沿时间轴逐点移动十字准星与提示浮窗。",
                "Move crosshair and tooltip along points.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new("跳转首点或末点。", "Jump to first or last data point."),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "隐藏十字准星与浮窗。",
                "Dismiss crosshair and floating tooltip.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "图例胶囊与绘图区均可交互，颜色之外通过虚线样式与浮窗圆点标签双重区分序列。",
        "Legend chips and plot are interactive; dashed strokes and labeled tooltip dots reinforce series identity beyond color.",
    )],
    motion: &[Bilingual::new(
        "首次进入 `700ms` 左至右绘线；图例隐藏序列平滑压平至底线并由 `0.36s` 弹簧重算纵轴刻度；准星与多序列圆点随 `0.22s` 弹簧滑行。",
        "Initial `700ms` left-to-right draw; toggled series flatten smoothly while Y-axis rescales via `0.36s` spring; crosshair glides with `0.22s` spring.",
    )],
    responsive: &[Bilingual::new(
        "浮窗在接近右边界时自动翻边到准星左侧，X 轴刻度按每 `76px` 自动稀释避免拥挤。",
        "Tooltip automatically flips left of the crosshair near the right edge, and X ticks thin to at most one per `76px`.",
    )],
    performance: &[Bilingual::new(
        "所有曲线采样与矢量绘制在单画布内完成，序列切换零多余重排。",
        "Curve sampling and vector rendering execute in a single canvas pass with zero layout churn.",
    )],
    ai_notes: &[Bilingual::new(
        "仅对第一条主序列开启面积填充（默认行为），避免多片半透明色块叠加造成视觉浑浊。",
        "Keep area fills enabled only on the primary series (default) so overlapping translucent fills never muddy the plot.",
    )],
};

pub struct LineChartStory {
    curve: LineCurve,
    loading: bool,
}

impl LineChartStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            curve: LineCurve::Smooth,
            loading: false,
        }
    }
}

impl Render for LineChartStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_curve = cx.entity().clone();
        let e_load = cx.entity().clone();

        let series = vec![
            LineChartSeries::new("cur", "This cycle").area(true),
            LineChartSeries::new("prev", "Prior cycle")
                .dashed(true)
                .area(false),
            LineChartSeries::new("target", "Forecast").area(false),
        ];

        let data = vec![
            LineChartDatum::new("d1", "Sep 1")
                .axis_label("Sep 1")
                .value("cur", 1180.0)
                .value("prev", 960.0)
                .value("target", 1100.0),
            LineChartDatum::new("d2", "Sep 3")
                .axis_label("Sep 3")
                .value("cur", 1340.0)
                .value("prev", 1040.0)
                .value("target", 1220.0),
            LineChartDatum::new("d3", "Sep 5")
                .axis_label("Sep 5")
                .value("cur", 1290.0)
                .value("prev", 1110.0)
                .value("target", 1310.0),
            LineChartDatum::new("d4", "Sep 7")
                .axis_label("Sep 7")
                .value("cur", 1560.0)
                .value("prev", 1180.0)
                .value("target", 1420.0),
            LineChartDatum::new("d5", "Sep 9")
                .axis_label("Sep 9")
                .value("cur", 1710.0)
                .value("prev", 1290.0)
                .value("target", 1550.0),
            LineChartDatum::new("d6", "Sep 11")
                .axis_label("Sep 11")
                .value("cur", 1640.0)
                .value("prev", 1360.0)
                .value("target", 1660.0),
            LineChartDatum::new("d7", "Sep 13")
                .axis_label("Sep 13")
                .value("cur", 1920.0)
                .value("prev", 1410.0)
                .value("target", 1780.0),
            LineChartDatum::new("d8", "Sep 15")
                .axis_label("Sep 15")
                .value("cur", 2140.0)
                .value("prev", 1520.0)
                .value("target", 1900.0),
        ];

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("story-line-curve")
                            .label(if self.curve == LineCurve::Smooth {
                                if locale == Locale::ZhCn {
                                    "切换为折线 Linear"
                                } else {
                                    "Switch to Linear"
                                }
                            } else if locale == Locale::ZhCn {
                                "切换为平滑 Smooth"
                            } else {
                                "Switch to Smooth"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_curve.update(cx, |this, cx| {
                                    this.curve = if this.curve == LineCurve::Smooth {
                                        LineCurve::Linear
                                    } else {
                                        LineCurve::Smooth
                                    };
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("story-line-loading")
                            .label(if self.loading {
                                if locale == Locale::ZhCn {
                                    "结束加载态"
                                } else {
                                    "Clear loading"
                                }
                            } else if locale == Locale::ZhCn {
                                "模拟加载态"
                            } else {
                                "Simulate loading"
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_load.update(cx, |this, cx| {
                                    this.loading = !this.loading;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                LineChart::new("story-line-chart-demo", "Weekly signups", series, data)
                    .unit("users")
                    .curve(self.curve)
                    .loading(self.loading)
                    .height(228.0),
            );

        ComponentDocPage::new(&LINE_CHART_DOC, preview).into_any_element()
    }
}
