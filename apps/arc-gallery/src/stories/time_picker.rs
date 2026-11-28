//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `time-picker`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{TimePicker, time_picker_display};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TIME_DOC: ComponentDoc = ComponentDoc {
    id: "time-picker",
    stage: "P4",
    registry_id: "time-picker",
    name: Bilingual::new("时间选择器 Time picker", "Time picker"),
    description: Bilingual::new(
        "固定刻度列表上的时间下拉选择（`minuteStep` 1/5/10/15/30 → 最多 1440 个选项）：触发器显示时钟图标、格式化读数与箭头；读数像表盘一样滚动——更晚的时间自下方升起并带 2–8px 模糊锐化，更早的时间自上方落下；菜单沿 `spring.snappy` 展开（y −6→0、scale .97→1、`fast` 透明度），`instant` 退场；方向键循环移动高亮、Enter/Space 确认、指针悬停移动高亮；选中时间在列表中居中打开并以高亮点标记；`format` 在 `12h`（\"3:15 PM\"）与 `24h`（\"15:15\"）间切换。",
        "A time dropdown over a fixed tick list (`minuteStep` 1/5/10/15/30 → up to 1440 options): the trigger shows a clock glyph, the formatted readout, and a chevron; the shown time rolls like a clock face — a later time rises from below with a 2–8px blur sharpen, an earlier one drops from above; the menu springs open on `spring.snappy` (y −6→0, scale .97→1, `fast` opacity) and exits `instant`; ArrowDown/ArrowUp wrap the highlight, Enter/Space choose, pointer hover moves it; the selected time opens centered with a highlight dot; `format` switches between `12h` (\"3:15 PM\") and `24h` (\"15:15\").",
    ),
    preview_code: r#"TimePicker::new("meeting-time", "Meeting time")
    .minute_step(15)
    .format_24h(false)
    .value(time)
    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
        this.time = value.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "会议时间、提醒、营业时间等从固定刻度中选择的时间输入。",
            "Time inputs chosen from a fixed grid — meetings, reminders, opening hours.",
        ),
        Bilingual::new(
            "不需要自由键入、只需要在分钟粒度刻度上取值时。",
            "When values only need to land on a minute-step tick, not free typing.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要秒、时区或自由键入的精确时间用文本输入加校验。",
        "Seconds, time zones, or free-form precision call for a validated text input.",
    )],
    usage_intro: Bilingual::new(
        "通过 `TimePicker::new(id, label)` 创建；`.value(SharedString)`（`\"HH:MM\"`）受控；`on_change` 回传 `&SharedString`。",
        "Build with `TimePicker::new(id, label)`; `.value(SharedString)` (`\"HH:MM\"`) controls it; `on_change` emits `&SharedString`.",
    ),
    usage_code: r#"use arc_ui::TimePicker;

TimePicker::new("reminder-at", "Remind me at")
    .default_value("09:00")
    .minute_step(30)
    .format_24h(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SharedString> / SharedString",
            default: "None / \"09:00\"",
            description: Bilingual::new(
                "受控/非受控时间（`\"HH:MM\"` 24 小时制内部表示）。",
                "The controlled/uncontrolled time (`\"HH:MM\"` internal representation).",
            ),
        },
        ApiPropDoc {
            name: "minute_step",
            ty: "usize",
            default: "15",
            description: Bilingual::new(
                "刻度间隔（1/5/10/15/30 分钟）。",
                "Tick spacing (1/5/10/15/30 minutes).",
            ),
        },
        ApiPropDoc {
            name: "format_24h",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "`true` 显示 \"15:15\"；`false` 显示 \"3:15 PM\"。",
                "`true` renders \"15:15\"; `false` renders \"3:15 PM\".",
            ),
        },
        ApiPropDoc {
            name: "placeholder / description / disabled",
            ty: "SharedString / Option<SharedString> / bool",
            default: "\"Select a time\" / None / false",
            description: Bilingual::new(
                "空值读数、字段说明与禁用态。",
                "The empty readout, the field description, and the disabled state.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "确认选项时回传 `&SharedString`（内部 `\"HH:MM\"`）。",
                "Emits `&SharedString` on pick (internal `\"HH:MM\"`).",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "未打开时打开；打开后循环移动高亮。",
                "Opens when closed; wraps the highlight when open.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "确认高亮选项；未打开时打开菜单。",
                "Picks the highlighted option; opens the menu when closed.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("关闭菜单。", "Closes the menu."),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "触发器声明 `Role::Button` 与含当前时间的 `aria_label`；菜单声明 `Role::ListBox`，每个选项声明 `Role::ListBoxOption` 与 `aria_selected`。",
            "The trigger exposes `Role::Button` with a time-bearing `aria_label`; the menu exposes `Role::ListBox`, and each option `Role::ListBoxOption` with `aria_selected`.",
        ),
        Bilingual::new(
            "减弱动画模式下读数交叉淡换、菜单瞬移。",
            "Under reduced motion, the readout crossfades and the menu jumps in place.",
        ),
    ],
    motion: &[Bilingual::new(
        "菜单 `spring.snappy`（y −6→0、scale .97→1、`fast` 透明度）/ `instant` 退场；读数 ±0.35em 滚动 + 2–8px 模糊锐化。",
        "The menu springs on `spring.snappy` (y −6→0, scale .97→1, `fast` opacity) and exits `instant`; the readout rolls ±0.35em with a 2–8px blur sharpen.",
    )],
    responsive: &[Bilingual::new(
        "菜单固定 180px 宽、视口最高 240px 滚动；触发器占满字段宽度。",
        "The menu is a fixed 180px wide with a 240px scroll viewport; the trigger fills the field width.",
    )],
    performance: &[Bilingual::new(
        "选项为固定刻度表（最多 1440 项）一次生成；菜单走 deferred 浮层（priority 25），关闭即卸载。",
        "Options come from a fixed tick table (up to 1440 entries) built once; the menu renders through a deferred overlay (priority 25) and unloads when closed.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/time-picker/time-picker.tsx`；已知差异见 `crates/arc-ui/src/inputs/time_picker.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/time-picker/time-picker.tsx`; known deviations in the `crates/arc-ui/src/inputs/time_picker.rs` header.",
    )],
};

pub struct TimePickerStory {
    time: SharedString,
}

impl TimePickerStory {
    pub fn new() -> Self {
        Self {
            time: "09:00".into(),
        }
    }
}

impl Render for TimePickerStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let time = self.time.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(Spacing::S6)
            .children([
                div().w(px(260.0)).child(
                    TimePicker::new(
                        "story-time-picker-12h",
                        locale.text("会议时间（12h）", "Meeting time (12h)"),
                    )
                    .minute_step(15)
                    .format_24h(false)
                    .value(time.clone())
                    .on_change(cx.listener(
                        |this, value: &SharedString, _, cx| {
                            this.time = value.clone();
                            cx.notify();
                        },
                    )),
                ),
                div().w(px(260.0)).child(
                    TimePicker::new(
                        "story-time-picker-24h",
                        SharedString::from(format!(
                            "{} · {}",
                            locale.text(
                                "提醒时间（24h，30 分钟刻度）",
                                "Reminder (24h, 30-minute ticks)"
                            ),
                            time_picker_display(&time, true)
                        )),
                    )
                    .minute_step(30)
                    .format_24h(true)
                    .default_value(time.clone()),
                ),
            ]);

        ComponentDocPage::new(&TIME_DOC, preview).into_any_element()
    }
}
