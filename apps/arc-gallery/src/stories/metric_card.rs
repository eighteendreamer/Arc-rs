//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `metric-card`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, MetricCard};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const METRIC_CARD_DOC: ComponentDoc = ComponentDoc {
    id: "metric-card",
    stage: "P6",
    registry_id: "metric-card",
    name: Bilingual::new("指标卡片 Metric card", "Metric card"),
    description: Bilingual::new(
        "用于仪表盘与数据看板的关键指标卡片：数值区封装 `AnimatedCounter` 实现逐位滚轮数字滚动，涨跌幅胶囊根据 `change` 首字符（`+` / `-` / `−`）自动映射语义色（`11%` 语义底色），切换周期时依据新旧数值增减方向驱动 `label`、`change`、`context` 文字升降替换，并伴随胶囊宽度弹簧形变与卡片悬停轻微抬升。",
        "A KPI card for dashboards: wraps `AnimatedCounter` for digit-by-digit rolling numbers, derives semantic pill tint (`11%` mix) automatically from the leading sign of `change` (`+` / `-` / `−`), slides `label`/`change`/`context` copy along the numeric delta direction, and springs the badge width as text length changes.",
    ),
    preview_code: r#"MetricCard::new("mrr-metric", "Monthly revenue", 48_920.0, "vs last month")
    .prefix("$")
    .change("+14.2%")"#,
    when_to_use: &[
        Bilingual::new(
            "展示核心业务指标（营收、日活、延迟、转化率）及同比/环比变化趋势，并会在切换筛选周期时动态更新数值。",
            "Displaying headline KPIs (revenue, DAU, latency, conversion) with period-over-period delta that updates when filters change.",
        ),
        Bilingual::new(
            "需要多个指标并排成卡片栅格且保证数字列宽稳定不抖动（等宽 tabular-nums）的场景。",
            "Multi-column KPI grids where tabular digit widths keep cards aligned during live updates.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要展示配额上限进度条请使用 `UsageMeter`；需要完整时序折线请使用 `Sparkline` 或 `LineChart`。",
        "Use `UsageMeter` for quota bars against a cap, or `Sparkline` / `LineChart` when full time-series shape matters.",
    )],
    usage_intro: Bilingual::new(
        "使用 `MetricCard::new(id, label, value, context)` 传入指标名、目标数值与对比周期说明，配合 `.prefix(...)`、`.suffix(...)`、`.decimals(...)` 与 `.change(...)` 完成配置。",
        "Construct with `MetricCard::new(id, label, value, context)` and configure `.prefix(...)`, `.suffix(...)`, `.decimals(...)`, and `.change(...)`.",
    ),
    usage_code: r#"use arc_ui::MetricCard;

MetricCard::new("latency", "P95 Latency", 42.6, "vs 7d avg")
    .suffix(" ms")
    .decimals(1)
    .change("-8.4%")"#,
    api_props: &[
        ApiPropDoc {
            name: "label / value / context",
            ty: "SharedString / f64 / SharedString",
            default: "required",
            description: Bilingual::new(
                "指标名称、数值（内置 `AnimatedCounter` 滚轮动效）与底部对照周期说明（如“较上一周期”）。",
                "Metric caption, numeric value animated via `AnimatedCounter`, and comparison context string.",
            ),
        },
        ApiPropDoc {
            name: "prefix / suffix / decimals",
            ty: "Option<SharedString> / Option<SharedString> / usize",
            default: "None / None / 0",
            description: Bilingual::new(
                "货币/单位前后缀及小数位数（最多 6 位），透传至 `AnimatedCounter`。",
                "Currency/unit prefix & suffix plus decimal precision (up to 6), forwarded to `AnimatedCounter`.",
            ),
        },
        ApiPropDoc {
            name: "change",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "涨跌幅文案；自动解析首字符 `+`/`-`/`−` 映射语义色，并按新旧数值方向升降切换与形变宽度。",
                "Delta pill string; leading sign selects semantic color, numeric delta drives slide direction, and width morphs on a spring.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[
        Bilingual::new(
            "卡片暴露 `Role::Region` 与指标标题 `aria_label`，涨跌幅除了颜色之外还显式保留 `+` / `-` 符号与完整文字，满足色觉无障碍要求。",
            "Exposes `Role::Region` with the metric label; trend conveys direction with explicit `+`/`-` signs in addition to color.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 时跳过数字滚动、涨跌幅位移与悬停抬升。",
            "Honors `prefers-reduced-motion` by snapping digit values, trend text, and hover elevation.",
        ),
    ],
    motion: &[Bilingual::new(
        "主数值使用 `AnimatedCounter` 逐位弹簧滚动；趋势胶囊与说明文字沿新旧数值增减方向升降替换，宽度以无过冲弹簧自适应形变。",
        "Primary digits roll via `AnimatedCounter`; trend pill and context text slide along the numeric delta while the pill width morphs on a critically damped spring.",
    )],
    responsive: &[Bilingual::new(
        "卡片自带 `min_w(0)` 与弹性栅格适配，可在 1–4 列看板布局中平滑折行而不发生文本溢出。",
        "Adapts across 1–4 column dashboard grids with `min_w(0)` and wrapping pill/context rows.",
    )],
    performance: &[Bilingual::new(
        "仅在切换周期数值变化或悬停过渡时请求重绘，静止看板保持零帧消耗。",
        "Schedules frames only when numeric values or captions transition; zero overhead at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `metric-card.tsx`：导出 `MetricCard`、`MetricTrend`、`metric_card_trend`、`metric_card_extract_number` 与 `metric_card_swap_direction`。",
        "Faithful port of `metric-card.tsx`, exporting `MetricCard`, `MetricTrend`, `metric_card_trend`, `metric_card_extract_number`, and `metric_card_swap_direction`.",
    )],
};

