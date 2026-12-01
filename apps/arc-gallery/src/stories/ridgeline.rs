//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `Ridgeline`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, Ridgeline, RidgelineSeries};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static RIDGELINE_DOC: ComponentDoc = ComponentDoc {
    id: "ridgeline",
    stage: "P6",
    registry_id: "ridgeline",
    name: Bilingual::new("山脊图 Ridgeline", "Ridgeline"),
    description: Bilingual::new(
        "纵向重叠高斯核密度分布图：内置 Silverman 自动带宽估计、中位数色阶映射、错峰波浪入场、激活山脊顶层抬升透镜与 Q1–Q3 四分位带高亮。",
        "Overlapping Gaussian KDE distribution rows with Silverman's bandwidth rule, median tint scale, staggered wave reveal, elevated active ridge lens, and Q1–Q3 interquartile band highlighting.",
    ),
    preview_code: r#"Ridgeline::new("latency-dist", "Latency distribution by region", series)
    .unit("ms")
    .overlap(1.85)
    .row_height(36.0)"#,
    when_to_use: &[
        Bilingual::new(
            "并排比较 4–12 个分组（如月份、机房、服务节点）的概率分布形状、偏态与双峰特征。",
            "Use to compare distribution shapes, skewness, and multimodality across 4–12 groups.",
        ),
        Bilingual::new(
            "只看均值会掩盖长尾或双峰现象，需要直观呈现整体密度与四分位区间时。",
            "Use when averages hide long tails or bimodal clusters and interquartile spread matters.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "仅需比较每组的单一汇总值时，使用 `BarChart` 或 `SlopeChart` 更清晰。",
        "Use `BarChart` or `SlopeChart` when each group only has a single scalar summary.",
    )],
    usage_intro: Bilingual::new(
        "直接传入原始观测样本数组，组件自动计算全局范围、Silverman 带宽与 80 点核密度曲线；悬停或键盘选中某一行时，该山脊会抬升至最前并高亮 Q1–Q3 四分位区间。",
        "Pass raw observation arrays; the component automatically computes global bounds, Silverman bandwidth, and 80-sample KDE curves while elevating the active ridge with a Q1–Q3 band.",
    ),
    usage_code: r#"Ridgeline::new("temps", "Daily temperature distribution", months)
    .unit("°C")
    .overlap(2.1)
    .bandwidth(2.5)"#,
    api_props: &[
        ApiPropDoc {
            name: "series",
            ty: "Vec<RidgelineSeries>",
            default: "required",
            description: Bilingual::new(
                "分布行列表（每行包含 id、标签与原始数值样本 `Vec<f64>`）。",
                "Distribution rows with id, label, and raw numeric samples `Vec<f64>`.",
            ),
        },
        ApiPropDoc {
            name: "overlap / row_height",
            ty: "f32 / f32",
            default: "1.85 / 34.0",
            description: Bilingual::new(
                "山脊峰高相对行高的重叠倍数与每行基线间距（像素）。",
                "Peak-height overlap multiplier relative to row height, and vertical row spacing in pixels.",
            ),
        },
        ApiPropDoc {
            name: "bandwidth / unit",
            ty: "Option<f64> / Option<SharedString>",
            default: "Auto / None",
            description: Bilingual::new(
                "可选手动核带宽（留空按 Silverman 规则自动计算）与数值单位。",
                "Optional manual KDE bandwidth (defaults to Silverman's rule) and value unit.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在各分布行之间上下切换焦点山脊。",
                "Move active ridge lens up or down across rows.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "沿横轴微调密度查询准星位置。",
                "Scrub the horizontal density cursor along the active ridge.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("取消激活透镜并恢复全览。", "Dismiss the active ridge lens."),
        },
    ],
    accessibility: &[Bilingual::new(
        "激活浮窗完整展示中位数、Q1–Q3 四分位与当前光标处累计百分位，不依赖颜色判断高低。",
        "Active tooltip displays median, Q1–Q3 spread, and live percentile at the cursor without relying solely on color.",
    )],
    motion: &[Bilingual::new(
        "首次渲染按行错峰由基线升起，激活山脊通过阻尼弹簧平滑抬升并虚化背景行。",
        "Rows unfurl from their baselines in a staggered wave; the focused ridge lifts via spring while dimming neighbors.",
    )],
    responsive: &[Bilingual::new(
        "左侧行标签槽宽在窄屏下自动收窄，保证密度绘制区域留有充足比例。",
        "Left label gutter narrows automatically below 420px to keep density curves legible.",
    )],
    performance: &[Bilingual::new(
        "80 点高斯核评估轻量快速，单画布按从上到下遮挡序渲染并单独重绘顶层激活行。",
        "80-sample Gaussian KDE evaluation is lightweight; single-canvas back-to-front painting elevates the active ridge cleanly.",
    )],
    ai_notes: &[Bilingual::new(
        "每行建议提供至少 12 个以上样本，使核密度估计能稳定呈现分布形态与四分位带。",
        "Provide at least 12 samples per row so KDE curves and quartile bands reflect meaningful distribution shape.",
    )],
};

pub struct RidgelineStory {
    tight_overlap: bool,
}

impl RidgelineStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            tight_overlap: false,
        }
    }
}

fn synthetic_samples(center: f64, spread: f64, second_peak: Option<f64>) -> Vec<f64> {
    let mut out = Vec::with_capacity(48);
    for i in 0..48usize {
        let u = (i as f64 + 0.5) / 48.0;
        // Deterministic bell-like inverse-CDF approximation
        let z = (u * 2.0 - 1.0) * 1.65 + ((i as f64 * 1.7).sin()) * 0.45;
        let base = if let Some(p2) = second_peak {
            if i % 3 == 0 { p2 } else { center }
        } else {
            center
        };
        out.push((base + z * spread).max(5.0));
    }
    out
}

impl Render for RidgelineStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_ov = cx.entity().clone();

        let series = vec![
            RidgelineSeries::new("us-west", "US West", synthetic_samples(36.0, 9.0, None)),
            RidgelineSeries::new("us-east", "US East", synthetic_samples(44.0, 11.0, None)),
            RidgelineSeries::new(
                "eu-cent",
                "EU Central",
                synthetic_samples(52.0, 10.0, Some(78.0)),
            ),
            RidgelineSeries::new("ap-east", "AP East", synthetic_samples(64.0, 13.0, None)),
            RidgelineSeries::new(
                "ap-south",
                "AP South",
                synthetic_samples(76.0, 14.0, Some(106.0)),
            ),
            RidgelineSeries::new("sa-east", "SA East", synthetic_samples(88.0, 15.0, None)),
        ];

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().items_center().gap(Spacing::S2).child(
                    Button::new("story-ridgeline-overlap")
                        .label(if self.tight_overlap {
                            if locale == Locale::ZhCn {
                                "重叠度：紧凑 (2.4x)"
                            } else {
                                "Overlap: Tight (2.4x)"
                            }
                        } else if locale == Locale::ZhCn {
                            "重叠度：标准 (1.8x)"
                        } else {
                            "Overlap: Standard (1.8x)"
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_ov.update(cx, |this, cx| {
                                this.tight_overlap = !this.tight_overlap;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                Ridgeline::new(
                    "story-ridgeline-demo",
                    if locale == Locale::ZhCn {
                        "全球边缘节点延迟密度分布"
                    } else {
                        "Edge node latency distribution by region"
                    },
                    series,
                )
                .unit("ms")
                .overlap(if self.tight_overlap { 2.4 } else { 1.8 })
                .row_height(36.0),
            );

        ComponentDocPage::new(&RIDGELINE_DOC, preview).into_any_element()
    }
}
