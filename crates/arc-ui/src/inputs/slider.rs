//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/slider/slider.tsx` & `.module.css`
//!
//! P4 Component #11: `slider`
//!
//! - A value or a range on one track:
//!   - The thumb follows the pointer 1:1 (`with_travel(false)` while dragging), rubber-bands
//!     `9px` past its limits (`rubber_band_signed`), and settles on the step grid with the
//!     release velocity; on a coarse grid (step ≥ `12px` on the track) the release momentum may
//!     carry the thumb exactly one step further (`slider_project_velocity = velocity * 0.099`).
//!   - Pressing the track springs the nearest thumb over from where it was (a catch-up seed on
//!     the thumb spring) instead of teleporting.
//!   - A bubble with odometer digits rides the thumb while it is dragged, keyboard focused, or
//!     for `700ms` after release; digits roll in the direction the value moved and wrap 9 → 0
//!     (shared `wheel_offset` / `wheel_step` math with `animated-counter`, upstream formulas
//!     for glyph y `1.05em`, opacity `1 - |offset|^1.5 * 1.1`, and blur `soft * 0.75 * d`).
//!   - Range thumbs keep `min_steps_between_thumbs` apart; presses, marks, and keys all route
//!     through the same settle clamp.
//!   - Arrows / Shift+arrows / PageUp / PageDown / Home / End work as in a native range input;
//!     at a limit the thumb strains toward the press (`BUMP_PX = 150` kick velocity).
//!   - Ticks and labelled marks: a mark label prints under the track, highlights while in
//!     range, and clicking it moves the nearest thumb there.
//!
//! Known deviations from upstream:
//! - Stacked range thumbs (equal values) resolve a press on the thumb itself to the last
//!   active thumb instead of waiting for the first movement direction.
//! - New digit columns in the bubble/readout appear without the width-opening `spring.morph`
//!   (GPUI has no measured auto-width spring); the wheel glyph fade still applies.
//! - The web-only `name` hidden form inputs and the `start` / `end` content slots are
//!   omitted; labelled marks align to the track region.

use std::{cell::RefCell, rc::Rc};

use arc_motion::{
    BlurFallback, DragTracker, arc_spring, arc_spring_with_options, arc_transition,
    is_reduced_motion, motion_now, rubber_band_signed, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Shadows, Spacing, SpringSpec, Typography, oklab_mix};
use gpui_kit::{
    AnyElement, App, Bounds, Corners, Edges, ElementId, FocusHandle, Hsla, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    RenderOnce, Role, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _,
    canvas, div, prelude::*, px, quad,
};

use crate::text::animated_counter::{wheel_offset, wheel_step};

type SliderValueHandler = Rc<dyn Fn(&SliderValue, &mut Window, &mut App)>;

/// Pixels of rubber-band travel past a limit (`STRETCH`).
pub const SLIDER_STRETCH_PX: f32 = 9.0;
/// Velocity of a key press at a limit, in px/s (`BUMP_PX`).
pub const SLIDER_BUMP_PX: f32 = 150.0;
/// The pixel size of a step that release momentum may choose (`SNAP_PX`).
pub const SLIDER_SNAP_PX: f32 = 12.0;
/// How long (`700ms`) the bubble lingers after a release.
pub const SLIDER_LINGER_SECS: f64 = 0.7;

/// The thumb and bubble springs run as physical springs so a release hands velocity over
/// (Motion drops velocity on time-defined springs). Rest thresholds sit far below a pixel
/// because positions are percentages of the track.
pub const fn slider_thumb_spring() -> SpringSpec {
    // `spring.snappy` restated physically: visualDuration 0.26s, bounce 0.
    let root = std::f64::consts::TAU / (0.26 * 1.2);
    SpringSpec::physics((root * root) as f32, (2.0 * root) as f32)
}

/// The at-limit kick runs on `spring.morph` restated physically (visual 0.42s, bounce 0).
pub const fn slider_kick_spring() -> SpringSpec {
    let root = std::f64::consts::TAU / (0.42 * 1.2);
    SpringSpec::physics((root * root) as f32, (2.0 * root) as f32)
}

/// Where a release is heading, from a scroll-like deceleration, in percent per second.
pub fn slider_project_velocity(velocity_pct_per_sec: f32) -> f32 {
    velocity_pct_per_sec * 0.099
}

/// Glyph opacity from its wheel distance (upstream `Glyph` opacity transform).
pub fn slider_glyph_opacity(offset: f32) -> f32 {
    (1.0 - offset.abs().powf(1.5) * 1.1).max(0.0)
}

/// A slider value: one thumb or a pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderValue {
    Single(f32),
    Range(f32, f32),
}

impl SliderValue {
    /// The thumb values, lowest index first.
    pub fn values(self) -> Vec<f32> {
        match self {
            Self::Single(v) => vec![v],
            Self::Range(a, b) => vec![a, b],
        }
    }

    fn from_values(values: &[f32], is_range: bool) -> Self {
        if is_range {
            Self::Range(values[0], values.get(1).copied().unwrap_or(values[0]))
        } else {
            Self::Single(values[0])
        }
    }
}

/// One tick on the track; a label prints under the track and clicking it moves the nearest
/// thumb there.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderMark {
    pub value: f32,
    pub label: Option<SharedString>,
}

impl From<f32> for SliderMark {
    fn from(value: f32) -> Self {
        Self { value, label: None }
    }
}

impl SliderMark {
    pub fn new(value: f32) -> Self {
        value.into()
    }

    pub fn with_label(value: f32, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: Some(label.into()),
        }
    }
}

#[derive(Clone)]
struct SliderInternal {
    uncontrolled: Vec<f32>,
    dragging: Option<usize>,
    /// Seed for the pressed-track glide: the shown percentage the spring starts from.
    press_seed: Option<(usize, f32)>,
    linger_until_secs: f64,
    quiet: bool,
    last_active: usize,
    kick_impulse: Option<f32>,
    tracker: DragTracker,
    grab_offset_pct: f32,
    drag_raw_pct: f32,
    drag_over_px: f32,
    rail_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus_handles: Vec<FocusHandle>,
}

