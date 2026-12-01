//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `Streamgraph`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, Streamgraph, StreamgraphDatum, StreamgraphOffset,
    StreamgraphSeries,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static STREAMGRAPH_DOC: ComponentDoc = ComponentDoc {
    id: "streamgraph",
    stage: "P6",
    registry_id: "streamgraph",
    name: Bilingual::new("河流图 Streamgraph", "Streamgraph"),
    description: Bilingual::new(
        "堆叠流动面积图：支持 Wiggle（Byron & Wattenberg 漂移校正）、Silhouette 与 Zero 三种基线、97 点单调三次重采样、中心膨出动画、交互式图例平滑显隐与内部直接标签。",
        "Stacked flowing ribbon chart with Wiggle (drift-corrected), Silhouette, and Zero baselines, monotone cubic resampling, swell-in reveal, interactive legend hiding, and direct interior labels.",
    ),
    preview_code: r#"Streamgraph::new("listening", "Listening hours by genre", data, series)
    .offset(StreamgraphOffset::Wiggle)
    .unit("hrs")
    .height(320.0)"#,
    when_to_use: &[
        Bilingual::new(
            "表现多类别构成随时间的宏观兴衰与流动趋势（如音频流派、流量来源、资源占比演变）。",
            "Use to show macro composition ebb and flow across multiple categories over time.",
        ),
        Bilingual::new(
            "希望用户通过点击图例隐藏部分系列后，实时观察剩余河流的重新排布与占比变化。",
            "Use when users should hide series via the legend and watch the remaining ribbons smoothly reflow.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要精确读出每个时刻每条曲线的绝对数值时，请改用 `LineChart` 或 `BarChart`。",
        "Use `LineChart` or `BarChart` when exact value reading at every timestamp is primary.",
    )],
    usage_intro: Bilingual::new(
        "默认按中心向外交替堆叠序排列并将高波动系列放在边缘以减少扭曲；可通过 `.offset(...)` 在 `Wiggle`、`Silhouette`、`Zero` 三种基线间切换。",
        "Series automatically interleave inside-out to minimize distortion; switch baselines freely between `Wiggle`, `Silhouette`, and `Zero` via `.offset(...)`.",
    ),
    usage_code: r#"Streamgraph::new("traffic", "Requests by channel", points, series)
    .offset(StreamgraphOffset::Silhouette)
    .unit("k")
    .height(300.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "data / series",
            ty: "Vec<StreamgraphPoint> / Vec<StreamgraphSeries>",
            default: "required",
            description: Bilingual::new(
                "时间点键值映射数组与系列定义列表（含 key、label、可选颜色）。",
                "Timestamped key-value points and series descriptors with key, label, and optional color.",
            ),
        },
        ApiPropDoc {
            name: "offset",
            ty: "StreamgraphOffset",
            default: "Wiggle",
            description: Bilingual::new(
                "堆叠基线模式：`Wiggle`（漂移最小化）、`Silhouette`（居中对称）或 `Zero`（底边对齐）。",
                "Stack baseline mode: `Wiggle` (drift-minimized), `Silhouette` (centered), or `Zero` (baseline-aligned).",
            ),
        },
        ApiPropDoc {
            name: "unit / height",
            ty: "Option<SharedString> / f32",
            default: "None / 320.0",
            description: Bilingual::new(
                "浮窗读数单位后缀与画布高度（像素）。",
                "Tooltip unit suffix and plot height in pixels.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "沿时间轴逐点移动准星。",
                "Step crosshair backward or forward in time.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在不同可见河流系列之间切换高亮。",
                "Cycle highlighted visible stream series.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "清除当前准星与系列焦点。",
                "Clear active crosshair and series focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "点击图例可平滑隐藏/恢复系列（至少保留 1 项可见），且十字准星浮窗完整列出当前时刻总计与各系列数值。",
        "Legend items toggle series visibility (keeping at least one visible) while the crosshair tooltip lists total and per-series figures.",
    )],
    motion: &[Bilingual::new(
        "入场从中心线向两侧平滑膨出；隐藏或切换基线时由阻尼弹簧插值过渡，减少视觉跳变。",
        "Entrance swells outward from the centerline; toggling series or baselines interpolates smoothly via damped springs.",
    )],
    responsive: &[Bilingual::new(
        "内部直接标签基于带宽与 80% 滞后阈值自动显隐，窄视口下不会挤出或相互重叠。",
        "Direct interior labels appear only where ribbon thickness clears an 80% hysteresis threshold, avoiding overlap on narrow screens.",
    )],
    performance: &[Bilingual::new(
        "97 点共享重采样网格与单画布带状路径批量绘制，指针拖拽与图例切换保持高帧率。",
        "Shared 97-point resampled grid and single-canvas band rendering keep scrubbing and legend toggling fluid.",
    )],
    ai_notes: &[Bilingual::new(
        "建议系列数量控制在 4–7 条，并为每个系列提供清晰简短的英文或中文名称以便直接标签展示。",
        "Keep series counts between 4 and 7 with concise labels so interior direct labeling stays legible.",
    )],
};

