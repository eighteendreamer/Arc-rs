//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `calendar`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{Calendar, CalendarDate, calendar_add_days, calendar_weekday};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CALENDAR_DOC: ComponentDoc = ComponentDoc {
    id: "calendar",
    stage: "P4",
    registry_id: "calendar",
    name: Bilingual::new("日历 Calendar", "Calendar"),
    description: Bilingual::new(
        "单月日历：月份在一条侧向条带上滑动（条带位置以“月”为单位沿 `physical(0.36, 0)` 弹簧滑移，restDelta 0.002——快速连点只重定目标同一条弹簧，长跳（Today / Shift+年）只从相邻一个月起步，绝不扫过中间月份）；选中圆盘按周/列定位、沿直线在任意两天间滑移（`spring.morph`），选择进入/离开当月时缩放进出；标题朝条带行进方向交叉淡换（±12px）；每天数字在圆盘真正经过时才变色；键盘网格导航（方向键逐日、Up/Down 逐周、Home/End 周界、PageUp/PageDown 逐月、Shift 逐年），越过禁用日期沿行进方向跳过；Today 按钮滑回当月并选中今天。",
        "A single-month calendar: months sit side by side on one strip whose position (in month units) glides on `physical(0.36, 0)` with `restDelta 0.002` — rapid clicks retarget the same spring and long jumps (Today / Shift+year) start one month away, never scrolling through the months between; the selected disc is positioned by week/column and glides on a straight line between any two days (`spring.morph`), scaling in/out when the selection enters or leaves the month; the title crossfades toward the strip's travel direction (±12px); day numbers flip color only as the disc actually passes them; keyboard grid navigation (arrows step a day, Up/Down a week, Home/End week bounds, PageUp/PageDown a month, Shift a year) stepping past disabled days in the direction of travel; a Today button slides back and selects today.",
    ),
    preview_code: r#"Calendar::new("booking-date", "Booking date")
    .value(date)
    .min_date(CalendarDate { year: 2026, month: 11, day: 1 })
    .max_date(CalendarDate { year: 2027, month: 1, day: 31 })
    .disabled_dates(|d| calendar_weekday(d) == 0)
    .show_today(true)
    .on_change(cx.listener(|this, date: &CalendarDate, _, cx| {
        this.date = *date;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "预约、报销、日程等需要挑选单个日期的场景——月份滑动与圆盘滑移给“翻月/换天”清晰的连续感。",
            "Picking a single date for bookings, expenses, or schedules — the sliding strip and disc give month flips and day changes a clear sense of continuity.",
        ),
        Bilingual::new(
            "需要 min/max 边界或自定义禁用规则（如周末不可选）时。",
            "When min/max bounds or custom disabled rules apply (e.g. weekends).",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "区间选择用 `date-range-picker`；触发器 + 弹层组合用 `date-picker`。",
        "Ranges belong to `date-range-picker`; a trigger + popover combo belongs to `date-picker`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Calendar::new(id, label)` 创建；`.value(CalendarDate)` 受控、`.default_value(...)` 非受控；日期为纯数据 `CalendarDate { year, month, day }`，配套 `calendar_*` 纯函数做日期数学。",
        "Build with `Calendar::new(id, label)`; `.value(CalendarDate)` controls it (`.default_value(...)` uncontrolled); dates are plain `CalendarDate { year, month, day }` data with `calendar_*` helpers for the math.",
    ),
    usage_code: r#"use arc_ui::{Calendar, CalendarDate, calendar_add_days, calendar_weekday};

Calendar::new("deadline", "Deadline")
    .default_value(CalendarDate { year: 2026, month: 12, day: 1 })
    .min_date(CalendarDate { year: 2026, month: 11, day: 1 })
    .show_today(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<CalendarDate> / Option<CalendarDate>",
            default: "None / None（打开在当月）",
            description: Bilingual::new(
                "受控/非受控选中日期。",
                "The controlled/uncontrolled selected date.",
            ),
        },
        ApiPropDoc {
            name: "month / on_month_change",
            ty: "Option<CalendarDate> / Callback",
            default: "None",
            description: Bilingual::new(
                "受控展示月份（取其月初）与月份变更回调。",
                "The controlled display month (its start) and the month-change callback.",
            ),
        },
        ApiPropDoc {
            name: "min_date / max_date / disabled_dates",
            ty: "Option<CalendarDate> / Option<CalendarDate> / Fn(CalendarDate) -> bool",
            default: "None / None / None",
            description: Bilingual::new(
                "可选范围边界与自定义禁用匹配器；禁用日期不可点击且键盘会跳过。",
                "Range bounds and a custom disabled matcher; disabled days are unclickable and skipped by the keyboard.",
            ),
        },
        ApiPropDoc {
            name: "show_today",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "标题行加一个 Today 按钮：滑回当月并选中今天（可用时）。",
                "Adds a Today button to the header: slides back and selects today when available.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "点击日期或 Enter 提交时回传 `&CalendarDate`。",
                "Emits `&CalendarDate` when a day is picked or Enter pressed.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "← / → / ↑ / ↓",
            action: Bilingual::new(
                "逐日 / 逐周移动焦点，越界自动翻月。",
                "Steps a day / a week, flipping the month at the edges.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "移动到本周首日 / 末日。",
                "Moves to the first / last day of the week.",
            ),
        },
        KeyBindingDoc {
            key: "PageUp / PageDown（+Shift）",
            action: Bilingual::new(
                "移动一个月（Shift 为一年），条带滑动跟随。",
                "Moves a month (Shift: a year), with the strip following.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new("提交焦点日期。", "Commits the focused date."),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "网格声明 `Role::Grid` 与月份标签；每个可交互日期声明 `Role::GridCell`、`aria_selected` 与 `YYYY-MM-DD` 无障碍标签；非当前月的窗格标记为惰性。",
            "The grid exposes `Role::Grid` with a month label; interactive days expose `Role::GridCell`, `aria_selected`, and a `YYYY-MM-DD` label; off-month panes are inert.",
        ),
        Bilingual::new(
            "减弱动画模式下条带瞬移、圆盘直接落位、标题原地换字。",
            "Under reduced motion, the strip jumps, the disc lands in place, and the title swaps in place.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "条带弹簧 `physical(0.36, 0)`（restDelta 0.002）按月为单位滑动；长跳从相邻月开始；圆盘 col/row 各一条 `spring.morph` 通道，直线滑过中间的日期并驱动它们的变色时序。",
            "The strip glides per month on `physical(0.36, 0)` (restDelta 0.002); long jumps start one month away; the disc runs col/row `spring.morph` channels, gliding straight across intermediate days and driving their color timing.",
        ),
        Bilingual::new(
            "标题交叉淡换：新月份从行进方向 ±12px 淡入（`standard`），旧月份反向 ±12px 以 `0.14s` 退场。",
            "The title crossfades: the new month fades in from ±12px of the travel direction (`standard`) while the old one exits the other way in `0.14s`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "网格按可用宽度 7 等分列宽，六周固定高度（38px 行高）；窗格宽度即网格宽度。",
        "Columns split the available width into 7; six weeks keep a fixed height (38px rows); pane width matches the grid.",
    )],
    performance: &[Bilingual::new(
        "民用日期数学为纯 `i64` 天数运算（无 chrono 依赖）；条带只渲染 floor/ceil/目标三个月窗格。",
        "Civil date math runs on pure `i64` day counts (no chrono); the strip renders only the floor/ceil/target month panes.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/calendar/calendar.tsx` 与 `.module.css`；已知差异见 `crates/arc-ui/src/inputs/calendar.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/calendar/calendar.tsx` & `.module.css`; known deviations in the `crates/arc-ui/src/inputs/calendar.rs` header.",
    )],
};

pub struct CalendarStory {
    date: CalendarDate,
}

impl CalendarStory {
    pub fn new() -> Self {
        Self {
            date: CalendarDate {
                year: 2026,
                month: 11,
                day: 10,
            },
        }
    }
}

impl Render for CalendarStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let date = self.date;

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(Spacing::S6)
            .child(
                div().w(px(320.0)).child(
                    Calendar::new(
                        "story-calendar",
                        locale.text("预约日期（Today + 边界）", "Booking date (Today + bounds)"),
                    )
                    .value(date)
                    .min_date(CalendarDate {
                        year: 2026,
                        month: 11,
                        day: 1,
                    })
                    .max_date(calendar_add_days(
                        CalendarDate {
                            year: 2027,
                            month: 1,
                            day: 1,
                        },
                        30,
                    ))
                    .disabled_dates(|d| calendar_weekday(d) == 0)
                    .show_today(true)
                    .on_change(cx.listener(
                        |this, date: &CalendarDate, _, cx| {
                            this.date = *date;
                            cx.notify();
                        },
                    )),
                ),
            );

        ComponentDocPage::new(&CALENDAR_DOC, preview).into_any_element()
    }
}