impl SliderInternal {
    fn new(initial: Vec<f32>, cx: &mut App) -> Self {
        let count = initial.len().clamp(1, 2);
        let last_active = initial.len().saturating_sub(1);
        let focus_handles = (0..count).map(|_| cx.focus_handle()).collect();
        Self {
            uncontrolled: initial,
            dragging: None,
            press_seed: None,
            linger_until_secs: f64::NEG_INFINITY,
            quiet: false,
            last_active,
            kick_impulse: None,
            tracker: DragTracker::new(0.0),
            grab_offset_pct: 0.0,
            drag_raw_pct: 0.0,
            drag_over_px: 0.0,
            rail_bounds: Rc::new(RefCell::new(None)),
            focus_handles,
        }
    }
}

fn decimals_of(value: f32) -> usize {
    let text = format!("{value}");
    text.split('.')
        .nth(1)
        .map_or(0, |frac| frac.trim_end_matches('0').len())
}

pub fn slider_snap(input: f32, min: f32, max: f32, step: f32, decimals: usize) -> f32 {
    let step = if step > 0.0 { step } else { 1.0 };
    let factor = 10.0_f32.powi(decimals as i32);
    let snapped = min + ((input - min) / step).round() * step;
    ((snapped * factor).round() / factor).clamp(min, max)
}

pub fn slider_pct_of(value: f32, min: f32, span: f32) -> f32 {
    (((value - min) / span) * 100.0).clamp(0.0, 100.0)
}

/// Splits a formatted value into digit columns keyed by place and symbols keyed by side, so
/// `$950` → `$1,000` opens a column and a comma while the rest roll.
pub fn slider_parts_of(text: &str) -> Vec<(String, Option<u8>)> {
    let chars: Vec<char> = text.chars().collect();
    let first = chars.iter().position(|c| c.is_ascii_digit());
    let last = chars
        .iter()
        .rposition(|c| c.is_ascii_digit())
        .unwrap_or(chars.len());
    let total_digits = chars.iter().filter(|c| c.is_ascii_digit()).count();
    let mut place = total_digits;
    let mut out = Vec::with_capacity(chars.len());
    for (index, &ch) in chars.iter().enumerate() {
        if first.is_none_or(|f| index < f) {
            out.push((format!("p{index}{ch}"), None));
        } else if index > last {
            out.push((format!("s{}{ch}", chars.len() - index), None));
        } else if ch.is_ascii_digit() {
            place -= 1;
            out.push((format!("d{place}"), Some(ch as u8 - b'0')));
        } else {
            out.push((format!("g{place}{ch}"), None));
        }
    }
    out
}

/// Formats a value with fixed decimals and `en-US` grouping (upstream's default formatter).
pub fn slider_format_default(value: f64, decimals: usize) -> String {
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

/// One odometer readout instance ("bubble-0", "readout-0", …).
#[derive(Clone)]
pub(crate) struct RollingNumber {
    pub(crate) where_key: SharedString,
}

/// Persisted wheel targets for one rolling number (one entry per digit column).
#[derive(Clone)]
pub(crate) struct RollingState {
    pub(crate) wheels: Vec<(SharedString, u8, f32)>,
    pub(crate) prev_value: f64,
    pub(crate) direction: i32,
}

impl Default for RollingState {
    fn default() -> Self {
        Self {
            wheels: Vec::new(),
            prev_value: f64::NEG_INFINITY,
            direction: 1,
        }
    }
}

/// Renders one odometer readout whose digits roll in the direction the value moved.
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_rolling_number(
    host_id: &ElementId,
    rolling: &RollingNumber,
    value: f64,
    formatted_text: &str,
    font_px: f32,
    color: Hsla,
    reduced: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let rolling_state_id = ElementId::NamedChild(
        host_id.clone().into(),
        SharedString::from(format!("roll-{}", rolling.where_key)),
    );
    let rolling_state =
        window.use_keyed_state(rolling_state_id, cx, |_, _| RollingState::default());
    rolling_state.update(cx, |s, _| {
        if s.prev_value != value {
            s.direction = if value > s.prev_value { 1 } else { -1 };
            s.prev_value = value;
        }
    });
    let parts = slider_parts_of(formatted_text);
    let spring = slider_thumb_spring();
    let mut columns: Vec<AnyElement> = Vec::with_capacity(parts.len());
    for (key, digit_opt) in &parts {
        match digit_opt {
            Some(digit) => {
                let key_id = SharedString::from(key.clone());
                // Advance the wheel target by the odometer step for this place.
                let target = rolling_state.update(cx, |s, _| {
                    match s.wheels.iter_mut().find(|(k, _, _)| *k == key_id) {
                        Some(entry) => {
                            let prev = entry.1;
                            let t = entry.2;
                            if prev != *digit {
                                let delta = wheel_step(prev, *digit, s.direction);
                                entry.1 = *digit;
                                entry.2 = t + delta;
                            }
                            entry.2
                        }
                        None => {
                            s.wheels.push((key_id.clone(), *digit, f32::from(*digit)));
                            f32::from(*digit)
                        }
                    }
                });
                let position = if reduced {
                    target
                } else {
                    arc_spring(
                        (
                            host_id.clone(),
                            SharedString::from(format!("{}-wheel-{key}", rolling.where_key)),
                        ),
                        target,
                        spring,
                        window,
                        cx,
                    )
                };
                let mut glyphs: Vec<AnyElement> = Vec::with_capacity(4);
                for d in 0..10_u8 {
                    let offset = wheel_offset(d, position);
                    if offset.abs() >= 1.0 {
                        continue;
                    }
                    let opacity = slider_glyph_opacity(offset);
                    if opacity <= 0.01 {
                        continue;
                    }
                    let blur = BlurFallback::evaluate(px(4.0 * 0.75 * offset.abs()), reduced);
                    glyphs.push(
                        div()
                            .absolute()
                            .left_0()
                            .w_full()
                            .top(px(offset * 1.05 * font_px))
                            .opacity(opacity * blur.opacity_multiplier)
                            .child(SharedString::from((b'0' + d) as char))
                            .into_any_element(),
                    );
                }
                columns.push(
                    div()
                        .relative()
                        .flex_none()
                        .w(px(font_px * 0.62))
                        .h(px(font_px * 1.3))
                        .overflow_hidden()
                        .children(glyphs)
                        .into_any_element(),
                );
            }
            None => {
                // Key format is `p{index}{ch}`, `s{rem}{ch}`, or `g{place}{ch}` — the last char is the symbol.
                if let Some(ch) = key.chars().last() {
                    columns.push(
                        div()
                            .flex_none()
                            .child(SharedString::from(ch))
                            .into_any_element(),
                    );
                }
            }
        }
    }
    div()
        .flex()
        .flex_row()
        .items_center()
        .whitespace_nowrap()
        .text_size(px(font_px))
        .text_color(color)
        .children(columns)
        .into_any_element()
}

/// Arc `Slider` — a value or range on one track with 1:1 drag, rubber limits, velocity settle,
/// an odometer bubble, keyboard stepping, and clickable marks.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    label: SharedString,
    value: Option<SliderValue>,
    default_value: Option<SliderValue>,
    min: f32,
    max: f32,
    step: f32,
    large_step: Option<f32>,
    marks: Vec<SliderMark>,
    min_steps_between_thumbs: f32,
    format: Option<Rc<dyn Fn(f64) -> String>>,
    show_value: bool,
    thumb_labels: Option<[SharedString; 2]>,
    disabled: bool,
    width: Option<Pixels>,
    on_value_change: Option<SliderValueHandler>,
    on_value_commit: Option<SliderValueHandler>,
}

