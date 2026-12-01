//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `Gauge`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, ChartTone, Gauge, GaugeThreshold};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static GAUGE_DOC: ComponentDoc = ComponentDoc {
    id: "gauge",
    stage: "P6",
    registry_id: "gauge",
    name: Bilingual::new("仪表盘 Gauge", "Gauge"),
    description: Bilingual::new(
        "270° 底部开口圆弧仪表盘：无过冲弹簧扫弧、实时同步百分比读数与阈值色带状态标签。",
        "270° open-bottom radial meter with smooth spring sweep, synced numeric readout, and threshold-driven tone/label shifts.",
    ),
    preview_code: r#"Gauge::new("cpu", "Cluster CPU", 74.0)
    .detail("118 / 160 cores")
    .thresholds(vec![
        GaugeThreshold::new(0.0, ChartTone::Success, "Healthy"),
        GaugeThreshold::new(70.0, ChartTone::Warning, "Elevated"),
        GaugeThreshold::new(90.0, ChartTone::Danger, "Critical"),
    ])"#,
    when_to_use: &[
        Bilingual::new(
            "展示单一有界比率或健康度（如 CPU、内存、配额、SLA 达标率），需要立即识别安全/告警/危急区间。",
            "Use for a single bounded ratio or health score where threshold bands communicate status at a glance.",
        ),
        Bilingual::new(
            "数值会在阈值之间动态变化，需要颜色与文字标签在跨越临界点瞬间同步切换。",
            "Use when values move across thresholds and both arc tone and status copy should shift on crossing.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要对比多个分段配额占比或无明确上限的指标时，请改用 `UsageMeter` 或 `MetricCard`。",
        "Use `UsageMeter` for multi-category breakdowns or `MetricCard` for unbounded totals.",
    )],
    usage_intro: Bilingual::new(
        "传入 `.thresholds(...)` 时，组件会随当前动画扫过的数值实时判定所在区段，避免仅靠颜色传达状态。",
        "When `.thresholds(...)` are provided, both tone and status label track the live animated sweep value so status never relies on color alone.",
    ),
    usage_code: r#"Gauge::new("mem", "Memory", 86.0)
    .range(0.0, 100.0)
    .diameter(156.0)
    .thresholds(bands)"#,
    api_props: &[
        ApiPropDoc {
            name: "value",
            ty: "f64",
            default: "required",
            description: Bilingual::new("当前测量值。", "Current measured value."),
        },
        ApiPropDoc {
            name: "range(min, max)",
            ty: "(f64, f64)",
            default: "(0.0, 100.0)",
            description: Bilingual::new(
                "仪表盘的最小与最大刻度边界。",
                "Minimum and maximum bounds for percentage mapping.",
            ),
        },
        ApiPropDoc {
            name: "thresholds",
            ty: "Vec<GaugeThreshold>",
            default: "empty",
            description: Bilingual::new(
                "按起始值分段的语义色带与状态文案。",
                "Ordered threshold bands defining tone and status text.",
            ),
        },
        ApiPropDoc {
            name: "diameter",
            ty: "f32",
            default: "148.0",
            description: Bilingual::new("圆弧外径像素尺寸。", "Outer gauge diameter in pixels."),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Read-only meter",
        action: Bilingual::new(
            "展示型仪表盘，无键盘编辑焦点。",
            "Display-only meter with no keyboard edit interaction.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "暴露 `Role::ProgressIndicator`，并通过阈值状态文字配合颜色表达健康等级。",
        "Exposes `Role::ProgressIndicator` and pairs semantic colors with explicit threshold status text.",
    )],
    motion: &[Bilingual::new(
        "圆弧扫角使用 `0.55s` 零过冲平滑弹簧，数字读数与阈值状态标签在跨越阈值瞬间同步切换。",
        "Sweep animates with a `0.55s` critically damped spring; numeric readout and threshold label flip at the exact threshold crossing.",
    )],
    responsive: &[Bilingual::new(
        "圆弧线宽按 `diameter * 0.075` 自适应缩放，支持在卡片网格中紧凑或大幅展示。",
        "Stroke thickness scales proportionally with `diameter` for compact or hero cards.",
    )],
    performance: &[Bilingual::new(
        "单画布直接绘制底轨与活动圆弧两条多段路径，每帧零 DOM 重排。",
        "Single canvas draws track and active arc paths directly without layout reflow.",
    )],
    ai_notes: &[Bilingual::new(
        "在存在告警语义时务必传入 `.thresholds(...)` 提供文字状态，不要仅依赖红黄绿区分。",
        "Always supply `.thresholds(...)` with concise labels when communicating health so meaning never relies on color alone.",
    )],
};

pub struct GaugeStory {
    cpu: f64,
    memory: f64,
    sla: f64,
}

impl GaugeStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            cpu: 42.0,
            memory: 78.0,
            sla: 96.0,
        }
    }
}

impl Render for GaugeStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_low = cx.entity().clone();
        let e_mid = cx.entity().clone();
        let e_high = cx.entity().clone();

        let bands = vec![
            GaugeThreshold::new(0.0, ChartTone::Success, "Healthy"),
            GaugeThreshold::new(70.0, ChartTone::Warning, "Elevated"),
            GaugeThreshold::new(90.0, ChartTone::Danger, "Critical"),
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
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("story-gauge-low")
                            .label(if locale == Locale::ZhCn {
                                "轻负载 (38%)"
                            } else {
                                "Low load (38%)"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_low.update(cx, |this, cx| {
                                    this.cpu = 38.0;
                                    this.memory = 52.0;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("story-gauge-mid")
                            .label(if locale == Locale::ZhCn {
                                "升高 (76%)"
                            } else {
                                "Elevated (76%)"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_mid.update(cx, |this, cx| {
                                    this.cpu = 76.0;
                                    this.memory = 82.0;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("story-gauge-high")
                            .label(if locale == Locale::ZhCn {
                                "危急峰值 (95%)"
                            } else {
                                "Critical spike (95%)"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_high.update(cx, |this, cx| {
                                    this.cpu = 95.0;
                                    this.memory = 94.0;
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
                        Gauge::new("story-gauge-cpu", "Cluster CPU", self.cpu)
                            .detail(format!("{:.0} / 160 cores", self.cpu * 1.6))
                            .thresholds(bands.clone()),
                    )
                    .child(
                        Gauge::new("story-gauge-mem", "Memory pressure", self.memory)
                            .detail(format!("{:.0} / 256 GB", self.memory * 2.56))
                            .thresholds(bands),
                    )
                    .child(
                        Gauge::new("story-gauge-sla", "API Availability", self.sla)
                            .detail("30-day rolling SLA")
                            .tone(ChartTone::Accent),
                    ),
            );

        ComponentDocPage::new(&GAUGE_DOC, preview).into_any_element()
    }
}
