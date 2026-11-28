//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/range-histogram-slider/range-histogram-slider.tsx` & `.module.css`
//!
//! P4 Component #12: `range-histogram-slider`
//!
//! - A two-thumb range over a histogram of the data it filters:
//!   - Bars inside the range light up, cut exactly at each thumb on the frame it moves (the lit
//!     copy paints through the same shown-percentage clip as the track fill).
//!   - The thumbs follow the pointer 1:1 (`with_travel(false)`), never cross
//!     (`min_steps_between_thumbs`), rubber-band `10px` at the ends, and settle on bar edges
//!     with the release velocity: momentum may carry at most one bar, then a nearby bar edge
//!     (within `9px`) claims the thumb so the range lines up with the data.
//!   - A press anywhere on the histogram or track springs the nearest thumb there; a press on a
//!     thumb grabs it 1:1.
//!   - Arrows step by `step`; Shift+arrows and PageUp/PageDown move to the next (or second-next)
//!     bar edge in that direction, so keys walk the histogram bar by bar; Home/End go to a
//!     thumb's limit. At a limit the thumb strains toward the press (`150px/s` kick).
//!
//! Known deviations from upstream:
//! - Stacked thumbs (span ≤ gap) resolve a press on the thumb itself to the last active thumb
//!   instead of waiting for the first movement direction.
//! - The web-only `name` hidden inputs are omitted; the readout is plain text (no per-digit
//!   odometer, matching the upstream readout which is also plain).

use std::{cell::RefCell, rc::Rc};

use arc_motion::{
    DragTracker, arc_spring, arc_spring_with_options, is_reduced_motion, motion_now,
    rubber_band_signed, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Spacing, SpringSpec, Typography, oklab_mix};
use gpui_kit::{
    App, Bounds, Corners, Edges, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
    Role, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _, canvas, div,
    prelude::*, px, quad,
};

type RangeHistogramHandler = Rc<dyn Fn(&(f32, f32), &mut Window, &mut App)>;

/// Pixels of rubber-band travel past a limit (`STRETCH`).
pub const RANGE_HISTOGRAM_STRETCH_PX: f32 = 10.0;
/// Pixel reach of a bar edge on release (`BIN_SNAP_PX`).
pub const RANGE_HISTOGRAM_BIN_SNAP_PX: f32 = 9.0;
/// Speed a key press at a limit strains with (`BUMP_PX`).
pub const RANGE_HISTOGRAM_BUMP_PX: f32 = 150.0;

/// Thumb spring restated physically (visual 0.26s, bounce 0) so a release hands velocity over.
pub const fn range_histogram_thumb_spring() -> SpringSpec {
    let root = std::f64::consts::TAU / (0.26 * 1.2);
    SpringSpec::physics((root * root) as f32, (2.0 * root) as f32)
}

/// Counts values into equal bars between `min` and `max`. The last bar keeps `max` itself.
pub fn range_histogram(data: &[f32], min: f32, max: f32, bins: usize) -> Vec<u32> {
    let mut counts = vec![0_u32; bins.max(1)];
    let width = (max - min) / bins.max(1) as f32;
    let width = if width > 0.0 { width } else { 1.0 };
    for item in data {
        if *item >= min && *item <= max {
            let idx = (((item - min) / width) as usize).min(bins.max(1) - 1);
            counts[idx] += 1;
        }
    }
    counts
}

#[derive(Clone)]
struct RangeHistogramInternal {
    uncontrolled: [f32; 2],
    dragging: Option<usize>,
    press_seed: Option<(usize, f32)>,
    last_active: usize,
    kick_impulse: Option<f32>,
    tracker: DragTracker,
    grab_offset_pct: f32,
    drag_raw_pct: f32,
    drag_over_px: f32,
    rail_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus_handles: [FocusHandle; 2],
}

