//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `Sparkline`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, ChartTone, Sparkline};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static SPARKLINE_DOC: ComponentDoc = ComponentDoc {
    id: "sparkline",
    stage: "P6",
    registry_id: "sparkline",
    name: Bilingual::new("迷你趋势图 Sparkline", "Sparkline"),
    description: Bilingual::new(
        "紧凑型单调三次趋势线：左至右笔触绘制、静默面积铺底、指针与键盘搓动游标以及暗淡尾迹。",
        "Compact monotone cubic trend line with pen-draw entrance, soft area wash, pointer/keyboard scrubbing, and dimmed trailing curve.",
    ),
    preview_code: r#"Sparkline::new("latency", "P95 Latency", vec![42.0, 38.0, 46.0, 31.0, 29.0, 24.0])
    .value("24 ms")
    .change("-18%")
    .tone(ChartTone::Success)
    .area(true)"#,
    when_to_use: &[
        Bilingual::new(
            "在指标卡、表格行或摘要头部展示单序列趋势走向，无需完整坐标轴与网格线。",
            "Use inside metric cards, table rows, or headers when trend direction matters more than reading exact gridlines.",
        ),
        Bilingual::new(
            "需要鼠标或方向键快速浏览单个历史采样点，并在离开后自动回到最新读数。",
            "Use when users benefit from quick pointer or keyboard scrubbing that settles back to the latest value on leave.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要对比多条时间序列、坐标刻度或图例开关时，请改用 `LineChart`。",
        "Use `LineChart` instead when comparing multiple series or when explicit Y-axis ticks and tooltips are required.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Sparkline::new(id, label, data)` 传入数值序列，搭配 `.labels(...)` 与 `.format_value(...)` 在搓动时实时替换右上角日期与标题读数。",
        "Construct with `Sparkline::new(id, label, data)` and supply `.labels(...)` plus `.format_value(...)` for scrubbed readouts.",
    ),
    usage_code: r#"Sparkline::new("mrr", "Daily signups", points)
    .value("1,420")
    .change("+14.2%")
    .labels(dates)
    .tone(ChartTone::Accent)
    .interactive(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "Vec<f64>",
            default: "required",
            description: Bilingual::new(
                "按时间顺序排列的数据点集合。",
                "Ordered numeric series samples.",
            ),
        },
        ApiPropDoc {
            name: "value / change",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "静止状态显示的主读数与涨跌幅文本。",
                "Headline value and delta shown at rest.",
            ),
        },
        ApiPropDoc {
            name: "tone",
            ty: "ChartTone",
            default: "Accent",
            description: Bilingual::new(
                "折线、面积铺底与涨跌幅语义色调。",
                "Semantic color tone for line, area, and delta.",
            ),
        },
        ApiPropDoc {
            name: "area / interactive",
            ty: "bool",
            default: "true / true",
            description: Bilingual::new(
                "是否绘制底部淡面积以及是否启用指针与键盘搓动。",
                "Toggle soft area wash and interactive scrubbing.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "逐点前后移动搓动游标。",
                "Step active scrub point backward or forward.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End / PageUp / PageDown",
            action: Bilingual::new(
                "跳转首尾或按步长快速翻页。",
                "Jump to first/last point or step by page.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "退出搓动，恢复最新值读数。",
                "Clear scrub cursor and return to latest readout.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "交互区绑定 `Role::Slider` 与焦点句柄，键盘可完整遍历全部采样点。",
        "Interactive plot exposes `Role::Slider` and keyboard focus for full sample traversal.",
    )],
    motion: &[Bilingual::new(
        "首次出现按 `650ms` 三次缓入缓出左至右绘线；搓动游标通过 `0.24s` 临界阻尼弹簧平滑跟踪，并在减弱动画模式下立即就位。",
        "Initial pen draw eases left-to-right over `650ms`; scrub cursor tracks with a `0.24s` critically damped spring and honors reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "画布按容器宽度实时测量坐标，保证圆点与折线在任意宽度下不发生非等比拉伸。",
        "Canvas measures live container bounds so strokes and dots stay crisp and circular at any width.",
    )],
    performance: &[Bilingual::new(
        "单调三次样条在数据变更时计算，绘制路径直接复用 GPUI 矢量通道零额外布局重排。",
        "Monotone cubic curve sampling runs cleanly per frame and paints directly on GPUI vector paths.",
    )],
    ai_notes: &[Bilingual::new(
        "不要为 `Sparkline` 添加纵轴数字标签——它的优势在于高密度信息流中一眼传达趋势形状。",
        "Keep `Sparkline` free of Y-axis tick clutter; it excels at communicating shape inside dense summaries.",
    )],
};

