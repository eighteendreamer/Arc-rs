//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `ActivityHeatmap`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{ActivityDay, ActivityHeatmap, ActivityUnit, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static ACTIVITY_HEATMAP_DOC: ComponentDoc = ComponentDoc {
    id: "activity-heatmap",
    stage: "P6",
    registry_id: "activity-heatmap",
    name: Bilingual::new("活动热力图 Activity heatmap", "Activity heatmap"),
    description: Bilingual::new(
        "GitHub 风格贡献热力日历：按周列排布、自动四分位 0–4 级强度着色、对角线波浪入场、选中日期高亮环、交互式等级图例预览/锁定与天数统计说明。",
        "GitHub-style contribution calendar grid arranged by weeks, with automatic quartile 0–4 intensity levels, diagonal wave reveal, selected-date highlight ring, interactive level legend with preview/pinning, and day-count captions.",
    ),
    preview_code: r#"ActivityHeatmap::new("commits", "Contributions in the last 6 months", days)
    .unit(ActivityUnit::new("commit", "commits"))
    .week_starts_on_monday(true)"#,
    when_to_use: &[
        Bilingual::new(
            "展示按日记录的长期活跃度、习惯打卡、代码提交、发布频次或工单量周期规律。",
            "Use to reveal daily streaks, cadence, weekday patterns, and seasonal density across months.",
        ),
        Bilingual::new(
            "需要用户按热力等级筛选特定强度天数，或点选某一天查看对应明细时。",
            "Use when users should filter days by intensity bucket or click a specific date to inspect details.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要精确比较连续数值变化幅度时，请使用 `LineChart` 或 `BrushChart`。",
        "Use `LineChart` or `BrushChart` when exact numeric magnitude comparison is primary.",
    )],
    usage_intro: Bilingual::new(
        "未传入自定义 `thresholds` 时，组件自动以峰值天数的 1/4、2/4、3/4 划分 1–4 级强度；悬停底部 Less–More 色块可预览该等级天数，点击可锁定筛选。",
        "When custom `thresholds` are omitted, intensity levels 1–4 automatically split at quarters of the busiest day; hover Less–More swatches to preview or click to pin a bucket.",
    ),
    usage_code: r#"ActivityHeatmap::new("deploys", "Deployment activity", days)
    .range("2025-10-01", "2026-03-31")
    .thresholds([1, 4, 8, 14])
    .selected("2026-02-14")"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "Vec<ActivityDay>",
            default: "required",
            description: Bilingual::new(
                "每日记录数组（`YYYY-MM-DD` 日期字符串与非负计数）。",
                "Daily entries with ISO `YYYY-MM-DD` dates and non-negative counts.",
            ),
        },
        ApiPropDoc {
            name: "start / end",
            ty: "Option<String> / Option<String>",
            default: "Auto",
            description: Bilingual::new(
                "可选起止 ISO 日期；省略时自动覆盖数据最小至最大日期。",
                "Optional ISO start/end range; defaults to the min–max span of `data`.",
            ),
        },
        ApiPropDoc {
            name: "thresholds / week_starts_on_monday",
            ty: "Option<[u32; 4]> / bool",
            default: "Auto quartiles / false",
            description: Bilingual::new(
                "自定义 4 级强度阈值与每周首日设置（周日或周一）。",
                "Optional 4-level custom thresholds and Sunday vs Monday week start.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在同一周内上下切换相邻日期。",
                "Move day focus up or down within the week.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "向左或向右切换相邻周的同一星期几。",
                "Move focus backward or forward by one week.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "选中当前聚焦日期并触发回调。",
                "Select the focused calendar day.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "解除图例等级锁定与清除焦点。",
                "Unpin active intensity filter and clear focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "悬停与键盘聚焦均显示完整日期与单复数单位计数；图例说明实时汇报当前等级对应的天数。",
        "Hover and keyboard focus announce exact ISO dates and singular/plural counts; legend captions state matching day counts.",
    )],
    motion: &[Bilingual::new(
        "首次加载沿网格对角线以波浪节奏渐次显现，支持全局 Reduced Motion 自动跳过动画。",
        "Initial render reveals cells in a diagonal wave and honors global reduced-motion preference.",
    )],
    responsive: &[Bilingual::new(
        "周列数按日期范围自然延展并支持水平自适应，月份标签自动跳过间距不足的相邻月以防重叠。",
        "Month labels suppress crowded transitions automatically so headers stay clean across arbitrary date spans.",
    )],
    performance: &[Bilingual::new(
        "内置零依赖格里高利历法算法与单画布网格绘制，渲染全年 365+ 天保持 60fps 以上流畅度。",
        "Zero-dependency Gregorian calendar math and single-canvas grid drawing keep full-year heatmaps ultra-responsive.",
    )],
    ai_notes: &[Bilingual::new(
        "日期格式必须严格遵循 `YYYY-MM-DD`，重复日期的计数会自动累加合并。",
        "Always supply dates in `YYYY-MM-DD` format; duplicate entries on the same date are summed automatically.",
    )],
};

