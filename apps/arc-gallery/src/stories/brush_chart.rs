//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `BrushChart`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    BrushChart, BrushChartAnnotation, BrushChartDatum, Button, ButtonSize, ButtonVariant,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static BRUSH_CHART_DOC: ComponentDoc = ComponentDoc {
    id: "brush-chart",
    stage: "P6",
    registry_id: "brush-chart",
    name: Bilingual::new("刷选时序图 Brush chart", "Brush chart"),
    description: Bilingual::new(
        "焦点+总览双联动时序图：缩小视角时展示 7 点平滑均值与包络带，放大视角时自动渐显原始精细折线；支持事件标注防碰撞排版与总览条拖拽/缩放/双击重置。",
        "Focus-and-overview time-series chart that displays a 7-point smoothed mean and envelope band when zoomed out, reveals raw detail when zoomed in, and supports event annotations plus interactive range brushing.",
    ),
    preview_code: r#"BrushChart::new("latency", "P95 API Latency", data)
    .unit("ms")
    .events(events)
    .height(250.0)"#,
    when_to_use: &[
        Bilingual::new(
            "需要在长周期（数月或数百点）时序数据中兼顾全局走势与局部毛刺细节时。",
            "Use when exploring long time-series spans where users need both macro trend overview and zoomed-in spike inspection.",
        ),
        Bilingual::new(
            "需要将发布版本、故障节点等离散事件叠加在指标曲线上进行归因排查时。",
            "Use when correlating discrete releases, incidents, or campaigns directly on top of a metric series.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "仅需展示十几个采样点的紧凑趋势时，请使用更轻量的 `LineChart` 或 `Sparkline`。",
        "Use `LineChart` or `Sparkline` for compact series that do not require interactive range zooming.",
    )],
    usage_intro: Bilingual::new(
        "在下方总览条中可拖动左右手柄缩放窗口、拖动选区内部平移、在空白处重绘选区，或双击总览条一键还原全时段；同时支持键盘缩放与窗口平移。",
        "Drag handles in the overview strip to resize, drag inside to pan, brush outside to draw a fresh window, or double-click to reset; keyboard shortcuts also zoom and pan.",
    ),
    usage_code: r#"BrushChart::new("requests", "Daily requests", points)
    .initial_window(start_ms, end_ms)
    .min_span_days(7.0)
    .unit("req/s")"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "Vec<BrushChartDatum>",
            default: "required",
            description: Bilingual::new(
                "毫秒级 UTC 时间戳与数值对列表。",
                "Timestamped (UTC milliseconds) numeric values.",
            ),
        },
        ApiPropDoc {
            name: "events",
            ty: "Vec<BrushChartEvent>",
            default: "[]",
            description: Bilingual::new(
                "可选垂直事件标注（含时间戳与简短标签，自动错开防碰撞）。",
                "Optional vertical event markers with collision-avoiding labels.",
            ),
        },
        ApiPropDoc {
            name: "initial_window / min_span_days",
            ty: "Option<(f64, f64)> / f64",
            default: "None / 7.0",
            description: Bilingual::new(
                "初始聚焦区间与允许缩小的最小时间跨度（天）。",
                "Optional initial focus window and minimum zoom span in days.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在当前聚焦窗口内平移或移动数据游标。",
                "Pan the window or scrub the active datum.",
            ),
        },
        KeyBindingDoc {
            key: "+ / -",
            action: Bilingual::new(
                "以窗口中心为基准放大或缩小时间跨度。",
                "Zoom the focus window in or out around its center.",
            ),
        },
        KeyBindingDoc {
            key: "0 / Escape",
            action: Bilingual::new(
                "重置至完整时间范围并清除焦点。",
                "Reset to the full span and clear focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "顶部实时显示当前聚焦日期区间，悬停浮窗同时给出精确日期、原始值与关联事件说明。",
        "Header continuously displays the active date window while tooltips report exact UTC dates, raw values, and matching events.",
    )],
    motion: &[Bilingual::new(
        "聚焦窗口缩放与 Y 轴量程重标定由阻尼弹簧驱动，确保视图切换流畅无跳变。",
        "Focus window transitions and Y-axis domain rescaling are spring-animated for seamless context shifts.",
    )],
    responsive: &[Bilingual::new(
        "横轴时间刻度与事件标注随容器宽度自适应抽稀与防重叠排版。",
        "UTC time ticks and event callouts automatically thin and stagger according to available width.",
    )],
    performance: &[Bilingual::new(
        "7 点平滑包络与均值预计算一次复用，拖拽总览条时仅重绘裁剪窗口内路径。",
        "7-point smoothed bands are computed cleanly and only the active focus window is projected per frame.",
    )],
    ai_notes: &[Bilingual::new(
        "时间戳使用 UTC 毫秒（每天 `86_400_000.0` ms），建议传入至少 30 天以上数据以发挥刷选缩放价值。",
        "Pass UTC epoch milliseconds (`86_400_000.0` ms/day) with 30+ days of data to get the full benefit of focus-overview brushing.",
    )],
};

pub struct BrushChartStory {
    show_events: bool,
}

impl BrushChartStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { show_events: true }
    }
}

fn sample_brush_series() -> (Vec<BrushChartDatum>, Vec<BrushChartAnnotation>) {
    // 2025-10-01 UTC in ms (20362 days since 1970-01-01)
    let day_ms = 86_400_000.0;
    let start_ms = 20_362.0 * day_ms;
    let mut data = Vec::with_capacity(140);
    for i in 0..140usize {
        let t = start_ms + i as f64 * day_ms;
        let seasonal = ((i as f64) * 0.14).sin() * 24.0 + ((i as f64) * 0.045).cos() * 16.0;
        let weekly = if i % 7 >= 5 { -14.0 } else { 8.0 };
        let spike = if i == 42 {
            58.0
        } else if i == 96 {
            -28.0
        } else if i == 118 {
            42.0
        } else {
            0.0
        };
        let trend = (i as f64) * 0.18;
        let val = (118.0 + seasonal + weekly + spike + trend).max(24.0);
        data.push(BrushChartDatum::new(t, (val * 10.0).round() / 10.0));
    }
    let events = vec![
        BrushChartAnnotation::new(start_ms + 42.0 * day_ms, "v2.4 Rollout"),
        BrushChartAnnotation::new(start_ms + 96.0 * day_ms, "Cache Warmup"),
        BrushChartAnnotation::new(start_ms + 118.0 * day_ms, "Peak Campaign"),
    ];
    (data, events)
}

impl Render for BrushChartStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_ev = cx.entity().clone();
        let (data, events) = sample_brush_series();

        let mut chart = BrushChart::new(
            "story-brush-chart-demo",
            if locale == Locale::ZhCn {
                "网关 P95 响应延迟（140 天）"
            } else {
                "Gateway P95 latency (140 days)"
            },
            data,
        )
        .unit("ms")
        .height(248.0);

        if self.show_events {
            chart = chart.annotations(events);
        }

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().items_center().gap(Spacing::S2).child(
                    Button::new("story-brush-events")
                        .label(if self.show_events {
                            if locale == Locale::ZhCn {
                                "隐藏事件标注"
                            } else {
                                "Hide event markers"
                            }
                        } else if locale == Locale::ZhCn {
                            "显示事件标注"
                        } else {
                            "Show event markers"
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_ev.update(cx, |this, cx| {
                                this.show_events = !this.show_events;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(chart);

        ComponentDocPage::new(&BRUSH_CHART_DOC, preview).into_any_element()
    }
}
