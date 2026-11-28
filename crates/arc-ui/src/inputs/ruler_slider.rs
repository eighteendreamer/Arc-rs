//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/ruler-slider/ruler-slider.tsx` & `.module.css`
//!
//! P4 Component #13: `ruler-slider`
//!
//! - A precise value input shaped like a tape measure. A ruler of ticks slides under a fixed
//!   needle:
//!   - Drag it 1:1 (`with_travel(false)`); pull past either end and the band rubber-bands back
//!     (`STRETCH = 44px`).
//!   - Flick it and it coasts with Momentum inertia (`power 0.42`, `timeConstant 260ms`, boundary
//!     bounce `420/36`) onto a tick via Motion's exact inertia solver (`arc_motion::InertiaSolver`);
//!     every tick passing the needle commits, so the readout rolls with the tape.
//!   - Tap a spot and the tape glides there on `spring.snappy` (physically restated); keys and
//!     horizontal trackpad scrolling move the tape too (a wheel pause of `120ms` settles it).
//!   - The readout rolls each digit as the tape passes, sharing the `slider` odometer formulas;
//!     column keys are place-value keyed so `99.5 → 100.0` opens a column without jumping.
//!   - Arrows step one tick; Shift+arrows and PageUp/PageDown move one labelled tick
//!     (`majorEvery`); Home and End go to the ends.
//!
//! Known deviations from upstream:
//! - The wheel settle uses the same glide spring as keys/taps (upstream also glides).
//! - The web-only `name` hidden input is omitted.

use std::{cell::RefCell, rc::Rc};

use arc_motion::{
    DragTracker, InertiaConfig, InertiaSolver, arc_spring_with_options, is_reduced_motion,
    motion_now, rubber_band_signed, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Spacing, SpringSpec, Typography, oklab_mix};
use gpui_kit::{
    App, Bounds, Corners, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role,
    ScrollEvent, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _, canvas,
    div, prelude::*, px, quad,
};

use super::slider::{RollingNumber, render_rolling_number};

type RulerHandler = Rc<dyn Fn(&f32, &mut Window, &mut App)>;

/// Pixels the tape may be pulled past either end (`STRETCH`).
pub const RULER_STRETCH_PX: f32 = 44.0;
/// How far a tap may wander before it counts as a drag (`TAP_SLOP`).
pub const RULER_TAP_SLOP_PX: f32 = 4.0;
/// Flick power fed to the inertia solver (`POWER`).
pub const RULER_POWER: f64 = 0.42;
/// Flick time constant in ms (`TIME_CONSTANT`).
pub const RULER_TIME_CONSTANT_MS: f64 = 260.0;
/// A wheel pause of `120ms` settles the tape on a tick.
pub const RULER_WHEEL_SETTLE_SECS: f64 = 0.12;

/// The glide spring runs as a physical spring so a mid-flight retarget keeps its speed
/// (`spring.snappy` restated physically).
pub const fn ruler_glide_spring() -> SpringSpec {
    let root = std::f64::consts::TAU / (0.26 * 1.2);
    SpringSpec::physics((root * root) as f32, (2.0 * root) as f32)
}

#[derive(Clone)]
enum RulerMotion {
    Idle,
    Dragging,
    /// Coasting after a flick: `(solver, start_secs)`.
    Coasting(InertiaSolver, f64),
}

#[derive(Clone)]
struct RulerInternal {
    uncontrolled: f32,
    /// Free-running needle position (a float value; ticks commit as they pass).
    pos: f32,
    motion: RulerMotion,
    /// Pending wheel settle: glide to the nearest tick after the wheel pauses.
    wheel_settle_at: Option<f64>,
    /// Where the displayed needle sits (seed for glides).
    displayed_pos: f32,
    tracker: DragTracker,
    drag_start_px: f32,
    drag_from_value: f32,
    moved: bool,
    viewport_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus_handle: FocusHandle,
}

