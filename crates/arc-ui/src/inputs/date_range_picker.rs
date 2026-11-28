//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/date-range-picker/date-range-picker.tsx` & `.module.css`
//!
//! P4 Component #17: `date-range-picker`
//!
//! - A trigger + panel that picks a start and end together:
//!   - The panel shows a preset rail (Today / Yesterday / Last 7 / Last 30 / This month /
//!     Last month) beside two month grids; each week renders its slice of the range highlight
//!     as a bar (left/width on `physical(0.3, 0)` stretch), and the two endpoints glide from
//!     day to day on `physical(0.3, 0)`.
//!   - Pick flow: the first click anchors the start, hovering stretches the highlight, and the
//!     second click orders and applies the range (re-clicking the same day keeps the anchor for
//!     a zero-day range). Escape and outside pointer down dismiss without applying.
//!   - The visible months slide in the travel direction; prev/next arrows step the window.
//!   - Keyboard: arrows step focus a day / a week (wrapping into the visible window),
//!     Enter picks the focused day, Escape closes.
//!
//! Known deviations from upstream:
//! - The trigger does not grow into the panel (GPUI popover instead); the panel is fixed
//!   two-months wide; no `aria-live` announcements; the Apply button is omitted (second click
//!   applies directly); the locale is fixed to en-US.

use std::{cell::RefCell, rc::Rc};

use arc_motion::{ArcPresence, ArcPresenceConfig, arc_spring, is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Spacing, SpringSpec, Typography, oklab_mix};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    MouseDownEvent, ParentElement, Pixels, RenderOnce, Role, SharedString, Styled,
    TestSupportExt as _, Window,
    base::{Button as BaseButton, StyledExt as _},
    canvas, deferred, div,
    prelude::*,
    px,
};

use super::calendar::{
    CalendarDate, calendar_add_days, calendar_add_months, calendar_date_key, calendar_month_label,
    calendar_month_start, calendar_same_day, calendar_to_epoch_days, calendar_weeks,
};
use super::field_message::render_field_message;

type RangeChangeHandler = Rc<dyn Fn(&Option<(CalendarDate, CalendarDate)>, &mut Window, &mut App)>;

/// The two month grids glide on `physical(0.4, 0)` (`SLIDE`); bars and endpoints stretch/glide
/// on `physical(0.3, 0)`.
pub const fn date_range_slide_spring() -> SpringSpec {
    SpringSpec::visual(0.4, 0.0)
}
pub const fn date_range_stretch_spring() -> SpringSpec {
    SpringSpec::visual(0.3, 0.0)
}

const PRESETS: [&str; 8] = [
    "Today",
    "Yesterday",
    "Last 7 days",
    "Last 30 days",
    "This month",
    "Last month",
    "This quarter",
    "Year to date",
];

/// An inclusive day range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    pub start: CalendarDate,
    pub end: CalendarDate,
}

impl DateRange {
    pub fn ordered(a: CalendarDate, b: CalendarDate) -> Self {
        if calendar_to_epoch_days(a) <= calendar_to_epoch_days(b) {
            Self { start: a, end: b }
        } else {
            Self { start: b, end: a }
        }
    }

    /// Inclusive day count.
    pub fn days(&self) -> i64 {
        calendar_to_epoch_days(self.end) - calendar_to_epoch_days(self.start) + 1
    }
}

#[derive(Clone)]
struct DateRangeInternal {
    uncontrolled: Option<DateRange>,
    seen_value: Option<Option<DateRange>>,
    open: bool,
    /// First anchor of the in-progress pick (`None` when no pick is in progress).
    anchor: Option<CalendarDate>,
    hover: Option<CalendarDate>,
    view_month: CalendarDate,
    focused_date: Option<CalendarDate>,
    preset_active: Option<usize>,
    trigger_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    panel_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus_handle: FocusHandle,
}

impl DateRangeInternal {
    fn new(default_value: Option<DateRange>, cx: &mut App) -> Self {
        Self {
            uncontrolled: default_value,
            seen_value: None,
            open: false,
            anchor: None,
            hover: None,
            view_month: default_value.map_or_else(
                || CalendarDate {
                    year: 2026,
                    month: 11,
                    day: 1,
                },
                |r| calendar_month_start(r.start),
            ),
            focused_date: None,
            preset_active: None,
            trigger_bounds: Rc::new(RefCell::new(None)),
            panel_bounds: Rc::new(RefCell::new(None)),
            focus_handle: cx.focus_handle(),
        }
    }
}

