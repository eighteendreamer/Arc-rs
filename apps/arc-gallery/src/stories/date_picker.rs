//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `date-picker`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{CalendarDate, DatePicker};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const PICKER_DOC: ComponentDoc = ComponentDoc {
    id: "date-picker",
    stage: "P4",
    registry_id: "date-picker",
    name: Bilingual::new("日期选择器 Date picker", "Date picker"),
    description: Bilingual::new(
        "触发器 + 弹层组合的单日期选择器：触发器显示日历图标、格式化读数与箭头；数值变化按部分滚动——更晚的日期自下方升起并带 2–8px 模糊锐化，更早的日期自上方落下，未变化的部分保持不动；弹层沿 `spring.snappy` 展开（y −8→0、scale .95→1、`fast` 透明度），`0.14s` 以 `standard` 退场；内部是 Arc `Calendar`（打开在当前值的月份）加一个带 Clear 按钮与状态行的页脚（每次选择后新文案带模糊升起）；选中日期后高亮滑到位、页脚确认，`300ms` 后弹层自动回到字段。",
        "A trigger + popover around the Arc Calendar: the trigger shows a calendar glyph, the formatted readout, and a chevron; value changes roll per part — a later date rises from below with a 2–8px blur sharpen, an earlier one drops from above, and unchanged parts stay still; the popover springs open on `spring.snappy` (y −8→0, scale .95→1, `fast` opacity) and exits in `0.14s` on `standard`; inside sits the Calendar (opening on the current value's month) plus a footer with a Clear button and a status line whose copy rises with a soft blur on each pick; a picked day lets the highlight glide onto it, the footer confirm it, and `300ms` later the popover returns to the field.",
    ),
    preview_code: r#"DatePicker::new("trip-date", "Trip date")
    .placeholder("Select a date")
    .value(date)
    .min_date(CalendarDate { year: 2026, month: 11, day: 1 })
    .max_date(CalendarDate { year: 2027, month: 1, day: 31 })
    .description("Bookings start from November 2026.")
    .on_change(cx.listener(|this, date: &Option<CalendarDate>, _, cx| {
        this.date = *date;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "表单里的单日期字段——触发器保持表单紧凑，弹层按需展开。",
            "Single-date fields in forms — the trigger keeps the form compact and the popover opens on demand.",
        ),
        Bilingual::new(
            "需要日历边界（min/max）或自定义禁用规则时。",
            "When calendar bounds (min/max) or custom disabled rules apply.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "常驻可见的月历用 `Calendar`；区间选择用 `date-range-picker`。",
        "Always-visible month grids belong to `Calendar`; ranges to `date-range-picker`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `DatePicker::new(id, label)` 创建；`.value(CalendarDate)` 受控；`on_change` 回传 `&Option<CalendarDate>`（`None` 表示已清空）。",
        "Build with `DatePicker::new(id, label)`; `.value(CalendarDate)` controls it; `on_change` emits `&Option<CalendarDate>` (`None` means cleared).",
    ),
    usage_code: r#"use arc_ui::{DatePicker, CalendarDate};

DatePicker::new("invoice-date", "Invoice date")
    .default_value(CalendarDate { year: 2026, month: 11, day: 15 })
    .show_today(true)
    .description("Issued date of the invoice.")"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<CalendarDate> / Option<CalendarDate>",
            default: "None / None",
            description: Bilingual::new("受控/非受控日期。", "The controlled/uncontrolled date."),
        },
        ApiPropDoc {
            name: "placeholder / description",
            ty: "SharedString / Option<SharedString>",
            default: "\"Select a date\" / None",
            description: Bilingual::new(
                "空值触发器文案与字段说明。",
                "The empty-trigger copy and the field description.",
            ),
        },
        ApiPropDoc {
            name: "min_date / max_date / disabled_dates",
            ty: "Option<CalendarDate> / … / Fn(CalendarDate) -> bool",
            default: "None / None / None",
            description: Bilingual::new(
                "透传给日历的可选范围与禁用规则。",
                "Range bounds and the disabled matcher passed through to the calendar.",
            ),
        },
        ApiPropDoc {
            name: "show_today / disabled",
            ty: "bool / bool",
            default: "false / false",
            description: Bilingual::new(
                "日历标题行的 Today 按钮与禁用态。",
                "The calendar's Today button and the disabled state.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "选中或清空时回传 `&Option<CalendarDate>`。",
                "Emits `&Option<CalendarDate>` on pick or clear.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / Enter / Space",
            action: Bilingual::new(
                "打开弹层；焦点直接落在拥有 tab stop 的日期上，方向键立即可用。",
                "Opens the popover; focus lands on the tab-stop day so arrows work at once.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "关闭弹层并把焦点交还触发器。",
                "Closes the popover and returns focus to the trigger.",
            ),
        },
        KeyBindingDoc {
            key: "日历键盘（见 Calendar）",
            action: Bilingual::new(
                "方向键 / Home / End / PageUp / PageDown 在弹层内照常工作。",
                "Arrows / Home / End / PageUp / PageDown keep working inside the popover.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "触发器声明 `Role::Button`、`aria_label`（含当前日期）；弹层声明 `Role::Dialog` 与 \"<label> calendar\" 标签。",
            "The trigger exposes `Role::Button` with a labelled `aria_label`; the popover exposes `Role::Dialog` labelled \"<label> calendar\".",
        ),
        Bilingual::new(
            "减弱动画模式下读数部分交叉淡换、弹层瞬移、选中后立即关闭。",
            "Under reduced motion, readout parts crossfade, the popover jumps in place, and picks close immediately.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "弹层 `spring.snappy`（y −8→0、scale .95→1、`fast` 透明度）/ `0.14s` `standard` 退场；读数按部分 ±0.35em 滚动 + 2–8px 模糊锐化；页脚文案 0.3em 升起。",
            "The popover springs on `spring.snappy` (y −8→0, scale .95→1, `fast` opacity) and exits in `0.14s` on `standard`; readout parts roll ±0.35em with a 2–8px blur sharpen; footer copy rises 0.3em.",
        ),
        Bilingual::new(
            "选中后 `300ms` 关闭（减弱动画立即），让高亮滑到位、页脚确认完成再回字段。",
            "Picks close after `300ms` (immediately under reduced motion), letting the highlight glide in and the footer confirm before returning to the field.",
        ),
    ],
    responsive: &[Bilingual::new(
        "弹层固定 320px 宽（容纳六周日历）；触发器占满字段宽度。",
        "The popover is a fixed 320px wide (fitting the six-week calendar); the trigger fills the field width.",
    )],
    performance: &[Bilingual::new(
        "弹层走 deferred 浮层（priority 25），关闭即卸载；日期数学复用 `calendar` 的纯 `i64` 运算。",
        "The popover renders through a deferred overlay (priority 25) and unloads when closed; date math reuses the calendar's pure `i64` helpers.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/date-picker/date-picker.tsx`；已知差异见 `crates/arc-ui/src/inputs/date_picker.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/date-picker/date-picker.tsx`; known deviations in the `crates/arc-ui/src/inputs/date_picker.rs` header.",
    )],
};

pub struct DatePickerStory {
    date: Option<CalendarDate>,
}

impl DatePickerStory {
    pub fn new() -> Self {
        Self {
            date: Some(CalendarDate {
                year: 2026,
                month: 11,
                day: 19,
            }),
        }
    }
}

impl Render for DatePickerStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let date = self.date;

        let preview = div().w_full().flex().flex_row().flex_wrap().gap(Spacing::S6).child(
            div().w(px(320.0)).child(
                {
                    let picker = DatePicker::new(
                        "story-date-picker",
                        locale.text("出差日期（含 Clear 页脚）", "Trip date (with a Clear footer)"),
                    )
                    .description(locale.text(
                        "打开弹层选择日期，观察读数按部分滚动与页脚确认；Clear 清空。Escape 关闭。",
                        "Open the popover and pick a date to watch the readout roll per part and the footer confirm; Clear empties it. Escape closes.",
                    ))
                    .show_today(true)
                    .on_change(cx.listener(|this, date: &Option<CalendarDate>, _, cx| {
                        this.date = *date;
                        cx.notify();
                    }));
                    match date {
                        Some(d) => picker.value(d),
                        None => picker,
                    }
                },
            ),
        );

        ComponentDocPage::new(&PICKER_DOC, preview).into_any_element()
    }
}