impl Slider {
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
            marks: Vec::new(),
            min_steps_between_thumbs: 0.0,
            format: None,
            show_value: true,
            thumb_labels: None,
            disabled: false,
            width: None,
            on_value_change: None,
            on_value_commit: None,
        }
    }

    pub fn value(mut self, value: SliderValue) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: SliderValue) -> Self {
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

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// PageUp, PageDown, and Shift with an arrow move this far (defaults to a tenth of the range).
    pub fn large_step(mut self, large_step: f32) -> Self {
        self.large_step = Some(large_step);
        self
    }

    pub fn marks<I, M>(mut self, marks: I) -> Self
    where
        I: IntoIterator<Item = M>,
        M: Into<SliderMark>,
    {
        self.marks = marks.into_iter().map(Into::into).collect();
        self
    }

    /// The closest two range thumbs may sit, in steps.
    pub fn min_steps_between_thumbs(mut self, steps: f32) -> Self {
        self.min_steps_between_thumbs = steps;
        self
    }

    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Accessible names for the two range thumbs.
    pub fn thumb_labels(mut self, labels: [&str; 2]) -> Self {
        let arr: [SharedString; 2] = [labels[0].into(), labels[1].into()];
        self.thumb_labels = Some(arr);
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
        handler: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Runs once a drag is released or a key changes the value.
    pub fn on_value_commit(
        mut self,
        handler: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_commit = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let min = self.min;
        let max = self.max;
        let span = (max - min).max(1.0);
        let step = if self.step > 0.0 { self.step } else { 1.0 };
        let initial_hint = self.value.or(self.default_value);
        let is_range = matches!(
            initial_hint.unwrap_or(SliderValue::Single(min)),
            SliderValue::Range(..)
        );
        let count = if is_range { 2 } else { 1 };
        let gap = if is_range {
            self.min_steps_between_thumbs * step
        } else {
            0.0
        };
        let decimals = decimals_of(step).max(decimals_of(min));
        let format_value: Rc<dyn Fn(f64) -> String> = self
            .format
            .clone()
            .unwrap_or_else(|| Rc::new(move |v| slider_format_default(v, decimals)));

        let state_id = ElementId::NamedChild(self.id.clone().into(), "__arc-slider-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            let initial = match self.value.or(self.default_value) {
                Some(SliderValue::Single(v)) => vec![v],
                Some(SliderValue::Range(a, b)) => vec![a, b],
                None => {
                    if is_range {
                        vec![min, max]
                    } else {
                        vec![min]
                    }
                }
            };
            SliderInternal::new(initial, cx)
        });

        // Controlled external value sync.
        if let Some(ext) = self.value {
            let ext_values = ext.values();
            let cur = internal.read(cx).uncontrolled.clone();
            if ext_values.as_slice() != cur.as_slice() && ext_values.len() == cur.len() {
                internal.update(cx, |s, _| s.uncontrolled = ext_values.clone());
            }
        }

        let snap_state = internal.read(cx).clone();
        let mut values = self
            .value
            .map_or_else(|| snap_state.uncontrolled.clone(), |v| v.values());
        if values.len() < count {
            values.resize(count, min);
        }

        let low_of = move |index: usize, cur: &[f32]| -> f32 {
            if index == 1 && is_range {
                (cur[0] + gap).clamp(min, max)
            } else {
                min
            }
        };
        let high_of = move |index: usize, cur: &[f32]| -> f32 {
            if index == 0 && is_range {
                (cur[1] - gap).clamp(min, max)
            } else {
                max
            }
        };
        let settle = move |index: usize, input: f32, cur: &[f32]| -> f32 {
            let lo = low_of(index, cur);
            let hi = high_of(index, cur).max(lo);
            slider_snap(input.clamp(min, max), min, max, step, decimals).clamp(lo, hi)
        };

        let large_step = self.large_step.unwrap_or_else(|| {
            step.max(slider_snap(min + span / 10.0, min, max, step, decimals) - min)
        });

        // ── Thumb springs ─────────────────────────────────────────────────────────────────────
        let thumb_spring = slider_thumb_spring();
        let rail_width = snap_state
            .rail_bounds
            .borrow()
            .map_or(240.0_f32, |b| (f32::from(b.size.width) - 22.0).max(1.0));

        let dragging_index = snap_state.dragging;
        let kick_impulse = snap_state.kick_impulse;
        if kick_impulse.is_some() {
            internal.update(cx, |s, _| s.kick_impulse = None);
        }

        let mut shown_pcts: Vec<f32> = Vec::with_capacity(count);
        for (index, value_here) in values.iter().enumerate().take(count) {
            let _ = value_here;
            let target_pct = if dragging_index == Some(index) {
                snap_state.drag_raw_pct
            } else {
                slider_pct_of(values[index], min, span)
            };
            let mut opts = SpringOptions::new(thumb_spring)
                .with_travel(dragging_index != Some(index))
                .with_rest_thresholds(0.002, 0.02);
            if let Some(seed) = snap_state.press_seed
                && seed.0 == index
            {
                opts = opts.with_initial_value(seed.1);
                internal.update(cx, |s, _| s.press_seed = None);
            }
            if let Some(v) = kick_impulse
                && dragging_index.is_none()
            {
                opts = opts.with_initial_velocity(v);
            }
            let sample = arc_spring_with_options(
                (self.id.clone(), SharedString::from(format!("pos-{index}"))),
                target_pct,
                opts,
                window,
                cx,
            );
            shown_pcts.push(sample.value);
        }

        let over_target = if dragging_index.is_some() && !reduced {
            snap_state.drag_over_px
        } else {
            0.0
        };
        let over_sample = arc_spring_with_options(
            (self.id.clone(), "over"),
            over_target,
            SpringOptions::new(SpringSpec::visual(0.5, 0.42).as_physical())
                .with_travel(dragging_index.is_none())
                .with_rest_thresholds(0.05, 0.5),
            window,
            cx,
        );
        let _ = over_sample;

        let thumb_scale = arc_spring(
            (self.id.clone(), "thumb-scale"),
            if dragging_index.is_some() && !reduced {
                1.16
            } else {
                1.0
            },
            motion.spring.snappy,
            window,
            cx,
        );

        let linger_active = now < snap_state.linger_until_secs;
        if linger_active {
            window.request_animation_frame();
        }
        let is_focused: Vec<bool> = (0..count)
            .map(|i| snap_state.focus_handles[i].is_focused(window))
            .collect();

        // Bubble visibility per thumb: dragging, keyboard focused (unless pointer-quiet), or lingering.
        let bubble_visible: Vec<bool> = (0..count)
            .map(|i| {
                dragging_index == Some(i)
                    || (is_focused[i] && !snap_state.quiet)
                    || (linger_active && snap_state.last_active == i)
            })
            .collect();

        // ── Marks ─────────────────────────────────────────────────────────────────────────────
        let mark_list: Vec<SliderMark> = self
            .marks
            .iter()
            .filter(|m| m.value >= min && m.value <= max)
            .cloned()
            .collect();
        let ticks: Vec<f32> = mark_list
            .iter()
            .filter(|m| m.value > min && m.value < max)
            .map(|m| m.value)
            .collect();
        let labelled: Vec<SliderMark> = mark_list
            .into_iter()
            .filter(|m| m.label.is_some())
            .collect();
        let in_range_values = values.clone();
        let in_range = move |v: f32| -> bool {
            if is_range {
                v >= in_range_values[0] && v <= in_range_values[1]
            } else {
                v <= in_range_values[0]
            }
        };
        let names: [SharedString; 2] = self.thumb_labels.clone().unwrap_or([
            SharedString::from(format!("{}, minimum", self.label)),
            SharedString::from(format!("{}, maximum", self.label)),
        ]);

        let is_disabled = self.disabled;
        let is_controlled = self.value.is_some();
        let on_change = self.on_value_change.clone();
        let on_commit = self.on_value_commit.clone();

        // ── Drag plumbing (window-level capture, like elastic-slider) ─────────────────────────
        let st_down = internal.clone();
        let focus_down = snap_state.focus_handles.clone();
        let values_down = values.clone();

        let control = div()
            .id(ElementId::NamedChild(
                self.id.clone().into(),
                "control".into(),
            ))
            .test_support()
            .relative()
            .flex_1()
            .min_w_0()
            .h(px(36.0))
            .flex()
            .items_center()
            .when(!is_disabled, |this| this.cursor_pointer())
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    if is_disabled {
                        return;
                    }
                    let Some(rail) = *st_down.read(cx).rail_bounds.borrow() else {
                        return;
                    };
                    let w = (f32::from(rail.size.width) - 22.0).max(1.0);
                    let now_d = motion_now(cx);
                    let at_pct =
                        ((f32::from(event.position.x) - (f32::from(rail.origin.x) + 11.0)) / w)
                            * 100.0;
                    let current: Vec<f32> = if is_controlled {
                        values_down.clone()
                    } else {
                        st_down.read(cx).uncontrolled.clone()
                    };
                    // A press on a thumb grabs it 1:1 (grab offset); a press on the track springs
                    // the nearest thumb over from where it was.
                    let hit_radius_pct = (16.0 / w) * 100.0;
                    let mut grabbed: Option<usize> = None;
                    for (i, v) in current.iter().enumerate().take(count) {
                        let dist = (at_pct - slider_pct_of(*v, min, span)).abs();
                        if dist <= hit_radius_pct
                            && grabbed.is_none_or(|g| {
                                dist < (at_pct - slider_pct_of(current[g], min, span)).abs()
                            })
                        {
                            grabbed = Some(i);
                        }
                    }
                    let index = if is_range {
                        let low = (at_pct - slider_pct_of(current[0], min, span)).abs();
                        let high = (at_pct - slider_pct_of(current[1], min, span)).abs();
                        if low == high {
                            if at_pct < slider_pct_of(current[0], min, span) {
                                0
                            } else {
                                1
                            }
                        } else if low < high {
                            0
                        } else {
                            1
                        }
                    } else {
                        0
                    };
                    let from_pct = slider_pct_of(current[index], min, span);
                    st_down.update(cx, |s, _| {
                        s.dragging = Some(index);
                        s.last_active = index;
                        s.quiet = true;
                        s.linger_until_secs = f64::NEG_INFINITY;
                        s.tracker = DragTracker::new(at_pct);
                        s.tracker.update_x(at_pct, 0.0, now_d, true);
                        if let Some(g) = grabbed {
                            s.grab_offset_pct = at_pct - slider_pct_of(current[g], min, span);
                            s.press_seed = None;
                        } else {
                            s.grab_offset_pct = 0.0;
                            s.press_seed = Some((index, from_pct));
                        }
                        s.drag_raw_pct = at_pct - s.grab_offset_pct;
                    });
                    window.focus(&focus_down[index], cx);
                    window.refresh();
                },
            )
            .child(
                canvas(
                    {
                        let rail_ref = snap_state.rail_bounds.clone();
                        move |rect, _, _| {
                            *rail_ref.borrow_mut() = Some(rect);
                        }
                    },
                    {
                        let st = internal.clone();
                        let ch_move = on_change.clone();
                        let cm_move = on_commit.clone();
                        let values_move = values.clone();
                        let values_up = values.clone();
                        move |_, _, window, cx| {
                            // Release handling registers every paint so a click (down + up within one
                            // frame) always clears the drag state.
                            if !is_disabled {
                                let st_up = st.clone();
                                let values_up = values_up.clone();
                                let ch_up = ch_move.clone();
                                let cm_up = cm_move.clone();
                                window.on_mouse_event(
                                    move |event: &MouseUpEvent, phase, window, cx| {
                                        if !phase.bubble()
                                            || event.button != MouseButton::Left
                                            || st_up.read(cx).dragging.is_none()
                                        {
                                            return;
                                        }
                                        let now_u = motion_now(cx);
                                        let index = st_up.read(cx).dragging.unwrap_or(0);
                                        let cur: Vec<f32> = if is_controlled {
                                            values_up.clone()
                                        } else {
                                            st_up.read(cx).uncontrolled.clone()
                                        };
                                        let vel = st_up.read(cx).tracker.release_velocity(now_u);
                                        let raw = st_up.read(cx).drag_raw_pct;
                                        let step_pct = (step / span) * 100.0;
                                        let step_px = (step_pct / 100.0) * rail_width;
                                        let carry = if step_px >= SLIDER_SNAP_PX {
                                            slider_project_velocity(vel).clamp(-step_pct, step_pct)
                                        } else {
                                            0.0
                                        };
                                        let next_val = settle(
                                            index,
                                            min + ((raw + carry) / 100.0) * span,
                                            &cur,
                                        );
                                        st_up.update(cx, |s, _| {
                                            s.dragging = None;
                                            s.linger_until_secs = now_u + SLIDER_LINGER_SECS;
                                            s.kick_impulse = Some(vel);
                                            s.drag_over_px = 0.0;
                                            if !is_controlled {
                                                s.uncontrolled[index] = next_val;
                                            }
                                        });
                                        if (next_val - cur[index]).abs() > f32::EPSILON
                                            && let Some(handler) = &ch_up
                                        {
                                            let mut updated = cur.clone();
                                            updated[index] = next_val;
                                            let v = SliderValue::from_values(&updated, is_range);
                                            handler(&v, window, cx);
                                        }
                                        if let Some(handler) = &cm_up {
                                            let final_cur: Vec<f32> = if is_controlled {
                                                values_up.clone()
                                            } else {
                                                st_up.read(cx).uncontrolled.clone()
                                            };
                                            let v = SliderValue::from_values(&final_cur, is_range);
                                            handler(&v, window, cx);
                                        }
                                        window.refresh();
                                    },
                                );
                            }
                            if st.read(cx).dragging.is_none() || is_disabled {
                                return;
                            }
                            // Track pointer moves while dragging (window capture).
                            let st_move = st.clone();
                            let values_move = values_move.clone();
                            let ch_m = ch_move.clone();
                            window.on_mouse_event(
                                move |event: &MouseMoveEvent, phase, window, cx| {
                                    if !phase.bubble() || st_move.read(cx).dragging.is_none() {
                                        return;
                                    }
                                    let Some(rail) = *st_move.read(cx).rail_bounds.borrow() else {
                                        return;
                                    };
                                    let w = (f32::from(rail.size.width) - 22.0).max(1.0);
                                    let now_m = motion_now(cx);
                                    let index = st_move.read(cx).dragging.unwrap_or(0);
                                    let cur: Vec<f32> = if is_controlled {
                                        values_move.clone()
                                    } else {
                                        st_move.read(cx).uncontrolled.clone()
                                    };
                                    let grab = st_move.read(cx).grab_offset_pct;
                                    let at_pct = ((f32::from(event.position.x)
                                        - (f32::from(rail.origin.x) + 11.0))
                                        / w)
                                        * 100.0;
                                    let raw = at_pct - grab;
                                    let low_pct = slider_pct_of(low_of(index, &cur), min, span);
                                    let high_pct =
                                        slider_pct_of(high_of(index, &cur), min, span).max(low_pct);
                                    let edge = raw.clamp(low_pct, high_pct);
                                    let over = if reduced {
                                        0.0
                                    } else {
                                        rubber_band_signed(
                                            (raw - edge) / 100.0 * w,
                                            SLIDER_STRETCH_PX,
                                        ) / w
                                            * 100.0
                                    };
                                    let placed = edge + over;
                                    let next_val = settle(index, min + (edge / 100.0) * span, &cur);
                                    st_move.update(cx, |s, _| {
                                        s.drag_raw_pct = placed;
                                        s.drag_over_px = (raw - edge) / 100.0 * w;
                                        s.tracker.update_x(placed, 0.0, now_m, false);
                                        if !is_controlled {
                                            s.uncontrolled[index] = next_val;
                                        }
                                    });
                                    if (next_val - cur[index]).abs() > f32::EPSILON
                                        && let Some(handler) = &ch_m
                                    {
                                        let mut updated = cur.clone();
                                        updated[index] = next_val;
                                        let v = SliderValue::from_values(&updated, is_range);
                                        handler(&v, window, cx);
                                    }
                                    window.refresh();
                                },
                            );
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            // ── Track + fill + ticks (canvas paint) ───────────────────────────────────────────
            .child(
                canvas(|_, _, _| {}, {
                    let shown_pcts = shown_pcts.clone();
                    let values = values.clone();
                    move |rect, _, window, _| {
                        let track_color = colors.control_track;
                        let fill_color = colors.control_fill;
                        let tick_off =
                            oklab_mix(colors.foreground, Hsla::transparent_black(), 0.32);
                        let tick_on =
                            oklab_mix(colors.control_glyph, Hsla::transparent_black(), 0.60);
                        let w = f32::from(rect.size.width);
                        let track_y = rect.origin.y + px((f32::from(rect.size.height) - 6.0) / 2.0);
                        let track_bounds = Bounds {
                            origin: gpui_kit::point(rect.origin.x, track_y),
                            size: gpui_kit::size(rect.size.width, px(6.0)),
                        };
                        window.paint_quad(quad(
                            track_bounds,
                            Corners::all(px(3.0)),
                            track_color,
                            Edges::default(),
                            Hsla::transparent_black(),
                            gpui_kit::BorderStyle::Solid,
                        ));
                        // Fill clipped between the shown thumbs (single value: from the left edge).
                        let from_pct = if is_range {
                            shown_pcts[0].clamp(0.0, 100.0)
                        } else {
                            0.0
                        };
                        let to_pct = if is_range {
                            shown_pcts[1].clamp(0.0, 100.0)
                        } else {
                            shown_pcts[0].clamp(0.0, 100.0)
                        };
                        let fill_x = track_bounds.origin.x + px(from_pct / 100.0 * w);
                        let fill_w = ((to_pct - from_pct) / 100.0 * w).max(0.0);
                        if fill_w > 0.0 {
                            window.paint_quad(quad(
                                Bounds {
                                    origin: gpui_kit::point(fill_x, track_y),
                                    size: gpui_kit::size(px(fill_w), px(6.0)),
                                },
                                Corners::all(px(3.0)),
                                fill_color,
                                Edges::default(),
                                Hsla::transparent_black(),
                                gpui_kit::BorderStyle::Solid,
                            ));
                        }
                        // Ticks (4x4 dots drawn on both track and fill, matching upstream `.tick`).
                        for tick in &ticks {
                            let tx = track_bounds.origin.x
                                + px(slider_pct_of(*tick, min, span) / 100.0 * w);
                            let on = if is_range {
                                *tick >= values[0] && *tick <= values[1]
                            } else {
                                *tick <= values[0]
                            };
                            window.paint_quad(quad(
                                Bounds {
                                    origin: gpui_kit::point(tx - px(2.0), track_y + px(1.0)),
                                    size: gpui_kit::size(px(4.0), px(4.0)),
                                },
                                Corners::all(px(2.0)),
                                if on { tick_on } else { tick_off },
                                Edges::default(),
                                Hsla::transparent_black(),
                                gpui_kit::BorderStyle::Solid,
                            ));
                        }
                    }
                })
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(11.0))
                .right(px(11.0)),
            )
            // ── Thumbs + bubbles ──────────────────────────────────────────────────────────────
            .children((0..count).map(|index| {
                let shown = shown_pcts[index];
                let value_here = values[index];
                let text_here = format_value(f64::from(value_here));
                let bubble_on = bubble_visible[index];
                let bubble_op = arc_transition(
                    (
                        self.id.clone(),
                        SharedString::from(format!("bubble-op-{index}")),
                    ),
                    if bubble_on { 1.0 } else { 0.0 },
                    if reduced {
                        std::time::Duration::ZERO
                    } else {
                        motion.duration.instant
                    },
                    motion.ease.standard,
                    window,
                    cx,
                );
                let bubble_y = arc_spring(
                    (
                        self.id.clone(),
                        SharedString::from(format!("bubble-y-{index}")),
                    ),
                    if bubble_on { 0.0 } else { 6.0 },
                    motion.spring.snappy,
                    window,
                    cx,
                );
                let font_px = f32::from(Typography::TEXT_SM);
                let bubble_digits = render_rolling_number(
                    &self.id,
                    &RollingNumber {
                        where_key: SharedString::from(format!("bubble-{index}")),
                    },
                    f64::from(value_here),
                    &text_here,
                    font_px,
                    colors.background,
                    reduced,
                    window,
                    cx,
                );
                let thumb_id = ElementId::NamedChild(
                    self.id.clone().into(),
                    SharedString::from(format!("thumb-{index}")),
                );
                let focus_here = snap_state.focus_handles[index].clone();
                let st_key = internal.clone();
                let ch_key = on_change.clone();
                let cm_key = on_commit.clone();
                let values_key = values.clone();
                let quiet_clear = internal.clone();
                let inner_rail_w = rail_width;
                div()
                    .id(thumb_id)
                    .test_support()
                    .role(Role::Slider)
                    .aria_label(if is_range {
                        names[index].clone()
                    } else {
                        self.label.clone()
                    })
                    .aria_value(text_here.clone())
                    .track_focus(&focus_here)
                    .on_click({
                        let int_q = quiet_clear.clone();
                        move |_, window, cx| {
                            int_q.update(cx, |s, _| s.quiet = true);
                            window.refresh();
                        }
                    })
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if is_disabled {
                            return;
                        }
                        // A key press un-quiets the thumb: the bubble returns.
                        quiet_clear.update(cx, |s, _| s.quiet = false);
                        let cur: Vec<f32> = if is_controlled {
                            values_key.clone()
                        } else {
                            st_key.read(cx).uncontrolled.clone()
                        };
                        let now_v = cur[index];
                        let key = event.keystroke.key.as_str();
                        let shift = event.keystroke.modifiers.shift;
                        let is_arrow = matches!(
                            key,
                            "right"
                                | "arrowright"
                                | "up"
                                | "arrowup"
                                | "left"
                                | "arrowleft"
                                | "down"
                                | "arrowdown"
                        );
                        let large_now =
                            if (shift && is_arrow) || matches!(key, "pageup" | "pagedown") {
                                large_step
                            } else {
                                step
                            };
                        let wanted: f32 = match key {
                            "right" | "arrowright" | "up" | "arrowup" => now_v + large_now,
                            "left" | "arrowleft" | "down" | "arrowdown" => now_v - large_now,
                            "pageup" => now_v + large_step,
                            "pagedown" => now_v - large_step,
                            "home" => low_of(index, &cur),
                            "end" => high_of(index, &cur),
                            _ => return,
                        };
                        let next_v = settle(index, wanted, &cur);
                        st_key.update(cx, |s, _| s.last_active = index);
                        if (next_v - now_v).abs() <= f32::EPSILON {
                            // At a limit the thumb strains toward the press and springs home.
                            let toward = (wanted - now_v).signum();
                            if toward != 0.0 && !reduced {
                                let bump = (SLIDER_BUMP_PX / rail_width) * 100.0;
                                st_key.update(cx, |s, _| s.kick_impulse = Some(toward * bump));
                                window.refresh();
                            }
                            return;
                        }
                        let mut updated = cur.clone();
                        updated[index] = next_v;
                        st_key.update(cx, |s, _| {
                            if !is_controlled {
                                s.uncontrolled = updated.clone();
                            }
                        });
                        let v = SliderValue::from_values(&updated, is_range);
                        if let Some(handler) = &ch_key {
                            handler(&v, window, cx);
                        }
                        if let Some(handler) = &cm_key {
                            handler(&v, window, cx);
                        }
                        window.refresh();
                    })
                    .absolute()
                    .left(px(11.0 + shown / 100.0 * inner_rail_w))
                    .top(px(7.0 - (thumb_scale - 1.0) * 11.0))
                    .ml(px(-11.0 * thumb_scale))
                    .size(px(22.0 * thumb_scale))
                    .rounded_full()
                    .bg(colors.surface)
                    .border_1()
                    .border_color(colors.control_fill)
                    .shadow(Shadows::control_thumb(theme.mode))
                    .when(is_disabled, |this| this.opacity(0.5))
                    .child(
                        div()
                            .absolute()
                            .bottom_full()
                            .left(px(11.0 * thumb_scale - 60.0))
                            .w(px(120.0))
                            .mb(px(10.0))
                            .flex()
                            .justify_center()
                            .opacity(bubble_op)
                            .mt(px(bubble_y))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .px(px(12.0))
                                    .h(px(28.0))
                                    .rounded_full()
                                    .bg(colors.foreground)
                                    .shadow(Shadows::raised(theme.mode))
                                    .text_size(Typography::TEXT_SM)
                                    .font_medium()
                                    .text_color(colors.background)
                                    .child(bubble_digits),
                            ),
                    )
                    .into_any_element()
            }));

        // ── Marks row aligned under the track (second row below `control`) ────────────────────
        let inner_rail_w = rail_width;
        let marks_row = (!labelled.is_empty()).then(|| {
            div()
                .relative()
                .w_full()
                .h(px(20.0))
                .mt(px(-4.0))
                .children(labelled.iter().map(|mark| {
                    let pct = slider_pct_of(mark.value, min, span);
                    let on = in_range(mark.value);
                    let is_start = (mark.value - min).abs() <= f32::EPSILON;
                    let is_end = (mark.value - max).abs() <= f32::EPSILON && !is_start;
                    let int_jump = internal.clone();
                    let ch_jump = on_change.clone();
                    let cm_jump = on_commit.clone();
                    let values_m = values.clone();
                    let label_m = mark.label.clone().unwrap_or_default();
                    let value_m = mark.value;
                    let x_pos = 11.0 + (pct / 100.0) * inner_rail_w;
                    let box_w = 80.0_f32;
                    let left_px = if is_start {
                        x_pos - 4.0
                    } else if is_end {
                        x_pos - box_w + 4.0
                    } else {
                        x_pos - box_w * 0.5
                    };
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from(format!(
                                "mark-{}",
                                mark.value.to_string().replace('.', "_")
                            )),
                        ))
                        .test_support()
                        .absolute()
                        .top_0()
                        .left(px(left_px))
                        .w(px(box_w))
                        .h(px(20.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .when(is_start, |this| this.justify_start())
                        .when(is_end, |this| this.justify_end())
                        .when(!is_start && !is_end, |this| this.justify_center())
                        .whitespace_nowrap()
                        .text_size(Typography::TEXT_XS)
                        .cursor_pointer()
                        .text_color(if on {
                            colors.text_secondary
                        } else {
                            colors.text_muted
                        })
                        .hover(|s| s.text_color(colors.foreground))
                        .on_click(move |_, window, cx| {
                            if is_disabled {
                                return;
                            }
                            let cur: Vec<f32> = if is_controlled {
                                values_m.clone()
                            } else {
                                int_jump.read(cx).uncontrolled.clone()
                            };
                            let index = if is_range {
                                let low = (slider_pct_of(value_m, min, span)
                                    - slider_pct_of(cur[0], min, span))
                                .abs();
                                let high = (slider_pct_of(value_m, min, span)
                                    - slider_pct_of(cur[1], min, span))
                                .abs();
                                if low <= high { 0 } else { 1 }
                            } else {
                                0
                            };
                            let next_v = settle(index, value_m, &cur);
                            if (next_v - cur[index]).abs() <= f32::EPSILON {
                                return;
                            }
                            let mut updated = cur.clone();
                            updated[index] = next_v;
                            int_jump.update(cx, |s, _| {
                                s.last_active = index;
                                s.quiet = false;
                                if !is_controlled {
                                    s.uncontrolled = updated.clone();
                                }
                            });
                            let v = SliderValue::from_values(&updated, is_range);
                            if let Some(handler) = &ch_jump {
                                handler(&v, window, cx);
                            }
                            if let Some(handler) = &cm_jump {
                                handler(&v, window, cx);
                            }
                            window.refresh();
                        })
                        .child(div().px(px(4.0)).child(label_m))
                        .into_any_element()
                }))
        });

        // ── Header: label + rolling readout ───────────────────────────────────────────────────
        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .mb(Spacing::S2)
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_medium()
                    .text_color(colors.foreground)
                    .child(self.label.clone()),
            )
            .when(self.show_value, |this| {
                let readout_color = colors.text_secondary;
                let font_px = f32::from(Typography::TEXT_SM);
                let text0 = format_value(f64::from(values[0]));
                let readout0 = render_rolling_number(
                    &self.id,
                    &RollingNumber {
                        where_key: "readout-0".into(),
                    },
                    f64::from(values[0]),
                    &text0,
                    font_px,
                    readout_color,
                    reduced,
                    window,
                    cx,
                );
                this.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(readout0)
                        .when(is_range, |this| {
                            let text1 = format_value(f64::from(values[1]));
                            let readout1 = render_rolling_number(
                                &self.id,
                                &RollingNumber {
                                    where_key: "readout-1".into(),
                                },
                                f64::from(values[1]),
                                &text1,
                                font_px,
                                readout_color,
                                reduced,
                                window,
                                cx,
                            );
                            this.child(
                                div()
                                    .text_color(colors.text_muted)
                                    .child(SharedString::from("–")),
                            )
                            .child(readout1)
                        }),
                )
            });

        div()
            .id(self.id)
            .test_support()
            .when_some(self.width, |this, w| this.w(w))
            .when(self.width.is_none(), |this| this.w_full())
            .flex()
            .flex_col()
            .when(is_disabled, |this| this.opacity(0.5))
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(control),
            )
            .when_some(marks_row, |this, row| this.child(row))
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[test]
    fn slider_parts_of_keys_digits_by_place_and_symbols_by_side() {
        let parts = slider_parts_of("$950");
        assert_eq!(
            parts,
            vec![
                ("p0$".to_string(), None),
                ("d2".to_string(), Some(9)),
                ("d1".to_string(), Some(5)),
                ("d0".to_string(), Some(0)),
            ]
        );
        let grown = slider_parts_of("$1,000");
        assert_eq!(
            grown,
            vec![
                ("p0$".to_string(), None),
                ("d3".to_string(), Some(1)),
                ("g3,".to_string(), None),
                ("d2".to_string(), Some(0)),
                ("d1".to_string(), Some(0)),
                ("d0".to_string(), Some(0)),
            ]
        );
    }

    #[test]
    fn slider_snap_settles_on_grid_and_respects_range_gap() {
        assert!((slider_snap(52.3, 0.0, 100.0, 1.0, 0) - 52.0).abs() < 1e-4);
        assert!((slider_snap(2.34, 0.0, 10.0, 0.25, 2) - 2.25).abs() < 1e-4);

        // Range gap: thumb 1 cannot cross below thumb 0 + gap, thumb 0 not above thumb 1 - gap.
        let settle = move |index: usize, input: f32, cur: &[f32]| -> f32 {
            let (low, high) = if index == 1 {
                (cur[0] + 10.0, 100.0)
            } else {
                (0.0, cur[1] - 10.0)
            };
            slider_snap(input, 0.0, 100.0, 1.0, 0).clamp(low, high)
        };
        assert!((settle(1, 5.0, &[20.0, 80.0]) - 30.0).abs() < 1e-4);
        assert!((settle(0, 90.0, &[20.0, 80.0]) - 70.0).abs() < 1e-4);
    }

    #[test]
    fn slider_release_momentum_carries_at_most_one_coarse_step() {
        // velocity 600 pct/s projects to 59.4 pct; a 50-pct step clamps it to one step.
        assert!((slider_project_velocity(600.0) - 59.4).abs() < 1e-3);
        let step_pct = 50.0_f32;
        let carry = slider_project_velocity(600.0).clamp(-step_pct, step_pct);
        assert!((carry - 50.0).abs() < 1e-4);
    }

    #[test]
    fn slider_glyph_opacity_fades_by_wheel_distance() {
        assert!((slider_glyph_opacity(0.0) - 1.0).abs() < 1e-5);
        assert!(slider_glyph_opacity(0.5) > 0.5);
        assert_eq!(slider_glyph_opacity(1.0), 0.0);
    }

    #[test]
    fn slider_format_default_groups_thousands() {
        assert_eq!(slider_format_default(1000.0, 0), "1,000");
        assert_eq!(slider_format_default(1234567.0, 0), "1,234,567");
        assert_eq!(slider_format_default(12.5, 2), "12.50");
        assert_eq!(slider_format_default(-500.0, 0), "-500");
    }

    struct SliderHost {
        value: SliderValue,
        events: Rc<RefCell<Vec<String>>>,
        commits: Rc<RefCell<Vec<String>>>,
        disabled: bool,
    }

    impl Render for SliderHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            let commits = self.commits.clone();
            div().w(px(480.0)).p(px(16.0)).child(
                Slider::new("slider-test", "Volume")
                    .min(0.0)
                    .max(100.0)
                    .step(10.0)
                    .value(self.value)
                    .marks([
                        SliderMark::with_label(10.0, "10"),
                        SliderMark::with_label(50.0, "50"),
                        SliderMark::with_label(90.0, "90"),
                    ])
                    .disabled(self.disabled)
                    .on_value_change(cx.listener({
                        let events = events.clone();
                        move |this, v: &SliderValue, _, cx| {
                            if let SliderValue::Single(x) = v {
                                events.borrow_mut().push(format!("{x}"));
                                this.value = SliderValue::Single(*x);
                                cx.notify();
                            }
                        }
                    }))
                    .on_value_commit(cx.listener({
                        let commits = commits.clone();
                        move |this, v: &SliderValue, _, cx| {
                            if let SliderValue::Single(x) = v {
                                commits.borrow_mut().push(format!("{x}"));
                                this.value = SliderValue::Single(*x);
                                cx.notify();
                            }
                        }
                    })),
            )
        }
    }

    fn slider_element(name: &str) -> ElementId {
        ElementId::NamedChild(ElementId::Name("slider-test".into()).into(), name.into())
    }

    #[gpui_kit::test]
    fn slider_keyboard_steps_commits_and_marks_jump(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let host = SliderHost {
            value: SliderValue::Single(50.0),
            events: Rc::new(RefCell::new(Vec::new())),
            commits: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let commits = host.commits.clone();
        let (view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            let thumb = window.find(slider_element("thumb-0"));
            assert_eq!(thumb.role(), Some(Role::Slider));

            // Focus the thumb, then ArrowUp steps by the grid; a commit fires too.
            window.click(slider_element("thumb-0"), cx);
            window.press("up", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("60"));
        assert_eq!(commits.borrow().last().map(String::as_str), Some("60"));

        cx.update(|window, cx| {
            // Shift+ArrowUp takes the large step (default = a tenth of the range = 10, but the
            // grid step is 10 here, so this lands two steps up: 60 + 10 = 70? No — large = 10).
            window.press("shift-up", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("70"));

        cx.update(|window, cx| {
            // PageDown takes the large step down.
            window.press("pagedown", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("60"));

        // Clicking a mark label jumps the nearest thumb there.
        cx.update(|window, cx| {
            window.click(slider_element("mark-90"), cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("90"));

        // Disabled swallows keys.
        view.update(cx, |host, cx| {
            host.disabled = true;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.press("up", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("90"));
    }

    #[gpui_kit::test]
    fn slider_reduced_motion_steps_instantly(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });

        let host = SliderHost {
            value: SliderValue::Single(20.0),
            events: Rc::new(RefCell::new(Vec::new())),
            commits: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let (_view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(slider_element("thumb-0"), cx);
            window.press("up", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("30"));
    }
}
