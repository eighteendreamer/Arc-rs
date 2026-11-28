//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `date-range-picker`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{CalendarDate, DateRange, DateRangePicker};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DR_DOC: ComponentDoc = ComponentDoc {
    id: "date-range-picker",
    stage: "P4",
    registry_id: "date-range-picker",
    name: Bilingual::new("日期区间选择器 Date range picker", "Date range picker"),
    description: Bilingual::new(
        "一次选择起止日期的触发器 + 面板组合：面板左侧是快捷区间栏（Today / Yesterday / Last 7 / Last 30 / This month / Last month），右侧是并排两个月网格；每一周渲染自己的区间高亮切片（左/宽沿 `physical(0.3, 0)` 拉伸），两个端点在日期之间以 `physical(0.3, 0)` 滑移；拾取流程为「第一次点击锚定起点 → 悬停拉伸高亮 → 第二次点击排序并应用」；可见月份沿行进方向滑动，prev/next 箭头步进窗口；Escape 与面板外点击不应用直接关闭。",
        "A trigger + panel that picks a start and end together: the panel shows a preset rail (Today / Yesterday / Last 7 / Last 30 / This month / Last month) beside two month grids; each week renders its slice of the range highlight as a bar (left/width on `physical(0.3, 0)` stretch) and the two endpoints glide between days on `physical(0.3, 0)`; the pick flow is \"first click anchors the start → hovering stretches the highlight → second click orders and applies\"; the visible months slide in the travel direction and prev/next arrows step the window; Escape and outside pointer down dismiss without applying.",
    ),
    preview_code: r#"DateRangePicker::new("report-window")
    .label("Reporting window")
    .value(range)
    .min_date(CalendarDate { year: 2026, month: 1, day: 1 })
    .max_date(CalendarDate { year: 2027, month: 6, day: 30 })
    .on_change(cx.listener(|this, range: &Option<(CalendarDate, CalendarDate)>, _, cx| {
        this.range = range.map(|(a, b)| DateRange { start: a, end: b });
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "报表、过滤器、预订等需要成对选择起止日期的场景——快捷区间栏让常用窗口一键可达。",
            "Reports, filters, and bookings that pick a start and end together — the preset rail keeps common windows one click away.",
        ),
        Bilingual::new(
            "需要悬停预览区间拉伸与端点滑移的强反馈时。",
            "When the stretching hover preview and gliding endpoints give the feedback you want.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "单日期字段用 `date-picker`；常驻月历用 `Calendar`。",
        "Single dates belong to `date-picker`; always-visible grids to `Calendar`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `DateRangePicker::new(id)` 创建（label 默认 \"Date range\"）；`.value(DateRange)` 受控；`on_change` 在应用区间时回传 `&Option<(CalendarDate, CalendarDate)>`。",
        "Build with `DateRangePicker::new(id)` (label defaults to \"Date range\"); `.value(DateRange)` controls it; `on_change` emits `&Option<(CalendarDate, CalendarDate)>` when a range applies.",
    ),
    usage_code: r#"use arc_ui::{DateRangePicker, DateRange};

DateRangePicker::new("billing-period")
    .label("Billing period")
    .default_value(DateRange {
        start: CalendarDate { year: 2026, month: 11, day: 1 },
        end: CalendarDate { year: 2026, month: 11, day: 30 },
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<DateRange> / Option<DateRange>",
            default: "None / None",
            description: Bilingual::new(
                "受控/非受控区间（`DateRange { start, end }`，含两端）。",
                "The controlled/uncontrolled range (`DateRange { start, end }`, inclusive).",
            ),
        },
        ApiPropDoc {
            name: "label / placeholder",
            ty: "SharedString / SharedString",
            default: "\"Date range\" / \"Select dates\"",
            description: Bilingual::new(
                "触发器与弹层的可访问名称及空值读数。",
                "The accessible name of trigger and panel, and the empty readout.",
            ),
        },
        ApiPropDoc {
            name: "min_date / max_date",
            ty: "Option<CalendarDate> / Option<CalendarDate>",
            default: "None / None",
            description: Bilingual::new(
                "应用时对起止日期做夹取。",
                "Applied ranges clamp their ends to these bounds.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "第二次点击或快捷区间应用时回传；`None` 保留给清空语义。",
                "Emits on the second pick or a preset apply; `None` is reserved for clearing.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "← / → / ↑ / ↓",
            action: Bilingual::new(
                "移动焦点日期（逐日 / 逐周），越界自动翻月。",
                "Moves the focused day (a day / a week), flipping the month at the edges.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "拾取焦点日期（锚定或完成区间）。",
                "Picks the focused day (anchors or completes the range).",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "不应用关闭面板并取消锚点。",
                "Closes without applying and clears the anchor.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "面板声明 `Role::Dialog`；日期单元声明 `Role::GridCell` 与 `aria_selected`（在区间内）；快捷区间按钮带各自标签。",
            "The panel exposes `Role::Dialog`; day cells expose `Role::GridCell` with `aria_selected` (in range); preset buttons carry their own labels.",
        ),
        Bilingual::new(
            "减弱动画模式下区间条与端点瞬移、面板原地展开。",
            "Under reduced motion, range bars and endpoints land instantly and the panel opens in place.",
        ),
    ],
    motion: &[Bilingual::new(
        "月份滑移 `physical(0.4, 0)`（SLIDE）；每周区间条与端点滑移 `physical(0.3, 0)`（STRETCH/GLIDE）；面板 `spring.snappy` 展开（y −8→0）。",
        "Months slide on `physical(0.4, 0)` (SLIDE); weekly bars and endpoints stretch/glide on `physical(0.3, 0)` (STRETCH/GLIDE); the panel springs on `spring.snappy` (y −8→0).",
    )],
    responsive: &[Bilingual::new(
        "面板固定 712px 宽（预设栏 + 两个月并排）；触发器占满字段宽度。",
        "The panel is a fixed 712px wide (preset rail + two months side by side); the trigger fills the field width.",
    )],
    performance: &[Bilingual::new(
        "两个月网格一次渲染（各 42 格），区间条直接以 div 绘制；日期数学复用 `calendar` 的纯 `i64` 运算。",
        "Both month grids render at once (42 cells each) with range bars drawn as plain divs; date math reuses the calendar's pure `i64` helpers.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/date-range-picker/date-range-picker.tsx`；已知差异见 `crates/arc-ui/src/inputs/date_range_picker.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/date-range-picker/date-range-picker.tsx`; known deviations in the `crates/arc-ui/src/inputs/date_range_picker.rs` header.",
    )],
};

pub struct DateRangePickerStory {
    range: Option<DateRange>,
}

impl DateRangePickerStory {
    pub fn new() -> Self {
        Self {
            range: Some(DateRange {
                start: CalendarDate {
                    year: 2026,
                    month: 11,
                    day: 18,
                },
                end: CalendarDate {
                    year: 2026,
                    month: 12,
                    day: 11,
                },
            }),
        }
    }
}

impl Render for DateRangePickerStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let range = self.range;

        let preview =
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(Spacing::S6)
                .child(div().w(px(760.0)).child({
                    let picker = DateRangePicker::new("story-date-range")
                        .label(locale.text(
                            "报表区间（快捷栏 + 双月）",
                            "Reporting window (presets + two months)",
                        ))
                        .on_change(cx.listener(
                            |this, range: &Option<(CalendarDate, CalendarDate)>, _, cx| {
                                this.range = range.map(|(a, b)| DateRange { start: a, end: b });
                                cx.notify();
                            },
                        ));
                    match range {
                        Some(r) => picker.value(r),
                        None => picker,
                    }
                }));

        ComponentDocPage::new(&DR_DOC, preview).into_any_element()
    }
}