pub struct StreamgraphStory {
    offset: StreamgraphOffset,
}

impl StreamgraphStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            offset: StreamgraphOffset::Wiggle,
        }
    }
}

fn sample_stream_data() -> (Vec<StreamgraphDatum>, Vec<StreamgraphSeries>) {
    let series = vec![
        StreamgraphSeries::new("ambient", "Ambient"),
        StreamgraphSeries::new("electronic", "Electronic"),
        StreamgraphSeries::new("indie", "Indie"),
        StreamgraphSeries::new("jazz", "Jazz"),
        StreamgraphSeries::new("classical", "Classical"),
    ];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let rows: [[f64; 5]; 12] = [
        [24.0, 38.0, 32.0, 18.0, 14.0],
        [28.0, 44.0, 35.0, 19.0, 16.0],
        [30.0, 49.0, 42.0, 22.0, 15.0],
        [34.0, 46.0, 50.0, 26.0, 18.0],
        [39.0, 52.0, 54.0, 30.0, 20.0],
        [45.0, 61.0, 48.0, 28.0, 22.0],
        [52.0, 66.0, 44.0, 25.0, 19.0],
        [48.0, 62.0, 46.0, 27.0, 21.0],
        [42.0, 54.0, 53.0, 31.0, 24.0],
        [38.0, 48.0, 58.0, 34.0, 26.0],
        [35.0, 45.0, 52.0, 38.0, 30.0],
        [40.0, 50.0, 46.0, 36.0, 34.0],
    ];
    let keys = ["ambient", "electronic", "indie", "jazz", "classical"];
    let points = months
        .iter()
        .zip(rows.iter())
        .map(|(m, vals)| {
            let mut p = StreamgraphDatum::new(*m, *m);
            for (k, v) in keys.iter().zip(vals.iter()) {
                p = p.value(*k, *v);
            }
            p
        })
        .collect();
    (points, series)
}

impl Render for StreamgraphStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let (data, series) = sample_stream_data();

        let make_btn = |id: &'static str,
                        zh: &'static str,
                        en: &'static str,
                        target: StreamgraphOffset,
                        current: StreamgraphOffset,
                        cx: &Context<Self>| {
            let e = cx.entity().clone();
            Button::new(id)
                .label(if locale == Locale::ZhCn { zh } else { en })
                .variant(if current == target {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .size(ButtonSize::Sm)
                .on_click(move |_, _, cx| {
                    e.update(cx, |this, cx| {
                        this.offset = target;
                        cx.notify();
                    });
                })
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
                    .child(make_btn(
                        "story-stream-wiggle",
                        "Wiggle 基线",
                        "Wiggle",
                        StreamgraphOffset::Wiggle,
                        self.offset,
                        cx,
                    ))
                    .child(make_btn(
                        "story-stream-silhouette",
                        "Silhouette 居中",
                        "Silhouette",
                        StreamgraphOffset::Silhouette,
                        self.offset,
                        cx,
                    ))
                    .child(make_btn(
                        "story-stream-zero",
                        "Zero 堆叠",
                        "Zero",
                        StreamgraphOffset::Zero,
                        self.offset,
                        cx,
                    )),
            )
            .child(
                Streamgraph::new(
                    "story-streamgraph-demo",
                    if locale == Locale::ZhCn {
                        "月度流派收听时长分布"
                    } else {
                        "Monthly listening hours by genre"
                    },
                    series,
                    data,
                )
                .offset(self.offset)
                .unit("hrs")
                .height(310.0),
            );

        ComponentDocPage::new(&STREAMGRAPH_DOC, preview).into_any_element()
    }
}