pub struct ActivityHeatmapStory {
    monday_start: bool,
    selected: Option<String>,
}

impl ActivityHeatmapStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            monday_start: false,
            selected: Some("2026-02-18".to_string()),
        }
    }
}

fn sample_activity_days() -> Vec<ActivityDay> {
    // 26 weeks: 2025-09-21 through 2026-03-21 (182 days)
    let start = arc_ui::parse_iso_day("2025-09-21").unwrap_or(20_352);
    let mut out = Vec::with_capacity(182);
    for i in 0..182i64 {
        let day = start + i;
        let dow = arc_ui::weekday_of_day(day);
        let base = if dow == 0 || dow == 6 { 1 } else { 4 };
        let hash = ((i * 37 + 13) % 19) as u32;
        let count = if hash < 4 {
            0
        } else if hash < 10 {
            base
        } else if hash < 15 {
            base * 2 + (hash % 3)
        } else {
            base * 3 + (hash % 5)
        };
        out.push(ActivityDay::new(arc_ui::format_iso_day(day), count));
    }
    out
}

impl Render for ActivityHeatmapStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_wk = cx.entity().clone();
        let e_sel = cx.entity().clone();
        let days = sample_activity_days();

        let mut chart = ActivityHeatmap::new(
            "story-activity-heatmap-demo",
            days,
            if locale == Locale::ZhCn {
                "近半年代码提交热力日历"
            } else {
                "Commit activity"
            },
            if locale == Locale::ZhCn {
                "近 26 周"
            } else {
                "Last 26 weeks"
            },
        )
        .unit(if locale == Locale::ZhCn {
            ActivityUnit::new("次提交", "次提交")
        } else {
            ActivityUnit::new("commit", "commits")
        })
        .week_starts_on(if self.monday_start { 1 } else { 0 })
        .on_select_date(move |date, _, cx| {
            e_sel.update(cx, |this, cx| {
                this.selected = Some(date.to_string());
                cx.notify();
            });
        });

        if let Some(sel) = &self.selected {
            chart = chart.selected_date(Some(sel.clone()));
        }

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().items_center().gap(Spacing::S2).child(
                    Button::new("story-heatmap-weekstart")
                        .label(if self.monday_start {
                            if locale == Locale::ZhCn {
                                "每周起始：周一"
                            } else {
                                "Week start: Monday"
                            }
                        } else if locale == Locale::ZhCn {
                            "每周起始：周日"
                        } else {
                            "Week start: Sunday"
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_wk.update(cx, |this, cx| {
                                this.monday_start = !this.monday_start;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(chart);

        ComponentDocPage::new(&ACTIVITY_HEATMAP_DOC, preview).into_any_element()
    }
}