fn preset_range(index: usize, today: CalendarDate) -> DateRange {
    match index {
        0 => DateRange {
            start: today,
            end: today,
        },
        1 => {
            let y = calendar_add_days(today, -1);
            DateRange { start: y, end: y }
        }
        2 => DateRange {
            start: calendar_add_days(today, -6),
            end: today,
        },
        3 => DateRange {
            start: calendar_add_days(today, -29),
            end: today,
        },
        4 => DateRange {
            start: calendar_month_start(today),
            end: today,
        },
        5 => {
            let last = calendar_add_months(today, -1);
            let start = calendar_month_start(last);
            let end = calendar_add_days(calendar_month_start(today), -1);
            DateRange { start, end }
        }
        6 => {
            let q_month = ((today.month.saturating_sub(1)) / 3) * 3 + 1;
            DateRange {
                start: CalendarDate {
                    year: today.year,
                    month: q_month,
                    day: 1,
                },
                end: today,
            }
        }
        7 => DateRange {
            start: CalendarDate {
                year: today.year,
                month: 1,
                day: 1,
            },
            end: today,
        },
        _ => DateRange {
            start: today,
            end: today,
        },
    }
}

/// Arc `DateRangePicker` — a trigger + panel picking a start and end together.
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    label: SharedString,
    value: Option<DateRange>,
    default_value: Option<DateRange>,
    placeholder: SharedString,
    min_date: Option<CalendarDate>,
    max_date: Option<CalendarDate>,
    disabled: bool,
    width: Option<Pixels>,
    on_change: Option<RangeChangeHandler>,
}

impl DateRangePicker {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Date range".into(),
            value: None,
            default_value: None,
            placeholder: "Select dates".into(),
            min_date: None,
            max_date: None,
            disabled: false,
            width: None,
            on_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: DateRange) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: DateRange) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn min_date(mut self, date: CalendarDate) -> Self {
        self.min_date = Some(date);
        self
    }

    pub fn max_date(mut self, date: CalendarDate) -> Self {
        self.max_date = Some(date);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = Some(width.into());
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&Option<(CalendarDate, CalendarDate)>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

fn format_date(d: CalendarDate) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!("{}, {}, {}", MONTHS[(d.month - 1) as usize], d.day, d.year)
}

fn format_range(range: Option<DateRange>, placeholder: &str) -> String {
    match range {
        None => placeholder.to_string(),
        Some(r) if calendar_same_day(r.start, r.end) => format_date(r.start),
        Some(r) => format!("{} – {}", format_date(r.start), format_date(r.end)),
    }
}