pub struct SparklineStory {
    dataset: usize,
    show_area: bool,
}

impl SparklineStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            dataset: 0,
            show_area: true,
        }
    }
}

impl Render for SparklineStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_ds = cx.entity().clone();
        let e_area = cx.entity().clone();

        let (series_a, series_b, labels) = if self.dataset == 0 {
            (
                vec![
                    420.0, 465.0, 448.0, 512.0, 590.0, 560.0, 645.0, 710.0, 690.0, 785.0, 840.0,
                    920.0,
                ],
                vec![
                    68.0, 64.0, 72.0, 58.0, 54.0, 49.0, 45.0, 42.0, 44.0, 38.0, 35.0, 31.0,
                ],
                vec![
                    "Sep 1", "Sep 2", "Sep 3", "Sep 4", "Sep 5", "Sep 6", "Sep 7", "Sep 8",
                    "Sep 9", "Sep 10", "Sep 11", "Sep 12",
                ],
            )
        } else {
            (
                vec![
                    890.0, 840.0, 760.0, 795.0, 710.0, 680.0, 730.0, 650.0, 695.0, 740.0, 715.0,
                    760.0,
                ],
                vec![
                    28.0, 31.0, 35.0, 39.0, 44.0, 51.0, 48.0, 56.0, 62.0, 59.0, 67.0, 71.0,
                ],
                vec![
                    "Oct 1", "Oct 2", "Oct 3", "Oct 4", "Oct 5", "Oct 6", "Oct 7", "Oct 8",
                    "Oct 9", "Oct 10", "Oct 11", "Oct 12",
                ],
            )
        };
        let label_vec: Vec<SharedString> = labels.into_iter().map(SharedString::from).collect();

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
                        Button::new("story-sparkline-swap")
                            .label(if locale == Locale::ZhCn {
                                "切换数据集"
                            } else {
                                "Switch dataset"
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
                        Button::new("story-sparkline-area")
                            .label(if self.show_area {
                                if locale == Locale::ZhCn {
                                    "隐藏面积填充"
                                } else {
                                    "Hide area"
                                }
                            } else if locale == Locale::ZhCn {
                                "显示面积填充"
                            } else {
                                "Show area"
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_area.update(cx, |this, cx| {
                                    this.show_area = !this.show_area;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap(Spacing::S4)
                    .child(
                        div().flex_1().min_w(px(260.0)).child(
                            Sparkline::new("story-sparkline-signups", "Daily signups", series_a)
                                .value(if self.dataset == 0 { "920" } else { "760" })
                                .change(if self.dataset == 0 {
                                    "+18.4%"
                                } else {
                                    "-14.6%"
                                })
                                .tone(if self.dataset == 0 {
                                    ChartTone::Accent
                                } else {
                                    ChartTone::Warning
                                })
                                .labels(label_vec.clone())
                                .area(self.show_area)
                                .format_value(|v, _| SharedString::from(format!("{:.0} users", v))),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(260.0)).child(
                            Sparkline::new("story-sparkline-latency", "P95 latency", series_b)
                                .value(if self.dataset == 0 { "31 ms" } else { "71 ms" })
                                .change(if self.dataset == 0 { "-54%" } else { "+153%" })
                                .tone(if self.dataset == 0 {
                                    ChartTone::Success
                                } else {
                                    ChartTone::Danger
                                })
                                .labels(label_vec)
                                .area(self.show_area)
                                .format_value(|v, _| SharedString::from(format!("{:.0} ms", v))),
                        ),
                    ),
            );

        ComponentDocPage::new(&SPARKLINE_DOC, preview).into_any_element()
    }
}