struct PeriodSnapshot {
    label_zh: &'static str,
    label_en: &'static str,
    context_zh: &'static str,
    context_en: &'static str,
    revenue: f64,
    rev_change: &'static str,
    users: f64,
    users_change: &'static str,
    churn: f64,
    churn_change: &'static str,
}

const PERIODS: &[PeriodSnapshot] = &[
    PeriodSnapshot {
        label_zh: "最近 7 天",
        label_en: "Last 7 days",
        context_zh: "较前 7 天",
        context_en: "vs prior 7d",
        revenue: 12_840.0,
        rev_change: "+6.4%",
        users: 3_420.0,
        users_change: "+11.8%",
        churn: 2.4,
        churn_change: "-0.3%",
    },
    PeriodSnapshot {
        label_zh: "最近 30 天",
        label_en: "Last 30 days",
        context_zh: "较上月同期",
        context_en: "vs last month",
        revenue: 48_920.0,
        rev_change: "+14.2%",
        users: 12_640.0,
        users_change: "+18.5%",
        churn: 1.9,
        churn_change: "-0.8%",
    },
    PeriodSnapshot {
        label_zh: "最近 90 天",
        label_en: "Last 90 days",
        context_zh: "较上一季度",
        context_en: "vs prior quarter",
        revenue: 142_350.0,
        rev_change: "+23.9%",
        users: 34_810.0,
        users_change: "0.0%",
        churn: 2.7,
        churn_change: "+0.5%",
    },
];

pub struct MetricCardStory {
    period_idx: usize,
}

impl MetricCardStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { period_idx: 1 }
    }
}

impl Render for MetricCardStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);
        let snap = &PERIODS[self.period_idx % PERIODS.len()];
        let vs_label = if is_zh {
            snap.context_zh
        } else {
            snap.context_en
        };

        let mut toolbar = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2);
        for (idx, p) in PERIODS.iter().enumerate() {
            let entity = cx.entity().clone();
            let active = idx == self.period_idx;
            toolbar = toolbar.child(
                Button::new(format!("metric-period-{idx}"))
                    .label(if is_zh { p.label_zh } else { p.label_en })
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ButtonSize::Sm)
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.period_idx = idx;
                            cx.notify();
                        });
                    }),
            );
        }

        let preview = div()
            .w_full()
            .max_w(px(760.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(toolbar)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(Spacing::S4)
                    .child(
                        div().flex_1().min_w(px(210.0)).child(
                            MetricCard::new(
                                "metric-rev",
                                if is_zh {
                                    "月度经常性收入"
                                } else {
                                    "Monthly Revenue"
                                },
                                snap.revenue,
                                vs_label,
                            )
                            .prefix(if is_zh { "¥" } else { "$" })
                            .change(snap.rev_change),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(210.0)).child(
                            MetricCard::new(
                                "metric-users",
                                if is_zh {
                                    "活跃团队数"
                                } else {
                                    "Active Teams"
                                },
                                snap.users,
                                vs_label,
                            )
                            .change(snap.users_change),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(210.0)).child(
                            MetricCard::new(
                                "metric-churn",
                                if is_zh { "流失率" } else { "Churn Rate" },
                                snap.churn,
                                vs_label,
                            )
                            .suffix("%")
                            .decimals(1)
                            .change(snap.churn_change),
                        ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(Spacing::S4)
                    .child(
                        div().flex_1().min_w(px(240.0)).child(
                            MetricCard::new(
                                "metric-ex-neutral",
                                if is_zh {
                                    "平均响应时间"
                                } else {
                                    "Median Latency"
                                },
                                38.4,
                                if is_zh {
                                    "与昨日持平"
                                } else {
                                    "flat vs yesterday"
                                },
                            )
                            .suffix(" ms")
                            .decimals(1)
                            .change("0.0%"),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(240.0)).child(
                            MetricCard::new(
                                "metric-ex-plain",
                                if is_zh {
                                    "已移植组件数"
                                } else {
                                    "Ported Components"
                                },
                                97.0,
                                if is_zh {
                                    "P6 批次 1 已完成"
                                } else {
                                    "P6 batch 1 complete"
                                },
                            )
                            .suffix(" / 121")
                            .change("+4"),
                        ),
                    ),
            );

        ComponentDocPage::new(&METRIC_CARD_DOC, preview)
    }
}