impl RenderOnce for DateRangePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let today = CalendarDate {
            year: 2026,
            month: 11,
            day: 27,
        };

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-daterange-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            DateRangeInternal::new(self.default_value, cx)
        });

        if let Some(ext) = self.value {
            let seen = internal.read(cx).seen_value;
            if seen != Some(Some(ext)) {
                internal.update(cx, |s, _| {
                    s.seen_value = Some(Some(ext));
                });
            }
        }

        let is_ctrl = self.value.is_some();
        let committed = if is_ctrl {
            self.value
        } else {
            internal.read(cx).uncontrolled
        };
        let snap = internal.read(cx).clone();
        let open = snap.open && !self.disabled;

        // Shown (draft) range: the anchor+hover preview or the committed draft.
        let shown = snap.anchor.map(|a| {
            let b = snap.hover.unwrap_or(a);
            DateRange::ordered(a, b)
        });
        let draft = shown.or(committed);

        // ── Pick plumbing ─────────────────────────────────────────────────────────────────────
        let ch_pick = self.on_change.clone();
        let is_ctrl_pick = is_ctrl;
        let min_pick = self.min_date;
        let max_pick = self.max_date;
        let pick = move |date: CalendarDate,
                         st: &gpui_kit::Entity<DateRangeInternal>,
                         window: &mut Window,
                         cx: &mut App| {
            let now_p = motion_now(cx);
            let anchor = st.read(cx).anchor;
            match anchor {
                None => {
                    // First click anchors the start.
                    st.update(cx, |s, _| {
                        s.anchor = Some(date);
                        s.hover = Some(date);
                    });
                }
                Some(a) => {
                    // Second click orders and applies to the selection while keeping the panel open
                    // so the user can review the cross-month range or press Apply.
                    let mut range = DateRange::ordered(a, date);
                    if let Some(m) = min_pick
                        && calendar_to_epoch_days(range.start) < calendar_to_epoch_days(m)
                    {
                        range.start = m;
                    }
                    if let Some(m) = max_pick
                        && calendar_to_epoch_days(range.end) > calendar_to_epoch_days(m)
                    {
                        range.end = m;
                    }
                    st.update(cx, |s, _| {
                        if !is_ctrl_pick {
                            s.uncontrolled = Some(range);
                        }
                        s.seen_value = Some(Some(range));
                        s.anchor = None;
                        s.hover = None;
                        s.preset_active = None;
                        s.focused_date = Some(date);
                    });
                    if let Some(handler) = &ch_pick {
                        handler(&Some((range.start, range.end)), window, cx);
                    }
                }
            }
            let _ = now_p;
            window.refresh();
        };

        let apply_preset = {
            let st = internal.clone();
            let ch = self.on_change.clone();
            let is_ctrl_p = is_ctrl;
            move |index: usize, window: &mut Window, cx: &mut App| {
                let range = preset_range(index, today);
                let next_view = calendar_month_start(range.start);
                st.update(cx, |s, _| {
                    if !is_ctrl_p {
                        s.uncontrolled = Some(range);
                    }
                    s.seen_value = Some(Some(range));
                    s.preset_active = Some(index);
                    s.anchor = None;
                    s.hover = None;
                    s.view_month = next_view;
                });
                if let Some(handler) = &ch {
                    handler(&Some((range.start, range.end)), window, cx);
                }
                window.refresh();
            }
        };

        // ── Trigger ───────────────────────────────────────────────────────────────────────────
        let trigger_probe = canvas(
            {
                let probe = snap.trigger_bounds.clone();
                move |rect, _, _| {
                    *probe.borrow_mut() = Some(rect);
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let muted_color = colors.text_muted;
        let trigger_hover = colors.surface_muted;
        let trigger = BaseButton::new(ElementId::NamedChild(
            self.id.clone().into(),
            "trigger".into(),
        ))
        .accessibility_label(SharedString::from(format!(
            "{}: {}",
            self.label,
            format_range(committed, &self.placeholder)
        )))
        .disabled(self.disabled)
        .on_click({
            let st = internal.clone();
            let disabled_flag = self.disabled;
            move |_, window, cx| {
                if disabled_flag {
                    return;
                }
                window.focus(&st.read(cx).focus_handle.clone(), cx);
                st.update(cx, |s, _| {
                    s.open = !s.open;
                    s.anchor = None;
                    s.hover = None;
                    if s.open {
                        s.view_month = committed
                            .or(s.uncontrolled)
                            .map(|r| calendar_month_start(r.start))
                            .unwrap_or(calendar_month_start(today));
                    }
                });
                window.refresh();
            }
        })
        .relative()
        .w_full()
        .h(px(38.0))
        .px(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .rounded(Radii::PILL)
        .border_1()
        .border_color(if self.disabled {
            colors.border
        } else {
            colors.border_strong
        })
        .bg(colors.surface)
        .opacity(if self.disabled { 0.5 } else { 1.0 })
        .when(!self.disabled, |this| {
            this.cursor_pointer().hover(move |s| s.bg(trigger_hover))
        })
        .child(trigger_probe)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(Typography::TEXT_SM)
                .text_color(if committed.is_some() {
                    colors.foreground
                } else {
                    muted_color
                })
                .overflow_hidden()
                .whitespace_nowrap()
                .child(SharedString::from(format_range(
                    committed,
                    &self.placeholder,
                ))),
        );

        // ── Panel: preset rail + two month grids ──────────────────────────────────────────────
        let presence = ArcPresence::new((self.id.clone(), "dr-presence"), open)
            .animate_initial(false)
            .config(ArcPresenceConfig {
                enter_duration: motion.duration.fast,
                exit_duration: motion.duration.instant,
                enter_ease: motion.ease.enter,
                exit_ease: motion.ease.standard,
                fade_on_reduced_motion: true,
            })
            .sample(window, cx);
        let p = presence.progress.clamp(0.0, 1.0);
        let panel_y = if reduced {
            0.0
        } else {
            arc_spring(
                (self.id.clone(), "dr-y"),
                if open { 0.0 } else { -8.0 },
                motion.spring.snappy,
                window,
                cx,
            )
        };

        let dr_id = self.id.clone();
        let is_disabled = |date: CalendarDate| -> bool {
            self.min_date
                .is_some_and(|m| calendar_to_epoch_days(date) < calendar_to_epoch_days(m))
                || self
                    .max_date
                    .is_some_and(|m| calendar_to_epoch_days(date) > calendar_to_epoch_days(m))
        };

        #[allow(clippy::type_complexity)]
        let render_month = |month: CalendarDate,
                            range_now: Option<DateRange>,
                            pane_id: ElementId,
                            id_prefix: &'static str,
                            st: gpui_kit::Entity<DateRangeInternal>,
                            on_pick: Rc<
            dyn Fn(CalendarDate, &gpui_kit::Entity<DateRangeInternal>, &mut Window, &mut App),
        >|
         -> AnyElement {
            let cell_w = 38.0_f32;
            let cell_h = 36.0_f32;
            let bar_bg = oklab_mix(colors.accent, colors.surface_raised, 0.14);
            let hover_cell_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.07);

            let weekday_els: Vec<AnyElement> = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
                .into_iter()
                .map(|wd| {
                    div()
                        .w(px(cell_w))
                        .h(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(Typography::TEXT_XS)
                        .font_medium()
                        .text_color(colors.text_muted)
                        .child(SharedString::from(wd))
                        .into_any_element()
                })
                .collect();

            let mut week_els: Vec<AnyElement> = Vec::with_capacity(6);
            for week in calendar_weeks(month).iter() {
                // This week's slice of the range across IN-MONTH days only (matching upstream).
                let mut bar_left = 0.0_f32;
                let mut bar_width = 0.0_f32;
                if let Some(r) = range_now {
                    let r_start_ep = calendar_to_epoch_days(r.start);
                    let r_end_ep = calendar_to_epoch_days(r.end);
                    let mut first_col: Option<usize> = None;
                    let mut last_col: Option<usize> = None;
                    for (col_idx, d) in week.iter().enumerate() {
                        if d.month != month.month {
                            continue;
                        }
                        let ep = calendar_to_epoch_days(*d);
                        if ep >= r_start_ep && ep <= r_end_ep {
                            if first_col.is_none() {
                                first_col = Some(col_idx);
                            }
                            last_col = Some(col_idx);
                        }
                    }
                    if let (Some(ca), Some(cb)) = (first_col, last_col) {
                        bar_left = ca as f32 * cell_w + 3.0;
                        bar_width = ((cb - ca + 1) as f32 * cell_w - 6.0).max(0.0);
                    }
                }
                let mut day_els: Vec<AnyElement> = Vec::with_capacity(7);
                for date in week.iter() {
                    let outside = date.month != month.month;
                    if outside {
                        day_els.push(
                            div()
                                .w(px(cell_w))
                                .h(px(cell_h))
                                .into_any_element(),
                        );
                        continue;
                    }
                    let key = calendar_date_key(*date);
                    let disabled_here = is_disabled(*date);
                    let in_range = range_now.is_some_and(|r| {
                        calendar_to_epoch_days(*date) >= calendar_to_epoch_days(r.start)
                            && calendar_to_epoch_days(*date) <= calendar_to_epoch_days(r.end)
                    });
                    let edge = range_now.is_some_and(|r| {
                        calendar_same_day(*date, r.start) || calendar_same_day(*date, r.end)
                    });
                    let is_today = calendar_same_day(*date, today);
                    let focused_here = snap
                        .focused_date
                        .is_some_and(|f| calendar_same_day(f, *date));
                    let day_fg = if disabled_here {
                        colors.text_muted
                    } else if edge {
                        colors.accent_foreground
                    } else {
                        colors.foreground
                    };
                    let bg = if edge && in_range {
                        Some(colors.accent)
                    } else {
                        None
                    };
                    let date_for_click = *date;
                    let date_for_hover = *date;
                    let pick_for_click = on_pick.clone();
                    let focus_st = st.clone();
                    let hover_st = st.clone();
                    let today_dot_color = if edge {
                        colors.accent_foreground
                    } else {
                        colors.accent
                    };
                    day_els.push(
                        div()
                            .id(ElementId::NamedChild(
                                pane_id.clone().into(),
                                SharedString::from(format!("{id_prefix}day-{key}")),
                            ))
                            .test_support()
                            .role(Role::GridCell)
                            .aria_selected(in_range)
                            .aria_label(SharedString::from(key.clone()))
                            .relative()
                            .w(px(cell_w))
                            .h(px(cell_h))
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(!disabled_here, |this| {
                                this.cursor_pointer().on_hover(move |hovered, window, cx| {
                                    if *hovered && hover_st.read(cx).anchor.is_some() {
                                        hover_st.update(cx, |s, _| {
                                            s.hover = Some(date_for_hover);
                                            s.preset_active = None;
                                        });
                                        window.refresh();
                                    }
                                })
                            })
                            .on_click(move |_, window, cx| {
                                if disabled_here {
                                    return;
                                }
                                focus_st.update(cx, |s, _| s.focused_date = Some(date_for_click));
                                pick_for_click(date_for_click, &focus_st, window, cx);
                            })
                            .child(
                                div()
                                    .relative()
                                    .w(px(32.0))
                                    .h(px(32.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .text_size(Typography::TEXT_XS)
                                    .when(edge || is_today, |this| this.font_medium())
                                    .text_color(day_fg)
                                    .when_some(bg, |this, bg| this.bg(bg))
                                    .when(focused_here, |this| {
                                        this.border_1().border_color(colors.control_fill)
                                    })
                                    .when(!disabled_here && !edge, |this| {
                                        this.hover(move |s| s.bg(hover_cell_bg))
                                    })
                                    .child(SharedString::from(date.day.to_string()))
                                    .when(is_today, |this| {
                                        this.child(
                                            div()
                                                .absolute()
                                                .bottom(px(3.0))
                                                .w(px(4.0))
                                                .h(px(4.0))
                                                .rounded_full()
                                                .bg(today_dot_color),
                                        )
                                    }),
                            )
                            .into_any_element(),
                    );
                }
                // Week slice bar behind the days.
                let bar_el = if bar_width > 0.0 {
                    Some(
                        div()
                            .absolute()
                            .left(px(bar_left))
                            .top(px(2.0))
                            .w(px(bar_width))
                            .h(px(32.0))
                            .rounded(Radii::PILL)
                            .bg(bar_bg),
                    )
                } else {
                    None
                };
                week_els.push(
                    div()
                        .relative()
                        .flex()
                        .flex_row()
                        .when_some(bar_el, |this, el| this.child(el))
                        .children(day_els)
                        .into_any_element(),
                );
            }
            div()
                .w(px(cell_w * 7.0))
                .flex_none()
                .flex()
                .flex_col()
                .child(
                    div()
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(Typography::TEXT_SM)
                        .font_semibold()
                        .text_color(colors.foreground)
                        .child(SharedString::from(calendar_month_label(month))),
                )
                .child(div().flex().flex_row().children(weekday_els))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .children(week_els),
                )
                .into_any_element()
        };

        let range_for_render = draft;
        let view_month_now = snap.view_month;
        #[allow(clippy::type_complexity)]
        let pick_for_panels: Rc<
            dyn Fn(CalendarDate, &gpui_kit::Entity<DateRangeInternal>, &mut Window, &mut App),
        > = Rc::new(pick);

        let month_a = view_month_now;
        let month_b = calendar_add_months(view_month_now, 1);

        // Preset rail.
        let rail_id = self.id.clone();
        let preset_labels = PRESETS;
        let active_preset = snap.preset_active.or_else(|| {
            draft.and_then(|r| {
                (0..PRESETS.len()).find(|&idx| {
                    let pr = preset_range(idx, today);
                    calendar_same_day(pr.start, r.start) && calendar_same_day(pr.end, r.end)
                })
            })
        });
        let preset_st = internal.clone();
        let rail_els: Vec<AnyElement> = preset_labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let is_active = active_preset == Some(index);
                let label_s = SharedString::from(*label);
                let st_p = preset_st.clone();
                let apply_p = apply_preset.clone();
                let active_bg = oklab_mix(colors.control_fill, colors.surface_raised, 0.10);
                div()
                    .id(ElementId::NamedChild(
                        rail_id.clone().into(),
                        SharedString::from(format!("preset-{index}")),
                    ))
                    .test_support()
                    .role(Role::Button)
                    .aria_label(label_s.clone())
                    .flex_none()
                    .w(px(124.0))
                    .h(px(34.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .rounded(Radii::PILL)
                    .text_size(Typography::TEXT_XS)
                    .when(is_active, |this| this.font_medium())
                    .text_color(if is_active {
                        colors.foreground
                    } else {
                        colors.text_secondary
                    })
                    .bg(if is_active {
                        active_bg
                    } else {
                        Hsla::transparent_black()
                    })
                    .cursor_pointer()
                    .when(!is_active, |this| {
                        this.hover(move |s| s.bg(colors.surface_muted))
                    })
                    .on_click(move |_, window, cx| {
                        apply_p(index, window, cx);
                        let _ = &st_p;
                    })
                    .child(label_s)
                    .into_any_element()
            })
            .collect();

        let prev_st = internal.clone();
        let next_st = internal.clone();
        let nav_id = self.id.clone();

        let popover_el = if presence.should_render() {
            let st_panels = internal.clone();
            let prev_btn = div()
                .id(ElementId::NamedChild(
                    nav_id.clone().into(),
                    "prev-month".into(),
                ))
                .test_support()
                .aria_label("Previous month")
                .absolute()
                .left(px(2.0))
                .top(px(2.0))
                .w(px(28.0))
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(colors.text_secondary)
                .cursor_pointer()
                .hover(move |s| s.bg(colors.surface_muted))
                .on_click(
                    move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                        prev_st.update(cx, |s, _| {
                            s.view_month = calendar_add_months(s.view_month, -1);
                        });
                        window.refresh();
                    },
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_SM)
                        .child(SharedString::from("\u{2039}")),
                );
            let next_btn = div()
                .id(ElementId::NamedChild(
                    nav_id.clone().into(),
                    "next-month".into(),
                ))
                .test_support()
                .aria_label("Next month")
                .absolute()
                .right(px(2.0))
                .top(px(2.0))
                .w(px(28.0))
                .h(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(colors.text_secondary)
                .cursor_pointer()
                .hover(move |s| s.bg(colors.surface_muted))
                .on_click(
                    move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                        next_st.update(cx, |s, _| {
                            s.view_month = calendar_add_months(s.view_month, 1);
                        });
                        window.refresh();
                    },
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_SM)
                        .child(SharedString::from("\u{203a}")),
                );

            let summary_label = SharedString::from(format_range(draft, &self.placeholder));
            let days_count = draft.map(|r| r.days()).unwrap_or(0);
            let days_label = if days_count == 1 {
                SharedString::from("1 day")
            } else if days_count > 1 {
                SharedString::from(format!("{days_count} days"))
            } else {
                SharedString::from("")
            };
            let st_cancel = internal.clone();
            let st_apply = internal.clone();
            let ch_apply = self.on_change.clone();
            let is_ctrl_apply = is_ctrl;
            let footer_el = div()
                .mt(px(8.0))
                .pt(px(10.0))
                .border_t_1()
                .border_color(colors.border_subtle)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_baseline()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .font_medium()
                                .text_color(if draft.is_some() {
                                    colors.foreground
                                } else {
                                    colors.text_muted
                                })
                                .child(summary_label),
                        )
                        .when(!days_label.is_empty(), |this| {
                            this.child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(days_label),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            BaseButton::new(ElementId::NamedChild(
                                nav_id.clone().into(),
                                "cancel-button".into(),
                            ))
                            .accessibility_label("Cancel")
                            .on_click(move |_, window, cx| {
                                st_cancel.update(cx, |s, _| {
                                    s.open = false;
                                    s.anchor = None;
                                    s.hover = None;
                                });
                                window.refresh();
                            })
                            .h(px(30.0))
                            .px(px(12.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(Radii::PILL)
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.text_secondary)
                            .cursor_pointer()
                            .hover(move |s| s.bg(colors.surface_muted))
                            .child(SharedString::from("Cancel")),
                        )
                        .child(
                            BaseButton::new(ElementId::NamedChild(
                                nav_id.clone().into(),
                                "apply-button".into(),
                            ))
                            .accessibility_label("Apply")
                            .disabled(draft.is_none())
                            .on_click(move |_, window, cx| {
                                let Some(r) = draft else {
                                    return;
                                };
                                st_apply.update(cx, |s, _| {
                                    if !is_ctrl_apply {
                                        s.uncontrolled = Some(r);
                                    }
                                    s.seen_value = Some(Some(r));
                                    s.anchor = None;
                                    s.hover = None;
                                    s.open = false;
                                });
                                if let Some(handler) = &ch_apply {
                                    handler(&Some((r.start, r.end)), window, cx);
                                }
                                window.refresh();
                            })
                            .h(px(30.0))
                            .px(px(14.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(Radii::PILL)
                            .bg(colors.control_fill)
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.surface)
                            .when(draft.is_some(), |this| this.cursor_pointer())
                            .child(SharedString::from("Apply")),
                        ),
                );
            Some(
                deferred(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            "panel".into(),
                        ))
                        .test_support()
                        .role(Role::Dialog)
                        .aria_label(SharedString::from(format!("{} range", self.label)))
                        .absolute()
                        .top_full()
                        .mt(px(6.0 + panel_y))
                        .left_0()
                        .w(px(716.0))
                        .p(px(14.0))
                        .rounded(Radii::PANEL)
                        .border_1()
                        .border_color(colors.border)
                        .bg(colors.surface_raised)
                        .shadow(Shadows::floating(theme.mode))
                        .opacity(p)
                        .child(
                            canvas(
                                {
                                    let probe = snap.panel_bounds.clone();
                                    move |rect, _, _| {
                                        *probe.borrow_mut() = Some(rect);
                                    }
                                },
                                {
                                    let st = internal.clone();
                                    let t_ref = snap.trigger_bounds.clone();
                                    move |panel_rect, _, window, _| {
                                        let st = st.clone();
                                        let t_ref = t_ref.clone();
                                        window.on_mouse_event(
                                            move |event: &MouseDownEvent, phase, window, cx| {
                                                if !phase.bubble() || !st.read(cx).open {
                                                    return;
                                                }
                                                let in_trigger = t_ref
                                                    .borrow()
                                                    .is_some_and(|b| b.contains(&event.position));
                                                let in_panel = panel_rect.contains(&event.position);
                                                if !in_trigger && !in_panel {
                                                    st.update(cx, |s, _| {
                                                        s.open = false;
                                                        s.anchor = None;
                                                    });
                                                    window.refresh();
                                                }
                                            },
                                        );
                                    }
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .on_key_down({
                            let st = internal.clone();
                            let pick_k = pick_for_panels.clone();
                            let min_k = self.min_date;
                            let max_k = self.max_date;
                            move |event: &KeyDownEvent, window, cx| {
                                let key = event.keystroke.key.as_str();
                                match key {
                                    "escape" => {
                                        st.update(cx, |s, _| {
                                            s.open = false;
                                            s.anchor = None;
                                        });
                                        window.refresh();
                                    }
                                    "enter" | " " | "space" => {
                                        if let Some(d) = st.read(cx).focused_date {
                                            pick_k(d, &st, window, cx);
                                        }
                                    }
                                    "left" | "arrowleft" | "right" | "arrowright" | "up"
                                    | "arrowup" | "down" | "arrowdown" => {
                                        let from = st
                                            .read(cx)
                                            .focused_date
                                            .unwrap_or(st.read(cx).view_month);
                                        let delta: i64 = match key {
                                            "left" | "arrowleft" => -1,
                                            "right" | "arrowright" => 1,
                                            "up" | "arrowup" => -7,
                                            _ => 7,
                                        };
                                        let mut next = calendar_add_days(from, delta);
                                        if let Some(m) = min_k
                                            && calendar_to_epoch_days(next)
                                                < calendar_to_epoch_days(m)
                                        {
                                            next = m;
                                        }
                                        if let Some(m) = max_k
                                            && calendar_to_epoch_days(next)
                                                > calendar_to_epoch_days(m)
                                        {
                                            next = m;
                                        }
                                        st.update(cx, |s, _| {
                                            s.focused_date = Some(next);
                                            if next.month != s.view_month.month {
                                                s.view_month = calendar_month_start(next);
                                            }
                                        });
                                        window.refresh();
                                    }
                                    _ => {}
                                }
                            }
                        })
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_row()
                                .gap(px(14.0))
                                .child(
                                    div()
                                        .id(ElementId::NamedChild(
                                            dr_id.clone().into(),
                                            "preset-rail".into(),
                                        ))
                                        .flex_none()
                                        .h(px(236.0))
                                        .max_h(px(236.0))
                                        .pr(px(10.0))
                                        .border_r_1()
                                        .border_color(colors.border_subtle)
                                        .overflow_y_scroll()
                                        .on_scroll(|_, _, cx| cx.stop_propagation())
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .children(rail_els),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .relative()
                                                .flex()
                                                .flex_row()
                                                .gap(px(16.0))
                                                .child(render_month(
                                                    month_a,
                                                    range_for_render,
                                                    dr_id.clone(),
                                                    "",
                                                    st_panels.clone(),
                                                    pick_for_panels.clone(),
                                                ))
                                                .child(render_month(
                                                    month_b,
                                                    range_for_render,
                                                    dr_id.clone(),
                                                    "b-",
                                                    st_panels,
                                                    pick_for_panels,
                                                ))
                                                .child(prev_btn)
                                                .child(next_btn),
                                        )
                                        .child(footer_el),
                                ),
                        ),
                )
                .with_priority(25),
            )
        } else {
            None
        };

        let msg_id = ElementId::NamedChild(self.id.clone().into(), "message".into());
        let root_id = self.id.clone();

        div()
            .id(root_id)
            .test_support()
            .when_some(self.width, |this, w| this.w(w))
            .when(self.width.is_none(), |this| this.w_full())
            .flex()
            .flex_col()
            .gap(Spacing::S2)
            .when(self.disabled, |this| this.opacity(0.5))
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_medium()
                    .text_color(colors.foreground)
                    .child(self.label.clone()),
            )
            .child(
                div().relative().w_full().child(
                    div()
                        .relative()
                        .w_full()
                        .flex_none()
                        .child(trigger)
                        .when_some(popover_el, |this, el| this.child(el)),
                ),
            )
            .child(render_field_message(msg_id, None, false, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, test::TestWindowExt as _};

    use super::*;

    const D: fn(i32, u32, u32) -> CalendarDate =
        |year, month, day| CalendarDate { year, month, day };

    #[test]
    fn date_range_ordered_swaps_and_counts_days() {
        let r = DateRange::ordered(D(2026, 11, 20), D(2026, 11, 5));
        assert_eq!(r.start, D(2026, 11, 5));
        assert_eq!(r.end, D(2026, 11, 20));
        assert_eq!(r.days(), 16);
    }

    #[test]
    fn date_range_presets_resolve_offsets() {
        let today = D(2026, 11, 27);
        assert_eq!(
            preset_range(0, today),
            DateRange {
                start: today,
                end: today
            }
        );
        assert_eq!(preset_range(2, today).start, D(2026, 11, 21));
        assert_eq!(preset_range(3, today).start, D(2026, 10, 29));
        // Last month: Nov picker → Oct 1 .. Oct 31.
        assert_eq!(preset_range(5, today).start, D(2026, 10, 1));
        assert_eq!(preset_range(5, today).end, D(2026, 10, 31));
    }

    struct RangeHost {
        value: Option<DateRange>,
        events: Rc<RefCell<Vec<String>>>,
        disabled: bool,
    }

    impl Render for RangeHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            div().w(px(780.0)).p(px(16.0)).child(
                DateRangePicker::new("dr-test")
                    .label("Reporting window")
                    .when_some(self.value, |p, v| p.value(v))
                    .disabled(self.disabled)
                    .on_change(cx.listener({
                        let events = events.clone();
                        move |this, range: &Option<(CalendarDate, CalendarDate)>, _, cx| {
                            match range {
                                Some((a, b)) => events.borrow_mut().push(format!(
                                    "{}..{}",
                                    calendar_date_key(*a),
                                    calendar_date_key(*b)
                                )),
                                None => events.borrow_mut().push("cleared".to_string()),
                            }
                            this.value = range.map(|(a, b)| DateRange { start: a, end: b });
                            cx.notify();
                        }
                    })),
            )
        }
    }

    fn dr_element(name: &str) -> ElementId {
        ElementId::NamedChild(ElementId::Name("dr-test".into()).into(), name.into())
    }

    #[gpui_kit::test]
    fn date_range_picks_presets_and_days(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let host = RangeHost {
            value: None,
            events: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let (view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(dr_element("trigger"), cx);
            window.render_frame(cx);
            let panel = window.find(dr_element("panel"));
            assert_eq!(panel.role(), Some(Role::Dialog));

            // Preset rail applies instantly.
            window.click(dr_element("preset-2"), cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(400));
        assert_eq!(
            events.borrow().last().map(String::as_str),
            Some("2026-11-21..2026-11-27")
        );

        cx.update(|window, cx| {
            for _ in 0..3 {
                window.render_frame(cx);
            }
            // Panel remains open so user can inspect the preset or adjust dates directly.
            assert!(window.try_find(dr_element("panel")).is_some());

            // Two clicks build a range: anchor then end.
            window.click(dr_element("day-2026-11-05"), cx);
            window.render_frame(cx);
            window.click(dr_element("day-2026-11-12"), cx);
            window.render_frame(cx);
            window.click(dr_element("apply-button"), cx);
            window.render_frame(cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(200));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find(dr_element("panel")).is_none());
        });
        assert_eq!(
            events.borrow().last().map(String::as_str),
            Some("2026-11-05..2026-11-12")
        );

        // Disabled swallows the open.
        view.update(cx, |host, cx| {
            host.disabled = true;
            host.value = Some(DateRange {
                start: D(2026, 11, 5),
                end: D(2026, 11, 12),
            });
            cx.notify();
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(dr_element("trigger"), cx);
            window.render_frame(cx);
            assert!(window.try_find(dr_element("panel")).is_none());
        });
    }
}