impl RangeHistogramInternal {
    fn new(initial: [f32; 2], cx: &mut App) -> Self {
        Self {
            uncontrolled: initial,
            dragging: None,
            press_seed: None,
            last_active: 1,
            kick_impulse: None,
            tracker: DragTracker::new(0.0),
            grab_offset_pct: 0.0,
            drag_raw_pct: 0.0,
            drag_over_px: 0.0,
            rail_bounds: Rc::new(RefCell::new(None)),
            focus_handles: [cx.focus_handle(), cx.focus_handle()],
        }
    }
}

fn decimals_of(value: f32) -> usize {
    let text = format!("{value}");
    text.split('.')
        .nth(1)
        .map_or(0, |frac| frac.trim_end_matches('0').len())
}

pub fn range_histogram_snap(input: f32, min: f32, max: f32, step: f32, decimals: usize) -> f32 {
    let step = if step > 0.0 { step } else { 1.0 };
    let factor = 10.0_f32.powi(decimals as i32);
    let snapped = min + ((input - min) / step).round() * step;
    ((snapped * factor).round() / factor).clamp(min, max)
}

pub fn range_histogram_pct_of(value: f32, min: f32, span: f32) -> f32 {
    (((value - min) / span) * 100.0).clamp(0.0, 100.0)
}