impl RulerInternal {
    fn new(initial: f32, cx: &mut App) -> Self {
        Self {
            uncontrolled: initial,
            pos: initial,
            motion: RulerMotion::Idle,
            wheel_settle_at: None,
            displayed_pos: initial,
            tracker: DragTracker::new(0.0),
            drag_start_px: 0.0,
            drag_from_value: initial,
            moved: false,
            viewport_bounds: Rc::new(RefCell::new(None)),
            focus_handle: cx.focus_handle(),
        }
    }
}

fn decimals_of(value: f32) -> usize {
    let text = format!("{value}");
    text.split('.')
        .nth(1)
        .map_or(0, |frac| frac.trim_end_matches('0').len())
}

pub fn ruler_snap(input: f32, min: f32, max: f32, step: f32, decimals: usize) -> f32 {
    let step = if step > 0.0 { step } else { 1.0 };
    let factor = 10.0_f32.powi(decimals as i32);
    let snapped = min + ((input - min) / step).round() * step;
    ((snapped * factor).round() / factor).clamp(min, max)
}

pub fn ruler_format_default(value: f64, decimals: usize) -> String {
    let rounded = format!("{value:.decimals$}");
    let (sign, rest) = rounded
        .strip_prefix('-')
        .map(|r| ("-", r))
        .unwrap_or(("", rounded.as_str()));
    let (whole, frac) = match rest.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (rest, None),
    };
    let mut grouped = String::new();
    let len = whole.len();
    for (idx, ch) in whole.chars().enumerate() {
        grouped.push(ch);
        let rem = len - 1 - idx;
        if rem > 0 && rem % 3 == 0 {
            grouped.push(',');
        }
    }
    match frac {
        Some(f) => format!("{sign}{grouped}.{f}"),
        None => format!("{sign}{grouped}"),
    }
}

/// Arc `RulerSlider` — a tape-measure value input with a sliding tick ruler under a needle.
#[derive(IntoElement)]
pub struct RulerSlider {
    id: ElementId,
    label: SharedString,
    value: Option<f32>,
    default_value: Option<f32>,
    min: f32,
    max: f32,
    step: f32,
    large_step: Option<f32>,
    major_every: usize,
    spacing: f32,
    format: Option<Rc<dyn Fn(f64) -> String>>,
    unit: Option<SharedString>,
    disabled: bool,
    width: Option<Pixels>,
    on_value_change: Option<RulerHandler>,
    on_value_commit: Option<RulerHandler>,
}

