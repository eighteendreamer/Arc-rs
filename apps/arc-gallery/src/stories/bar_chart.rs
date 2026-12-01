//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `BarChart`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{BarChart, BarChartDatum, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static BAR_CHART_DOC: ComponentDoc = ComponentDoc {
    id: "bar-chart",
    stage: "P6",
    registry_id: "bar-chart",
    name: Bilingual::new("柱状图 Bar chart", "Bar chart"),
    description: Bilingual::new(
        "周期单指标柱状图：整洁网格刻度、顶部圆角柱体、虚线均值参考线、区间切换弹簧变形与指针/键盘搓动读数。",
        "Single-measure bar chart with clean gridlines, rounded-top bars, dashed average reference line, animated range transitions, and scrubbing.",
    ),
    preview_code: r#"BarChart::new("active-min", "Active minutes", "Sep 15–21, 2026", data)
    .unit("min")
    .show_average(true)"#,
    when_to_use: &[
        Bilingual::new(
            "按天、周、月比较同一离散指标的高低，并需要直观对照区间平均值。",
            "Use to compare one discrete measure across days, weeks, or months against its period average.",
        ),
        Bilingual::new(
            "支持用户在不同时间跨度（如 7 天 / 14 天）之间切换并平滑观察尺度与柱高变化。",
            "Use when switching time ranges should smoothly rescale gridlines, bar heights, and the average line.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要同时叠加多条连续趋势线时，请改用 `LineChart`；仅展示部分占整体比例时改用 `DonutChart`。",
        "Use `LineChart` for multi-series continuous trends or `DonutChart` for part-of-a-whole shares.",
    )],
    usage_intro: Bilingual::new(
        "每个柱体通过稳定的 `key` 标识；切换数据集时，仍存在的柱体将直接按弹簧从旧值平滑过渡到新值。",
        "Each bar carries a stable `key` so bars surviving a dataset update spring smoothly from their previous height.",
    ),
    usage_code: r#"let data = vec![
    BarChartDatum::new("2026-09-15", "Mon, Sep 15", 48.0).axis_label("M"),
    BarChartDatum::new("2026-09-16", "Tue, Sep 16", 62.0).axis_label("T"),
];
BarChart::new("activity", "Active minutes", "Sep 15–21", data).unit("min")"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "Vec<BarChartDatum>",
            default: "required",
            description: Bilingual::new(
                "柱体数组（含稳定 key、完整标签、短轴标签与数值）。",
                "Bar items with stable key, label, optional axis label, and value.",
            ),
        },
        ApiPropDoc {
            name: "period / unit",
            ty: "SharedString",
            default: "required / \"\"",
            description: Bilingual::new(
                "区间副标题与数值单位后缀。",
                "Period subtitle and value unit suffix.",
            ),
        },
        ApiPropDoc {
            name: "show_average",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "是否绘制虚线均值参考线。",
                "Draw the dashed average reference line.",
            ),
        },
        ApiPropDoc {
            name: "height",
            ty: "f32",
            default: "176.0",
            description: Bilingual::new("绘图区像素高度。", "Plot area height in pixels."),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在各柱体间逐项移动搓动焦点。",
                "Step active bar backward or forward.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new("跳至第一根或最后一根柱体。", "Jump to first or last bar."),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "退出搓动并恢复区间均值读数。",
                "Exit scrubbing and restore the average readout.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "绘图区支持焦点捕获与 `Role::Slider` 键盘遍历，顶栏同步播报当前柱体日期与数值。",
        "Plot exposes `Role::Slider` with keyboard navigation and synced header readout.",
    )],
    motion: &[Bilingual::new(
        "柱高、Y 轴顶值与均值虚线均由临界阻尼弹簧驱动；搓动时非活动柱自动降对比度突出当前柱体。",
        "Bar heights, scale max, and average reference line spring smoothly; inactive bars dim while scrubbing.",
    )],
    responsive: &[Bilingual::new(
        "X 轴标签从最新日期向左按步长自动稀疏排布，避免窄屏下文字重叠。",
        "X-axis labels automatically thin from right to left on narrow widths so the latest date stays visible without collisions.",
    )],
    performance: &[Bilingual::new(
        "柱体通过原生圆角 quad 绘制，网格与虚线均值线在单次画布遍历内完成。",
        "Bars paint via native rounded quads alongside gridlines and dashed mean line in one canvas pass.",
    )],
    ai_notes: &[Bilingual::new(
        "始终保持基线从 `0` 开始，避免截断纵轴夸大柱体之间的视觉差异。",
        "Bar charts always anchor at `0` so bar lengths remain strictly proportional to values.",
    )],
};