/// Formats a value with fixed decimals and `en-US` grouping.
pub fn range_histogram_format_default(value: f64, decimals: usize) -> String {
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

/// Arc `RangeHistogramSlider` — a two-thumb range over the histogram of the data it filters.
#[derive(IntoElement)]
pub struct RangeHistogramSlider {
    id: ElementId,
    label: SharedString,
    data: Vec<f32>,
    value: Option<(f32, f32)>,
    default_value: Option<(f32, f32)>,
    min: Option<f32>,
    max: Option<f32>,
    step: f32,
    bins: usize,
    snap_to_bins: bool,
    min_steps_between_thumbs: f32,
    format: Option<Rc<dyn Fn(f64) -> String>>,
    thumb_labels: Option<[SharedString; 2]>,
    disabled: bool,
    width: Option<Pixels>,
    on_value_change: Option<RangeHistogramHandler>,
    on_value_commit: Option<RangeHistogramHandler>,
}

impl RangeHistogramSlider {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            data: Vec::new(),
            value: None,
            default_value: None,
            min: None,
            max: None,
            step: 1.0,
            bins: 32,
            snap_to_bins: true,
            min_steps_between_thumbs: 1.0,
            format: None,
            thumb_labels: None,
            disabled: false,
            width: None,
            on_value_change: None,
            on_value_commit: None,
        }
    }

    /// The raw values the histogram counts, such as every listing's price.
    pub fn data<I>(mut self, data: I) -> Self
    where
        I: IntoIterator<Item = f32>,
    {
        self.data = data.into_iter().collect();
        self
    }

    pub fn value(mut self, value: (f32, f32)) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: (f32, f32)) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Defaults to the smallest and largest data values.
    pub fn min(mut self, min: f32) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: f32) -> Self {
        self.max = Some(max);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// How many bars the histogram draws.
    pub fn bins(mut self, bins: usize) -> Self {
        self.bins = bins.max(1);
        self
    }

    /// A released thumb that lands near the edge of a bar settles on that edge.
    pub fn snap_to_bins(mut self, snap: bool) -> Self {
        self.snap_to_bins = snap;
        self
    }

    /// The closest the two thumbs may sit, in steps.
    pub fn min_steps_between_thumbs(mut self, steps: f32) -> Self {
        self.min_steps_between_thumbs = steps;
        self
    }

    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    pub fn thumb_labels(mut self, labels: [&str; 2]) -> Self {
        self.thumb_labels = Some([labels[0].into(), labels[1].into()]);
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
        handler: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Runs once a drag is released or a key changes the value.
    pub fn on_value_commit(
        mut self,
        handler: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_commit = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RangeHistogramSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);

        let step = if self.step > 0.0 { self.step } else { 1.0 };
        let min = self
            .min
            .unwrap_or_else(|| self.data.iter().copied().fold(0.0_f32, f32::min).floor());
        let max = self
            .max
            .unwrap_or_else(|| self.data.iter().copied().fold(min + step, f32::max).ceil());
        let span = (max - min).max(1.0);
        let decimals = decimals_of(step).max(decimals_of(min));
        let gap = self.min_steps_between_thumbs * step;
        let format_value: Rc<dyn Fn(f64) -> String> = self
            .format
            .clone()
            .unwrap_or_else(|| Rc::new(move |v| range_histogram_format_default(v, decimals)));

        let counts = range_histogram(&self.data, min, max, self.bins);
        let tallest = counts.iter().copied().fold(1_u32, u32::max);
        let bins = self.bins;
        let bin_span = span / bins.max(1) as f32;
        let bin_pct = 100.0 / bins.max(1) as f32;

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-range-histogram-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            let initial = self.value.or(self.default_value).unwrap_or((min, max));
            RangeHistogramInternal::new([initial.0, initial.1], cx)
        });

        if let Some((ext_lo, ext_hi)) = self.value {
            let cur = internal.read(cx).uncontrolled;
            if [ext_lo, ext_hi] != cur {
                internal.update(cx, |s, _| s.uncontrolled = [ext_lo, ext_hi]);
            }
        }

        let snap_state = internal.read(cx).clone();
        let values: [f32; 2] = self
            .value
            .map_or(snap_state.uncontrolled, |(lo, hi)| [lo, hi]);

        let low_of = move |index: usize, cur: &[f32; 2]| -> f32 {
            if index == 1 {
                (cur[0] + gap).clamp(min, max)
            } else {
                min
            }
        };
        let high_of = move |index: usize, cur: &[f32; 2]| -> f32 {
            if index == 0 {
                (cur[1] - gap).clamp(min, max)
            } else {
                max
            }
        };
        let settle = move |index: usize, input: f32, cur: &[f32; 2]| -> f32 {
            let lo = low_of(index, cur);
            let hi = high_of(index, cur).max(lo);
            range_histogram_snap(input.clamp(min, max), min, max, step, decimals).clamp(lo, hi)
        };

        let thumb_spring = range_histogram_thumb_spring();
        let rail_width = snap_state
            .rail_bounds
            .borrow()
            .map_or(240.0_f32, |b| f32::from(b.size.width).max(1.0));

        let dragging_index = snap_state.dragging;
        let kick_impulse = snap_state.kick_impulse;
        if kick_impulse.is_some() {
            internal.update(cx, |s, _| s.kick_impulse = None);
        }

        let mut shown_pcts: Vec<f32> = Vec::with_capacity(2);
        for (index, value_here) in values.iter().enumerate() {
            let _ = value_here;
            let target_pct = if dragging_index == Some(index) {
                snap_state.drag_raw_pct
            } else {
                range_histogram_pct_of(values[index], min, span)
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

        let thumb_scale = arc_spring(
            (self.id.clone(), "thumb-scale"),
            if dragging_index.is_some() && !reduced {
                1.18
            } else {
                1.0
            },
            motion.spring.snappy,
            window,
            cx,
        );

        let is_disabled = self.disabled;
        let is_controlled = self.value.is_some();
        let on_change = self.on_value_change.clone();
        let on_commit = self.on_value_commit.clone();

        // ── Drag plumbing (window-level capture, like slider) ─────────────────────────────────
        let st_down = internal.clone();
        let focus_down = snap_state.focus_handles.clone();

        let control = div()
            .id(ElementId::NamedChild(
                self.id.clone().into(),
                "control".into(),
            ))
            .test_support()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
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
                    let w = f32::from(rail.size.width).max(1.0);
                    let now_d = motion_now(cx);
                    let at_pct =
                        ((f32::from(event.position.x) - f32::from(rail.origin.x)) / w) * 100.0;
                    let current = st_down.read(cx).uncontrolled;
                    // Grab a nearby thumb; otherwise spring the nearest thumb to the press.
                    let hit_radius_pct = (16.0 / w) * 100.0;
                    let mut grabbed: Option<usize> = None;
                    for (i, v) in current.iter().enumerate() {
                        let dist = (at_pct - range_histogram_pct_of(*v, min, span)).abs();
                        if dist <= hit_radius_pct
                            && grabbed.is_none_or(|g| {
                                dist < (at_pct - range_histogram_pct_of(current[g], min, span))
                                    .abs()
                            })
                        {
                            grabbed = Some(i);
                        }
                    }
                    let low = (at_pct - range_histogram_pct_of(current[0], min, span)).abs();
                    let high = (at_pct - range_histogram_pct_of(current[1], min, span)).abs();
                    let index = if low <= high { 0 } else { 1 };
                    let from_pct = range_histogram_pct_of(current[index], min, span);
                    st_down.update(cx, |s, _| {
                        s.dragging = Some(index);
                        s.last_active = index;
                        s.tracker = DragTracker::new(at_pct);
                        s.tracker.update_x(at_pct, 0.0, now_d, true);
                        if let Some(g) = grabbed {
                            s.grab_offset_pct =
                                at_pct - range_histogram_pct_of(current[g], min, span);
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
            // Histogram bars: dim base copy; the lit copy paints through the shown clip.
            .child(
                div().relative().h(px(48.0)).child(
                    canvas(|_, _, _| {}, {
                        let shown_pcts = shown_pcts.clone();
                        move |rect, _, window, _| {
                            let chart_color =
                                oklab_mix(colors.foreground, colors.control_track, 0.14);
                            let lit_color = colors.control_fill;
                            let w = f32::from(rect.size.width);
                            let chart_h = f32::from(rect.size.height);
                            let bar_w = w / bins.max(1) as f32;
                            let from_pct = shown_pcts[0].clamp(0.0, 100.0);
                            let to_pct = shown_pcts[1].clamp(0.0, 100.0);
                            for (idx, count) in counts.iter().enumerate() {
                                if *count == 0 {
                                    continue;
                                }
                                let h = ((*count as f32 / tallest as f32) * chart_h)
                                    .max(4.0)
                                    .min(chart_h);
                                let x = rect.origin.x + px(idx as f32 * bar_w + bar_w * 0.12);
                                let center_pct = (idx as f32 + 0.5) * bar_w / w * 100.0;
                                let lit = center_pct >= from_pct && center_pct <= to_pct;
                                window.paint_quad(quad(
                                    Bounds {
                                        origin: gpui_kit::point(x, rect.origin.y + px(chart_h - h)),
                                        size: gpui_kit::size(px(bar_w * 0.76), px(h)),
                                    },
                                    Corners::all(px(2.0)),
                                    if lit { lit_color } else { chart_color },
                                    Edges::default(),
                                    Hsla::transparent_black(),
                                    gpui_kit::BorderStyle::Solid,
                                ));
                            }
                        }
                    })
                    .absolute()
                    .inset_0(),
                ),
            )
            // Track row: fill + drag capture + thumbs.
            .child(
                div()
                    .relative()
                    .h(px(20.0))
                    .child(
                        canvas(
                            {
                                let rail_ref = snap_state.rail_bounds.clone();
                                move |rect, _, _| {
                                    *rail_ref.borrow_mut() = Some(rect);
                                }
                            },
                            {
                                let shown_pcts = shown_pcts.clone();
                                move |rect, _, window, _| {
                                    let track_color = colors.control_track;
                                    let fill_color = colors.control_fill;
                                    let y = rect.origin.y
                                        + px((f32::from(rect.size.height) - 4.0) / 2.0);
                                    let track_bounds = Bounds {
                                        origin: gpui_kit::point(rect.origin.x, y),
                                        size: gpui_kit::size(rect.size.width, px(4.0)),
                                    };
                                    window.paint_quad(quad(
                                        track_bounds,
                                        Corners::all(Radii::PILL),
                                        track_color,
                                        Edges::default(),
                                        Hsla::transparent_black(),
                                        gpui_kit::BorderStyle::Solid,
                                    ));
                                    let from_pct = shown_pcts[0].clamp(0.0, 100.0);
                                    let to_pct = shown_pcts[1].clamp(0.0, 100.0);
                                    let w = f32::from(rect.size.width);
                                    let fill_x = track_bounds.origin.x + px(from_pct / 100.0 * w);
                                    let fill_w = ((to_pct - from_pct) / 100.0 * w).max(0.0);
                                    if fill_w > 0.0 {
                                        window.paint_quad(quad(
                                            Bounds {
                                                origin: gpui_kit::point(fill_x, y),
                                                size: gpui_kit::size(px(fill_w), px(4.0)),
                                            },
                                            Corners::all(Radii::PILL),
                                            fill_color,
                                            Edges::default(),
                                            Hsla::transparent_black(),
                                            gpui_kit::BorderStyle::Solid,
                                        ));
                                    }
                                }
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        canvas(|_, _, _| {}, {
                            let st = internal.clone();
                            let is_ctrl = is_controlled;
                            let snap_bins = self.snap_to_bins;
                            let ch_up = on_change.clone();
                            let cm_up = on_commit.clone();
                            move |_, _, window, cx| {
                                // Release handling registers every paint so a click
                                // always clears the drag state.
                                if !is_disabled {
                                    let st_up = st.clone();
                                    let ch_up = ch_up.clone();
                                    let cm_up = cm_up.clone();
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
                                            let cur = st_up.read(cx).uncontrolled;
                                            let vel =
                                                st_up.read(cx).tracker.release_velocity(now_u);
                                            let raw = st_up.read(cx).drag_raw_pct;
                                            // Momentum may carry at most one bar further;
                                            // then a nearby bar edge claims the thumb.
                                            let carry = range_histogram_project(vel)
                                                .clamp(-bin_pct, bin_pct);
                                            let landing = (raw + carry).clamp(0.0, 100.0);
                                            let mut target = min + landing / 100.0 * span;
                                            if snap_bins {
                                                let edge_value = min
                                                    + ((target - min) / bin_span).round()
                                                        * bin_span;
                                                let edge_px = ((range_histogram_pct_of(
                                                    edge_value, min, span,
                                                ) - landing)
                                                    .abs()
                                                    / 100.0)
                                                    * rail_width;
                                                if edge_px <= RANGE_HISTOGRAM_BIN_SNAP_PX {
                                                    target = edge_value;
                                                }
                                            }
                                            let next_val = settle(index, target, &cur);
                                            st_up.update(cx, |s, _| {
                                                s.dragging = None;
                                                s.kick_impulse = Some(vel);
                                                s.drag_over_px = 0.0;
                                                if !is_ctrl {
                                                    s.uncontrolled[index] = next_val;
                                                }
                                            });
                                            if (next_val - cur[index]).abs() > f32::EPSILON
                                                && let Some(handler) = &ch_up
                                            {
                                                let mut updated = cur;
                                                updated[index] = next_val;
                                                let v = (updated[0], updated[1]);
                                                handler(&v, window, cx);
                                            }
                                            if let Some(handler) = &cm_up {
                                                let final_cur = st_up.read(cx).uncontrolled;
                                                let v = (final_cur[0], final_cur[1]);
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
                                let ch_m = ch_up.clone();
                                window.on_mouse_event(
                                    move |event: &MouseMoveEvent, phase, window, cx| {
                                        if !phase.bubble() || st_move.read(cx).dragging.is_none() {
                                            return;
                                        }
                                        let Some(rail) = *st_move.read(cx).rail_bounds.borrow()
                                        else {
                                            return;
                                        };
                                        let w = f32::from(rail.size.width).max(1.0);
                                        let now_m = motion_now(cx);
                                        let index = st_move.read(cx).dragging.unwrap_or(0);
                                        let cur = st_move.read(cx).uncontrolled;
                                        let grab = st_move.read(cx).grab_offset_pct;
                                        let at_pct = ((f32::from(event.position.x)
                                            - f32::from(rail.origin.x))
                                            / w)
                                            * 100.0;
                                        let raw = at_pct - grab;
                                        let low_pct =
                                            range_histogram_pct_of(low_of(index, &cur), min, span);
                                        let high_pct =
                                            range_histogram_pct_of(high_of(index, &cur), min, span)
                                                .max(low_pct);
                                        let edge = raw.clamp(low_pct, high_pct);
                                        let over = if reduced {
                                            0.0
                                        } else {
                                            rubber_band_signed(
                                                (raw - edge) / 100.0 * w,
                                                RANGE_HISTOGRAM_STRETCH_PX,
                                            ) / w
                                                * 100.0
                                        };
                                        let placed = edge + over;
                                        let next_val =
                                            settle(index, min + (edge / 100.0) * span, &cur);
                                        st_move.update(cx, |s, _| {
                                            s.drag_raw_pct = placed;
                                            s.drag_over_px = (raw - edge) / 100.0 * w;
                                            s.tracker.update_x(placed, 0.0, now_m, false);
                                            if !is_ctrl {
                                                s.uncontrolled[index] = next_val;
                                            }
                                        });
                                        if (next_val - cur[index]).abs() > f32::EPSILON
                                            && let Some(handler) = &ch_m
                                        {
                                            let mut updated = cur;
                                            updated[index] = next_val;
                                            let v = (updated[0], updated[1]);
                                            handler(&v, window, cx);
                                        }
                                        window.refresh();
                                    },
                                );
                            }
                        })
                        .absolute()
                        .inset_0(),
                    )
                    // Thumbs with guide lines.
                    .children((0..2).map({
                        let shown_pcts = shown_pcts.clone();
                        let focus_all = snap_state.focus_handles;
                        let label_all = self.label.clone();
                        let id_all = self.id.clone();
                        let fmt_all = format_value.clone();
                        let labels_all = self.thumb_labels.clone();
                        move |index| {
                            let shown = shown_pcts[index];
                            let value_here = values[index];
                            let text_here = fmt_all(f64::from(value_here));
                            let thumb_id = ElementId::NamedChild(
                                id_all.clone().into(),
                                SharedString::from(format!("thumb-{index}")),
                            );
                            let focus_here = focus_all[index].clone();
                            let st_key = internal.clone();
                            let ch_key = on_change.clone();
                            let cm_key = on_commit.clone();
                            div()
                                .id(thumb_id)
                                .test_support()
                                .role(Role::Slider)
                                .aria_label(if index == 0 {
                                    labels_all.clone().map(|l| l[0].clone()).unwrap_or_else(|| {
                                        SharedString::from(format!("{}, minimum", label_all))
                                    })
                                } else {
                                    labels_all.clone().map(|l| l[1].clone()).unwrap_or_else(|| {
                                        SharedString::from(format!("{}, maximum", label_all))
                                    })
                                })
                                .aria_value(text_here.clone())
                                .track_focus(&focus_here)
                                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                    if is_disabled {
                                        return;
                                    }
                                    let cur = st_key.read(cx).uncontrolled;
                                    let now_v = cur[index];
                                    let key = event.keystroke.key.as_str();
                                    let shift = event.keystroke.modifiers.shift;
                                    // A large move goes to the next bar edge in that direction.
                                    let edge_from = move |direction: f32, from: f32| -> f32 {
                                        let at = (from - min) / bin_span;
                                        let next = if direction > 0.0 {
                                            (at + 1e-6).floor() + 1.0
                                        } else {
                                            (at - 1e-6).ceil() - 1.0
                                        };
                                        min + next * bin_span
                                    };
                                    let wanted: f32 = match key {
                                        "right" | "arrowright" | "up" | "arrowup" => {
                                            if shift {
                                                edge_from(1.0, now_v)
                                            } else {
                                                now_v + step
                                            }
                                        }
                                        "left" | "arrowleft" | "down" | "arrowdown" => {
                                            if shift {
                                                edge_from(-1.0, now_v)
                                            } else {
                                                now_v - step
                                            }
                                        }
                                        "pageup" => edge_from(1.0, edge_from(1.0, now_v)),
                                        "pagedown" => edge_from(-1.0, edge_from(-1.0, now_v)),
                                        "home" => low_of(index, &cur),
                                        "end" => high_of(index, &cur),
                                        _ => return,
                                    };
                                    let next_v = settle(index, wanted, &cur);
                                    st_key.update(cx, |s, _| s.last_active = index);
                                    if (next_v - now_v).abs() <= f32::EPSILON {
                                        let toward = (wanted - now_v).signum();
                                        if toward != 0.0 && !reduced {
                                            let bump =
                                                (RANGE_HISTOGRAM_BUMP_PX / rail_width) * 100.0;
                                            st_key.update(cx, |s, _| {
                                                s.kick_impulse = Some(toward * bump)
                                            });
                                            window.refresh();
                                        }
                                        return;
                                    }
                                    let mut updated = cur;
                                    updated[index] = next_v;
                                    st_key.update(cx, |s, _| {
                                        if !is_controlled {
                                            s.uncontrolled = updated;
                                        }
                                    });
                                    let v = (updated[0], updated[1]);
                                    if let Some(handler) = &ch_key {
                                        handler(&v, window, cx);
                                    }
                                    if let Some(handler) = &cm_key {
                                        handler(&v, window, cx);
                                    }
                                    window.refresh();
                                })
                                .absolute()
                                .left(px(shown / 100.0 * rail_width))
                                .top(px(4.0 - (thumb_scale - 1.0) * 6.0))
                                .ml(px(-6.0))
                                .size(px(12.0 * thumb_scale))
                                .rounded_full()
                                .bg(colors.surface)
                                .border_1()
                                .border_color(colors.control_fill)
                                .shadow(Shadows::control_thumb(theme.mode))
                                .when(is_disabled, |this| this.opacity(0.5))
                                .into_any_element()
                        }
                    })),
            );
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
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_secondary)
                    .child(SharedString::from(format!(
                        "{} – {}",
                        format_value(f64::from(values[0])),
                        format_value(f64::from(values[1]))
                    ))),
            );

        div()
            .id(self.id)
            .test_support()
            .when_some(self.width, |this, w| this.w(w))
            .when(self.width.is_none(), |this| this.w_full())
            .flex()
            .flex_col()
            .when(is_disabled, |this| this.opacity(0.5))
            .child(header)
            .child(control)
    }
}

/// Release deceleration projection (rate 0.99 scroll-like), in percent per second.
pub fn range_histogram_project(velocity_pct_per_sec: f32) -> f32 {
    velocity_pct_per_sec * 0.099
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[test]
    fn range_histogram_counts_values_into_equal_bars() {
        let counts = range_histogram(&[1.0, 2.0, 3.0, 7.0, 12.0], 0.0, 12.0, 4);
        assert_eq!(counts, vec![2, 1, 1, 1]);
        // Out-of-range values are ignored and the last bar keeps max itself.
        let counts = range_histogram(&[5.9, 6.0, 99.0, -1.0], 0.0, 6.0, 3);
        assert_eq!(counts, vec![0, 0, 2]);
    }

    #[test]
    fn range_histogram_settle_respects_gap_and_bin_edges() {
        let low_of = move |index: usize, cur: &[f32; 2]| -> f32 {
            if index == 1 { cur[0] + 4.0 } else { 0.0 }
        };
        let settle = move |index: usize, input: f32, cur: &[f32; 2]| -> f32 {
            let (low, high) = if index == 1 {
                (low_of(index, cur), 100.0)
            } else {
                (0.0, cur[1] - 4.0)
            };
            range_histogram_snap(input, 0.0, 100.0, 2.0, 0).clamp(low, high)
        };
        assert!((settle(1, 10.0, &[20.0, 80.0]) - 24.0).abs() < 1e-4);
        assert!((settle(0, 90.0, &[20.0, 80.0]) - 76.0).abs() < 1e-4);
    }

    #[test]
    fn range_histogram_momentum_carries_at_most_one_bar() {
        assert!((range_histogram_project(500.0) - 49.5).abs() < 1e-3);
        let bin_pct = 100.0 / 32.0;
        let carry = range_histogram_project(500.0).clamp(-bin_pct, bin_pct);
        assert!((carry - bin_pct).abs() < 1e-4);
    }

    struct HistHost {
        value: (f32, f32),
        events: Rc<RefCell<Vec<String>>>,
        commits: Rc<RefCell<Vec<String>>>,
        disabled: bool,
    }

    impl Render for HistHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            let commits = self.commits.clone();
            div().w(px(480.0)).p(px(16.0)).child(
                RangeHistogramSlider::new("hist-test", "Price range")
                    .data([10.0, 20.0, 30.0, 45.0, 60.0, 75.0, 80.0, 90.0])
                    .min(0.0)
                    .max(100.0)
                    .step(5.0)
                    .bins(10)
                    .value(self.value)
                    .disabled(self.disabled)
                    .on_value_change(cx.listener({
                        let events = events.clone();
                        move |this, v: &(f32, f32), _, cx| {
                            events.borrow_mut().push(format!("{}/{}", v.0, v.1));
                            this.value = *v;
                            cx.notify();
                        }
                    }))
                    .on_value_commit(cx.listener({
                        let commits = commits.clone();
                        move |this, v: &(f32, f32), _, cx| {
                            commits.borrow_mut().push(format!("{}/{}", v.0, v.1));
                            this.value = *v;
                            cx.notify();
                        }
                    })),
            )
        }
    }

    fn hist_element(name: &str) -> ElementId {
        ElementId::NamedChild(ElementId::Name("hist-test".into()).into(), name.into())
    }

    #[gpui_kit::test]
    fn range_histogram_keys_walk_bars_and_disabled_blocks(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let host = HistHost {
            value: (25.0, 75.0),
            events: Rc::new(RefCell::new(Vec::new())),
            commits: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let commits = host.commits.clone();
        let (view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            let thumb = window.find(hist_element("thumb-1"));
            assert_eq!(thumb.role(), Some(Role::Slider));

            // Focus thumb 1; ArrowLeft steps by `step` (5).
            window.click(hist_element("thumb-1"), cx);
            window.press("left", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("25/70"));

        cx.update(|window, cx| {
            // Shift+Left walks to the previous bar edge (bin span 10): 70 -> 60.
            window.press("shift-left", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("25/60"));

        // Disabled swallows keys.
        view.update(cx, |host, cx| {
            host.disabled = true;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.press("left", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("25/60"));
        assert_eq!(commits.borrow().last().map(String::as_str), Some("25/60"));
    }

    #[gpui_kit::test]
    fn range_histogram_reduced_motion_steps_instantly(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });

        let host = HistHost {
            value: (25.0, 75.0),
            events: Rc::new(RefCell::new(Vec::new())),
            commits: Rc::new(RefCell::new(Vec::new())),
            disabled: false,
        };
        let events = host.events.clone();
        let (_view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(hist_element("thumb-0"), cx);
            window.press("right", cx);
        });
        assert_eq!(events.borrow().last().map(String::as_str), Some("30/75"));
    }
}