impl RulerSlider {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
            default_value: None,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            large_step: None,
            major_every: 10,
            spacing: 10.0,
            format: None,
            unit: None,
            disabled: false,
            width: None,
            on_value_change: None,
            on_value_commit: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: f32) -> Self {
        self.default_value = Some(value);
        self
    }

    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// The value of one small tick. The tape always rests on a tick.
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// PageUp, PageDown, and Shift with an arrow move this far (defaults to one labelled tick).
    pub fn large_step(mut self, large_step: f32) -> Self {
        self.large_step = Some(large_step);
        self
    }

    /// Small ticks between labelled ticks.
    pub fn major_every(mut self, major_every: usize) -> Self {
        self.major_every = major_every.max(1);
        self
    }

    /// Pixels between small ticks. Wider spacing gives finer control.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing.max(1.0);
        self
    }

    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// Unit shown after the readout and spoken with the value, such as "cm".
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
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

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Runs once the tape comes to rest after a drag, a flick, a tap, or a key.
    pub fn on_value_commit(
        mut self,
        handler: impl Fn(&f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_commit = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RulerSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let min = self.min;
        let max = self.max;
        let step = if self.step > 0.0 { self.step } else { 1.0 };
        let decimals = decimals_of(step).max(decimals_of(min));
        let per_unit = self.spacing / step;
        let large = self.large_step.unwrap_or(step * self.major_every as f32);
        let format_value: Rc<dyn Fn(f64) -> String> = self
            .format
            .clone()
            .unwrap_or_else(|| Rc::new(move |v| ruler_format_default(v, decimals)));

        let state_id = ElementId::NamedChild(self.id.clone().into(), "__arc-ruler-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            let initial = ruler_snap(
                self.value.or(self.default_value).unwrap_or(min),
                min,
                max,
                step,
                decimals,
            );
            RulerInternal::new(initial, cx)
        });

        // Controlled external value sync: a value from outside moves the tape there.
        if let Some(ext) = self.value {
            let snapped = ruler_snap(ext, min, max, step, decimals);
            let cur = internal.read(cx).uncontrolled;
            if (snapped - cur).abs() > f32::EPSILON {
                internal.update(cx, |s, _| {
                    s.uncontrolled = snapped;
                });
            }
        }

        let snap_state = internal.read(cx).clone();
        let current = self.value.map_or(snap_state.uncontrolled, |v| {
            ruler_snap(v, min, max, step, decimals)
        });

        let is_disabled = self.disabled;
        let is_controlled = self.value.is_some();
        let on_change = self.on_value_change.clone();
        let on_commit = self.on_value_commit.clone();

        // ── Needle position resolution ────────────────────────────────────────────────────────
        // Dragging and coasting set the position directly; idle glides run the spring channel.
        let mut target = current;
        let mut opts = SpringOptions::new(ruler_glide_spring())
            .with_rest_thresholds(step / 200.0, step / 20.0);
        let mut pos_now = snap_state.pos;
        let mut idle = matches!(snap_state.motion, RulerMotion::Idle);
        match &snap_state.motion {
            RulerMotion::Dragging => {
                pos_now = snap_state.pos;
                target = pos_now;
                opts = opts.with_initial_value(pos_now).with_travel(false);
            }
            RulerMotion::Coasting(solver, started_at) => {
                let started_at = *started_at;
                let mut solver = solver.clone();
                let sample = solver.sample_ms((now - started_at) * 1000.0);
                let stretch_units = RULER_STRETCH_PX / per_unit.max(1e-4);
                let raw_val = if sample.value.is_finite() {
                    sample.value
                } else {
                    current
                };
                pos_now = raw_val.clamp(min - stretch_units, max + stretch_units);
                if sample.done {
                    let next = ruler_snap(pos_now, min, max, step, decimals);
                    internal.update(cx, |s, _| {
                        s.motion = RulerMotion::Idle;
                        s.pos = next;
                        s.displayed_pos = next;
                        if !is_controlled {
                            s.uncontrolled = next;
                        }
                    });
                    pos_now = next;
                    target = next;
                    opts = opts.with_initial_value(next).with_travel(false);
                    idle = true;
                    if let Some(handler) = on_commit.clone() {
                        window.defer(cx, move |window, cx| {
                            handler(&next, window, cx);
                        });
                    }
                } else {
                    window.request_animation_frame();
                    // Ticks passing the needle commit as the tape coasts.
                    let tick = ruler_snap(pos_now, min, max, step, decimals);
                    let tick_changed = (tick - current).abs() > f32::EPSILON;
                    internal.update(cx, |s, _| {
                        s.motion = RulerMotion::Coasting(solver, started_at);
                        s.pos = pos_now;
                        s.displayed_pos = pos_now;
                        if !is_controlled && tick_changed {
                            s.uncontrolled = tick;
                        }
                    });
                    if tick_changed
                        && let Some(handler) = on_change.clone()
                    {
                        window.defer(cx, move |window, cx| {
                            handler(&tick, window, cx);
                        });
                    }
                    target = pos_now;
                    opts = opts.with_initial_value(pos_now).with_travel(false);
                }
            }
            RulerMotion::Idle => {}
        }

        // Wheel pause settle: glide to the nearest tick after the wheel stops.
        if let Some(settle_at) = snap_state.wheel_settle_at
            && now >= settle_at
        {
            let next = ruler_snap(pos_now, min, max, step, decimals);
            internal.update(cx, |s, _| {
                s.wheel_settle_at = None;
                if !is_controlled {
                    s.uncontrolled = next;
                }
            });
            target = next;
            if let Some(handler) = on_commit.clone() {
                window.defer(cx, move |window, cx| {
                    handler(&next, window, cx);
                });
            }
        }

        if (pos_now - snap_state.displayed_pos).abs() > f32::EPSILON && !idle {
            opts = opts.with_initial_value(pos_now);
        }
        let pos_sample =
            arc_spring_with_options((self.id.clone(), "pos"), target, opts, window, cx);
        let stretch_units_cap = RULER_STRETCH_PX / per_unit.max(1e-4);
        let raw_pos = if idle { pos_sample.value } else { pos_now };
        let pos = if raw_pos.is_finite() {
            raw_pos.clamp(min - stretch_units_cap, max + stretch_units_cap)
        } else {
            current.clamp(min, max)
        };
        if idle {
            internal.update(cx, |s, _| s.displayed_pos = pos);
        }

        let tick_spacing = self.spacing;
        // ── Tape geometry ─────────────────────────────────────────────────────────────────────
        let viewport_width = snap_state
            .viewport_bounds
            .borrow()
            .map_or(280.0_f32, |b| f32::from(b.size.width).max(1.0));
        let tape_x = -((pos - min) * per_unit);
        let major_every = self.major_every.max(1) as i64;
        let half_every = if major_every % 2 == 0 {
            Some(major_every / 2)
        } else {
            None
        };
        let origin_px_for_labels = viewport_width * 0.5 + tape_x;
        let total_ticks_for_labels = ((max - min) / step).round().max(0.0) as i64;
        let label_index_min = (((-origin_px_for_labels - 40.0) / tick_spacing.max(1.0)).floor()
            as i64)
            .clamp(0, total_ticks_for_labels);
        let label_index_max =
            (((viewport_width - origin_px_for_labels + 40.0) / tick_spacing.max(1.0)).ceil()
                as i64)
                .clamp(0, total_ticks_for_labels);
        let mut major_label_els: Vec<gpui_kit::AnyElement> = Vec::new();
        for i in label_index_min..=label_index_max {
            if i % major_every != 0 {
                continue;
            }
            let x_rel = origin_px_for_labels + i as f32 * tick_spacing;
            if x_rel < -24.0 || x_rel > viewport_width + 24.0 {
                continue;
            }
            let value = ruler_snap(min + i as f32 * step, min, max, step, decimals);
            let text = SharedString::from(format_value(f64::from(value)));
            major_label_els.push(
                div()
                    .absolute()
                    .top(px(36.0))
                    .left(px(x_rel - 24.0))
                    .w(px(48.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(text)
                    .into_any_element(),
            );
        }

        // ── Drag plumbing ─────────────────────────────────────────────────────────────────────
        let st_down = internal.clone();
        let focus_down = snap_state.focus_handle.clone();
        let per_unit_down = per_unit;

        let viewport = div()
            .id(ElementId::NamedChild(
                self.id.clone().into(),
                "viewport".into(),
            ))
            .test_support()
            .role(Role::Slider)
            .aria_label(self.label.clone())
            .aria_value(format!(
                "{}{}",
                format_value(f64::from(current)),
                self.unit
                    .as_ref()
                    .map(|u| format!(" {u}"))
                    .unwrap_or_default()
            ))
            .track_focus(&focus_down)
            .relative()
            .w_full()
            .h(px(72.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .overflow_hidden()
            .when(is_disabled, |this| this.opacity(0.5))
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    if is_disabled {
                        return;
                    }
                    let now_d = motion_now(cx);
                    // Grabbing a coasting tape catches it where it is.
                    st_down.update(cx, |s, _| {
                        s.motion = RulerMotion::Dragging;
                        s.drag_start_px = f32::from(event.position.x);
                        s.drag_from_value = s.displayed_pos;
                        s.moved = false;
                        s.wheel_settle_at = None;
                        s.tracker = DragTracker::new(0.0);
                        s.tracker.begin(s.displayed_pos, 0.0, s.displayed_pos, now_d);
                    });
                    window.focus(&focus_down, cx);
                    window.refresh();
                },
            )
            .on_scroll({
                let st_wheel = internal.clone();
                let is_ctrl_w = is_controlled;
                let ch_w = on_change.clone();
                move |event: &ScrollEvent, window, cx| {
                    if is_disabled {
                        return;
                    }
                    let delta = event.delta.pixel_delta(px(20.0));
                    let mut dx = f32::from(delta.x);
                    if dx.abs() <= f32::EPSILON && event.modifiers.shift {
                        dx = f32::from(delta.y);
                    }
                    if dx.abs() <= f32::EPSILON {
                        return;
                    }
                    cx.stop_propagation();
                    let now_w = motion_now(cx);
                    let cur_pos = st_wheel.read(cx).displayed_pos;
                    let next = (cur_pos + dx / per_unit_down).clamp(min, max);
                    let tick = ruler_snap(next, min, max, step, decimals);
                    st_wheel.update(cx, |s, _| {
                        s.pos = next;
                        s.displayed_pos = next;
                        s.wheel_settle_at = Some(now_w + RULER_WHEEL_SETTLE_SECS);
                        if !is_ctrl_w {
                            s.uncontrolled = tick;
                        }
                    });
                    if let Some(handler) = &ch_w {
                        handler(&tick, window, cx);
                    }
                    window.refresh();
                }
            })
            .on_key_down({
                let st_key = internal.clone();
                let is_ctrl_k = is_controlled;
                let ch_k = on_change.clone();
                let cm_k = on_commit.clone();
                move |event: &KeyDownEvent, window, cx| {
                    if is_disabled {
                        return;
                    }
                    let now_v = st_key.read(cx).uncontrolled;
                    let key = event.keystroke.key.as_str();
                    let shift = event.keystroke.modifiers.shift;
                    let wanted: f32 = match key {
                        "right" | "arrowright" | "up" | "arrowup" => {
                            now_v + if shift { large } else { step }
                        }
                        "left" | "arrowleft" | "down" | "arrowdown" => {
                            now_v - if shift { large } else { step }
                        }
                        "pageup" => now_v + large,
                        "pagedown" => now_v - large,
                        "home" => min,
                        "end" => max,
                        _ => return,
                    };
                    let next = ruler_snap(wanted, min, max, step, decimals);
                    if (next - now_v).abs() <= f32::EPSILON {
                        return;
                    }
                    st_key.update(cx, |s, _| {
                        s.motion = RulerMotion::Idle;
                        s.wheel_settle_at = None;
                        if !is_ctrl_k {
                            s.uncontrolled = next;
                        }
                        s.pos = s.displayed_pos;
                    });
                    if let Some(handler) = &ch_k {
                        handler(&next, window, cx);
                    }
                    if let Some(handler) = &cm_k {
                        handler(&next, window, cx);
                    }
                    window.refresh();
                }
            })
            // ── Tape (ticks + major labels) drawn under the fixed needle ──────────────────────
            .child(
                canvas(
                    {
                        let vp_ref = snap_state.viewport_bounds.clone();
                        move |rect, _, _| {
                            *vp_ref.borrow_mut() = Some(rect);
                        }
                    },
                    move |rect, _, window, _| {
                        let tick_minor = oklab_mix(colors.foreground, colors.surface, 0.20);
                        let tick_half = oklab_mix(colors.foreground, colors.surface, 0.28);
                        let tick_major = oklab_mix(colors.foreground, colors.surface, 0.52);
                        let w = f32::from(rect.size.width);
                        let h = f32::from(rect.size.height);
                        if w <= 1.0 || h <= 1.0 || step <= 0.0 || tick_spacing <= 0.0 {
                            return;
                        }
                        // `tape_x` is already in pixels (`-((pos - min) * per_unit)`).
                        let origin_px = w * 0.5 + tape_x;
                        let spacing_px = tick_spacing;
                        let total_ticks = ((max - min) / step).round().max(0.0) as i64;
                        let tick_index_min = (((-origin_px - 20.0) / spacing_px).floor() as i64)
                            .clamp(0, total_ticks);
                        let tick_index_max = (((w - origin_px + 20.0) / spacing_px).ceil() as i64)
                            .clamp(0, total_ticks);
                        for i in tick_index_min..=tick_index_max {
                            let is_major = i % major_every == 0;
                            let is_half =
                                !is_major && half_every.is_some_and(|half| half > 0 && i % half == 0);
                            let x_rel = origin_px + i as f32 * spacing_px;
                            if x_rel < -4.0 || x_rel > w + 4.0 {
                                continue;
                            }
                            let x = rect.origin.x + px(x_rel);
                            let (tick_h, tick_w, color) = if is_major {
                                (28.0, 1.0, tick_major)
                            } else if is_half {
                                (20.0, 1.0, tick_half)
                            } else {
                                (12.0, 1.0, tick_minor)
                            };
                            window.paint_quad(quad(
                                Bounds {
                                    origin: gpui_kit::point(
                                        x - px(tick_w * 0.5),
                                        rect.origin.y,
                                    ),
                                    size: gpui_kit::size(px(tick_w), px(tick_h)),
                                },
                                Corners::all(px(0.5)),
                                color,
                                gpui_kit::Edges::default(),
                                Hsla::transparent_black(),
                                gpui_kit::BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .children(major_label_els)
            .child(
                canvas(|_, _, _| {}, {
                    let st_paint = internal.clone();
                    let vp_ref = snap_state.viewport_bounds.clone();
                    let is_ctrl_p = is_controlled;
                    let ch_p = on_change.clone();
                    let cm_p = on_commit.clone();
                    move |_, _, window, cx| {
                        let _ = &vp_ref;
                        // Pointer capture while dragging.
                        if matches!(st_paint.read(cx).motion, RulerMotion::Dragging) && !is_disabled
                        {
                            let st_move = st_paint.clone();
                            let ch_m = ch_p.clone();
                            let per_unit_m = per_unit;
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    if !phase.bubble()
                                        || !matches!(st_move.read(cx).motion, RulerMotion::Dragging)
                                    {
                                        return;
                                    }
                                    let now_m = motion_now(cx);
                                    let dx = f32::from(event.position.x)
                                        - st_move.read(cx).drag_start_px;
                                    let moved =
                                        st_move.read(cx).moved || dx.abs() >= RULER_TAP_SLOP_PX;
                                    let from = st_move.read(cx).drag_from_value;
                                    let raw = from - dx / per_unit_m;
                                    let edge = raw.clamp(min, max);
                                    let placed = if reduced {
                                        edge
                                    } else {
                                        edge + rubber_band_signed(
                                            (raw - edge) * per_unit_m,
                                            RULER_STRETCH_PX,
                                        ) / per_unit_m
                                    };
                                    let tick = ruler_snap(edge, min, max, step, decimals);
                                    let prev_tick = st_move.read(cx).uncontrolled;
                                    st_move.update(cx, |s, _| {
                                        s.moved = moved;
                                        s.pos = placed;
                                        s.displayed_pos = placed;
                                        s.tracker.update_x(placed, 0.0, now_m, false);
                                        if !is_ctrl_p && moved {
                                            s.uncontrolled = tick;
                                        }
                                    });
                                    if moved
                                        && (tick - prev_tick).abs() > f32::EPSILON
                                        && let Some(handler) = &ch_m
                                    {
                                        handler(&tick, window, cx);
                                    }
                                    window.refresh();
                                },
                            );
                            let st_up = st_paint.clone();
                            let cm_u = cm_p.clone();
                            let is_ctrl_u = is_controlled;
                            let per_unit_u = per_unit;
                            let ch_u = ch_p.clone();
                            window.on_mouse_event(
                                move |event: &MouseUpEvent, phase, window, cx| {
                                    if !phase.bubble()
                                        || event.button != MouseButton::Left
                                        || !matches!(st_up.read(cx).motion, RulerMotion::Dragging)
                                    {
                                        return;
                                    }
                                    let now_u = motion_now(cx);
                                    let was_moved = st_up.read(cx).moved;
                                    if !was_moved {
                                        // A tap glides the tape so the tapped tick comes to
                                        // the needle.
                                        let Some(vp) = *st_up.read(cx).viewport_bounds.borrow()
                                        else {
                                            return;
                                        };
                                        let tap_offset = (f32::from(event.position.x)
                                            - (f32::from(vp.origin.x)
                                                + f32::from(vp.size.width) / 2.0))
                                            / per_unit_u;
                                        let next = ruler_snap(
                                            st_up.read(cx).displayed_pos + tap_offset,
                                            min,
                                            max,
                                            step,
                                            decimals,
                                        );
                                        st_up.update(cx, |s, _| {
                                            s.motion = RulerMotion::Idle;
                                            if !is_ctrl_u {
                                                s.uncontrolled = next;
                                            }
                                        });
                                        if let Some(handler) = &ch_u {
                                            handler(&next, window, cx);
                                        }
                                        if let Some(handler) = &cm_u {
                                            handler(&next, window, cx);
                                        }
                                        window.refresh();
                                        return;
                                    }
                                    let velocity = st_up.read(cx).tracker.release_velocity(now_u);
                                    let release = st_up.read(cx).pos;
                                    if reduced {
                                        let next = ruler_snap(release, min, max, step, decimals);
                                        st_up.update(cx, |s, _| {
                                            s.motion = RulerMotion::Idle;
                                            s.pos = next;
                                            s.displayed_pos = next;
                                            if !is_ctrl_u {
                                                s.uncontrolled = next;
                                            }
                                        });
                                        if let Some(handler) = &ch_u {
                                            handler(&next, window, cx);
                                        }
                                        if let Some(handler) = &cm_u {
                                            handler(&next, window, cx);
                                        }
                                        window.refresh();
                                        return;
                                    }
                                    let clamped = release.clamp(min, max);
                                    if (release - clamped).abs() > f32::EPSILON {
                                        // Past an end the band pulls the tape home with the
                                        // speed it was thrown at.
                                        let next = ruler_snap(clamped, min, max, step, decimals);
                                        let solver = InertiaSolver::new(
                                            f64::from(release),
                                            f64::from(velocity),
                                            InertiaConfig {
                                                power: RULER_POWER,
                                                time_constant_ms: RULER_TIME_CONSTANT_MS,
                                                bounce_stiffness: 420.0,
                                                bounce_damping: 36.0,
                                                min: Some(f64::from(min)),
                                                max: Some(f64::from(max)),
                                                rest_delta: f64::from(step / 200.0),
                                            },
                                        );
                                        st_up.update(cx, |s, _| {
                                            s.motion = RulerMotion::Coasting(solver, now_u);
                                            if !is_ctrl_u {
                                                s.uncontrolled = next;
                                            }
                                        });
                                        if let Some(handler) = &ch_u {
                                            handler(&next, window, cx);
                                        }
                                        window.refresh();
                                        return;
                                    }
                                    // Coast with Momentum inertia onto a tick.
                                    let solver = InertiaSolver::new(
                                        f64::from(release),
                                        f64::from(velocity),
                                        InertiaConfig {
                                            power: RULER_POWER,
                                            time_constant_ms: RULER_TIME_CONSTANT_MS,
                                            bounce_stiffness: 420.0,
                                            bounce_damping: 36.0,
                                            min: Some(f64::from(min)),
                                            max: Some(f64::from(max)),
                                            rest_delta: f64::from(step / 200.0),
                                        },
                                    );
                                    st_up.update(cx, |s, _| {
                                        s.motion = RulerMotion::Coasting(solver, now_u);
                                    });
                                    window.refresh();
                                },
                            );
                        }
                    }
                })
                .absolute()
                .inset_0(),
            )
            // ── Fixed needle ───────────────────────────────────────────────────────────────────
            .child(
                div()
                    .absolute()
                    .left(px(viewport_width / 2.0 - 1.0))
                    .top_0()
                    .h(px(36.0))
                    .w(px(2.0))
                    .rounded_full()
                    .bg(colors.accent),
            );

        // ── Header: label + rolling readout ───────────────────────────────────────────────────
        let font_px = f32::from(Typography::TEXT_2XL);
        let readout_text = format_value(f64::from(current));
        let readout = render_rolling_number(
            &self.id,
            &RollingNumber {
                where_key: "ruler-readout".into(),
            },
            f64::from(current),
            &readout_text,
            font_px,
            colors.foreground,
            reduced,
            window,
            cx,
        );

        div()
            .id(self.id)
            .test_support()
            .when_some(self.width, |this, w| this.w(w))
            .when(self.width.is_none(), |this| this.w_full())
            .flex()
            .flex_col()
            .gap(Spacing::S2)
            .when(is_disabled, |this| this.opacity(0.5))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_baseline()
                    .justify_between()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .font_medium()
                            .text_color(colors.text_secondary)
                            .child(self.label.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_baseline()
                            .gap(px(4.0))
                            .child(readout)
                            .when_some(self.unit.clone(), |this, unit| {
                                this.child(
                                    div()
                                        .text_size(Typography::TEXT_SM)
                                        .font_medium()
                                        .text_color(colors.text_muted)
                                        .child(unit),
                                )
                            }),
                    ),
            )
            .child(viewport)
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[test]
    fn ruler_snap_lands_on_ticks_within_bounds() {
        assert!((ruler_snap(52.4, 0.0, 100.0, 1.0, 0) - 52.0).abs() < 1e-4);
        assert!((ruler_snap(2.34, 0.0, 10.0, 0.5, 1) - 2.5).abs() < 1e-4);
        assert!((ruler_snap(-5.0, 0.0, 100.0, 1.0, 0) - 0.0).abs() < 1e-4);
        assert!((ruler_snap(150.0, 0.0, 100.0, 1.0, 0) - 100.0).abs() < 1e-4);
    }

    #[test]
    fn ruler_format_default_groups_and_decimates() {
        assert_eq!(ruler_format_default(1234.5, 1), "1,234.5");
        assert_eq!(ruler_format_default(0.25, 2), "0.25");
    }

    #[test]
    fn ruler_constants_match_upstream() {
        assert!((RULER_STRETCH_PX - 44.0).abs() < 1e-5);
        assert!((RULER_TAP_SLOP_PX - 4.0).abs() < 1e-5);
        assert!((RULER_POWER - 0.42).abs() < 1e-5);
        assert!((RULER_TIME_CONSTANT_MS - 260.0).abs() < 1e-5);
    }

    struct RulerHost {
        value: f32,
        events: Rc<RefCell<Vec<String>>>,
        commits: Rc<RefCell<Vec<String>>>,
        disabled: bool,
    }

    impl Render for RulerHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            let commits = self.commits.clone();
            div().w(px(480.0)).p(px(16.0)).child(
                RulerSlider::new("ruler-test", "Height")
                    .min(0.0)
                    .max(200.0)
                    .step(1.0)
                    .major_every(10)
                    .unit("cm")
                    .value(self.value)
                    .disabled(self.disabled)
                    .on_value_change(cx.listener({
                        let events = events.clone();
                        move |this, v: &f32, _, cx| {
                            events.borrow_mut().push(format!("{v}"));
                            this.value = *v;
                            cx.notify();
                        }
                    }))
                    .on_value_commit(cx.listener({
                        let commits = commits.clone();
                        move |this, v: &f32, _, cx| {
                            commits.borrow_mut().push(format!("{v}"));
                            this.value = *v;
                            cx.notify();
                        }
                    })),
            )
        }
    }

    fn ruler_element(name: &str) -> ElementId {
        ElementId::NamedChild(ElementId::Name("ruler-test".into()).into(), name.into())
    }

    #[gpui_kit::test]
    fn ruler_keyboard_steps_and_commits(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let host = RulerHost {
            value: 100.0,
            events: Rc::new(RefCell::new(Vec::new())),
            commits: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let commits = host.commits.clone();
        let (view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            let vp = window.find(ruler_element("viewport"));
            assert_eq!(vp.role(), Some(Role::Slider));

            // Focus the tape; ArrowRight steps one tick.
            window.click(ruler_element("viewport"), cx);
            window.press("right", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("101"));
        assert_eq!(commits.borrow().last().map(String::as_str), Some("101"));

        cx.update(|window, cx| {
            // Shift+Right moves one labelled tick (10).
            window.press("shift-right", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("111"));

        cx.update(|window, cx| {
            // Home goes to the end.
            window.press("home", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("0"));

        // Disabled swallows keys.
        view.update(cx, |host, cx| {
            host.disabled = true;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.press("right", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("0"));
    }

    #[gpui_kit::test]
    fn ruler_reduced_motion_steps_instantly(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });

        let host = RulerHost {
            value: 50.0,
            events: Rc::new(RefCell::new(Vec::new())),
            commits: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let (_view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(ruler_element("viewport"), cx);
            window.press("up", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("51"));
    }
}