pub struct BarChartStory {
    range_days: usize,
    show_average: bool,
}

impl BarChartStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            range_days: 7,
            show_average: true,
        }
    }
}

impl Render for BarChartStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_7 = cx.entity().clone();
        let e_14 = cx.entity().clone();
        let e_avg = cx.entity().clone();

        let all_14 = vec![
            BarChartDatum::new("d01", "Tue, Sep 8", 41.0).axis_label("Sep 8"),
            BarChartDatum::new("d02", "Wed, Sep 9", 55.0).axis_label("9"),
            BarChartDatum::new("d03", "Thu, Sep 10", 36.0).axis_label("10"),
            BarChartDatum::new("d04", "Fri, Sep 11", 72.0).axis_label("11"),
            BarChartDatum::new("d05", "Sat, Sep 12", 84.0).axis_label("12"),
            BarChartDatum::new("d06", "Sun, Sep 13", 61.0).axis_label("13"),
            BarChartDatum::new("d07", "Mon, Sep 14", 49.0).axis_label("14"),
            BarChartDatum::new("d08", "Tue, Sep 15", 58.0).axis_label("Sep 15"),
            BarChartDatum::new("d09", "Wed, Sep 16", 74.0).axis_label("16"),
            BarChartDatum::new("d10", "Thu, Sep 17", 45.0).axis_label("17"),
            BarChartDatum::new("d11", "Fri, Sep 18", 92.0).axis_label("18"),
            BarChartDatum::new("d12", "Sat, Sep 19", 68.0).axis_label("19"),
            BarChartDatum::new("d13", "Sun, Sep 20", 52.0).axis_label("20"),
            BarChartDatum::new("d14", "Mon, Sep 21", 81.0).axis_label("Sep 21"),
        ];
        let (data, period) = if self.range_days == 7 {
            (all_14[7..].to_vec(), "Sep 15–21, 2026")
        } else {
            (all_14, "Sep 8–21, 2026")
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
                        Button::new("story-bar-7d")
                            .label(if locale == Locale::ZhCn {
                                "近 7 天"
                            } else {
                                "7 days"
                            })
                            .variant(if self.range_days == 7 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_7.update(cx, |this, cx| {
                                    this.range_days = 7;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("story-bar-14d")
                            .label(if locale == Locale::ZhCn {
                                "近 14 天"
                            } else {
                                "14 days"
                            })
                            .variant(if self.range_days == 14 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_14.update(cx, |this, cx| {
                                    this.range_days = 14;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("story-bar-avg")
                            .label(if self.show_average {
                                if locale == Locale::ZhCn {
                                    "隐藏均值线"
                                } else {
                                    "Hide average"
                                }
                            } else if locale == Locale::ZhCn {
                                "显示均值线"
                            } else {
                                "Show average"
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_avg.update(cx, |this, cx| {
                                    this.show_average = !this.show_average;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                BarChart::new("story-bar-chart-demo", "Active minutes", period, data)
                    .unit("min")
                    .show_average(self.show_average)
                    .height(188.0),
            );

        ComponentDocPage::new(&BAR_CHART_DOC, preview).into_any_element()
    }
}
