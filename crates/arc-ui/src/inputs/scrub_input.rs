//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/scrub-input/scrub-input.tsx` & `.module.css`
//!
//! P4 Component #8: `scrub-input`
//!
//! - Compact inspector number field (`Md` 36px / `Sm` 30px) with a draggable label handle, inline
//!   arithmetic expression evaluation (`12*2`, `(100-24)/2`, `50%`), cycleable unit pill, and
//!   optional progress fill track.
//! - Scrubbing mechanics:
//!   - Dragging the handle sideways (`SLOP = 3px`) scrubs the value by one step every
//!     `pixels_per_step` (`2px` default).
//!   - Holding `Shift` scrubs/steps `10×` coarser (`coarse_step`) and holding `Alt` scrubs/steps
//!     `10×` finer (`fine_step`), surfacing a floating `×10` / `×0.1` multiplier tag above the
//!     handle.
//!   - Pressing `Escape` mid-scrub cancels the drag and restores the value from when the drag
//!     started; double-clicking the handle restores `reset_value`.
//!   - Past `min` or `max` (when `wrap == false`), the shell stretches toward the push with a
//!     `STRAIN = 12px` asymptotic rubber-band (capped at `OVERSHOOT_CAP = 90px` of stored travel
//!     so reversing responds immediately) while the body leans by `0.5 * strain`, springing back
//!     on `settle = physical(0.34, 0)`.

use std::rc::Rc;

use arc_motion::{
    BlurFallback, CubicBezier, arc_spring, arc_spring_with_options, arc_transition,
    is_reduced_motion, motion_now, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, ControlHeights, Radii, SpringSpec, Typography, oklab_mix};
use gpui_kit::{
    App, Bounds, Corners, Edges, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce,
    Role, SharedString, Styled, TestSupportExt as _, Window, assets::IconName,
    base::StyledExt as _, canvas, component::Icon, deferred, div, point, prelude::*, px, quad,
    size,
};

type ScrubValueChangeHandler = Rc<dyn Fn(&f64, &mut Window, &mut App)>;
type ScrubUnitChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Pointer travel (`3px`) before a handle press becomes an active scrub.
pub const SCRUB_INPUT_SLOP_PX: f32 = 3.0;
/// Maximum rubber-band shell stretch (`12px`) past `min` or `max`.
pub const SCRUB_INPUT_STRAIN_LIMIT_PX: f32 = 12.0;
/// Maximum stored overshoot travel (`90px`) so reversing direction responds without a long walk back.
pub const SCRUB_INPUT_OVERSHOOT_CAP_PX: f32 = 90.0;

/// Spring preset matching upstream `settle = physical(0.34, 0)`.
pub const fn scrub_input_settle_spring() -> SpringSpec {
    SpringSpec::visual(0.34, 0.0)
}

/// iOS-style asymptotic rubber-band resistance (`limit = 12px` by default).
pub fn scrub_input_rubber(distance: f32, limit: f32) -> f32 {
    if distance.abs() < 1e-5 || limit <= 0.0 {
        return 0.0;
    }
    distance.signum() * (1.0 - 1.0 / (distance.abs() * 0.55 / limit + 1.0)) * limit
}

/// Rounds `value` to `places` decimal digits and normalizes `-0.0` to `0.0`.
pub fn scrub_round_to(value: f64, places: usize) -> f64 {
    let f = 10_f64.powi(places as i32);
    let r = (value * f).round() / f;
    if r.abs() < 1e-12 { 0.0 } else { r }
}

/// Formats `value` rounded to `places` decimal digits, stripping trailing zeroes after a decimal point.
pub fn format_scrub_number(value: f64, places: usize) -> String {
    let r = scrub_round_to(value, places);
    if places == 0 {
        format!("{:.0}", r)
    } else {
        let s = format!("{:.*}", places, r);
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" || trimmed.is_empty() {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum ExprToken {
    Number(f64),
    Unit(String),
    Op(char),
}

fn tokenize_scrub_expr(source: &str) -> Option<Vec<ExprToken>> {
    let normalized = source
        .trim()
        .replace(',', ".")
        .replace('÷', "/")
        .replace('−', "-");
    if normalized.is_empty() {
        return None;
    }
    let chars: Vec<char> = normalized.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // Treat `×` or `x`/`X` before a digit/paren/dot as multiplication `*`.
        if c == '×'
            || ((c == 'x' || c == 'X') && {
                let mut j = i + 1;
                while j < chars.len() && chars[j].is_whitespace() {
                    j += 1;
                }
                j < chars.len() && (chars[j].is_ascii_digit() || chars[j] == '(' || chars[j] == '.')
            })
        {
            tokens.push(ExprToken::Op('*'));
            i += 1;
            continue;
        }
        if matches!(c, '+' | '-' | '*' | '/' | '(' | ')') {
            tokens.push(ExprToken::Op(c));
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut seen_dot = c == '.';
            i += 1;
            while i < chars.len() {
                if chars[i].is_ascii_digit() {
                    i += 1;
                } else if chars[i] == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else if (chars[i] == 'e' || chars[i] == 'E') && i + 1 < chars.len() {
                    i += 1;
                    if chars[i] == '+' || chars[i] == '-' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            let slice: String = chars[start..i].iter().collect();
            let val: f64 = slice.parse().ok()?;
            tokens.push(ExprToken::Number(val));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '%' || c == '°' {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphabetic() || chars[i] == '%' || chars[i] == '°')
            {
                i += 1;
            }
            let unit_str: String = chars[start..i].iter().collect();
            tokens.push(ExprToken::Unit(unit_str));
            continue;
        }
        return None;
    }
    if tokens.is_empty() {
        None
    } else {
        Some(tokens)
    }
}

/// Evaluates arithmetic expressions (`+`, `-`, `*`, `/`, unary `+/-`, parentheses `(...)`) over
/// numbers that may carry a unit from `units` (with `°` ↔ `deg` alias matching).
/// Returns `None` for invalid syntax, division by zero (`!is_finite()`), or unknown units.
pub fn evaluate_scrub_expression(
    text: &str,
    units: &[SharedString],
) -> Option<(f64, Option<SharedString>)> {
    let tokens = tokenize_scrub_expr(text)?;
    let known_lower: Vec<String> = units.iter().map(|u| u.to_lowercase()).collect();

    struct Parser<'a> {
        tokens: &'a [ExprToken],
        idx: usize,
        units: &'a [SharedString],
        known_lower: &'a [String],
        matched_unit: Option<SharedString>,
        bad: bool,
    }

    impl<'a> Parser<'a> {
        fn peek(&self) -> Option<&'a ExprToken> {
            self.tokens.get(self.idx)
        }

        fn primary(&mut self) -> f64 {
            let Some(tok) = self.tokens.get(self.idx) else {
                self.bad = true;
                return 0.0;
            };
            self.idx += 1;
            match tok {
                ExprToken::Op('(') => {
                    let inner = self.sum();
                    match self.tokens.get(self.idx) {
                        Some(ExprToken::Op(')')) => self.idx += 1,
                        _ => self.bad = true,
                    }
                    inner
                }
                ExprToken::Op('-') => -self.primary(),
                ExprToken::Op('+') => self.primary(),
                ExprToken::Number(n) => {
                    if let Some(ExprToken::Unit(u)) = self.peek() {
                        self.idx += 1;
                        let word = u.to_lowercase();
                        let alias = if word == "°" {
                            "deg"
                        } else if word == "deg" {
                            "°"
                        } else {
                            word.as_str()
                        };
                        let found = self
                            .known_lower
                            .iter()
                            .position(|k| k == &word)
                            .or_else(|| self.known_lower.iter().position(|k| k == alias));
                        match found {
                            Some(pos) => self.matched_unit = Some(self.units[pos].clone()),
                            None => self.bad = true,
                        }
                    }
                    *n
                }
                _ => {
                    self.bad = true;
                    0.0
                }
            }
        }

        fn product(&mut self) -> f64 {
            let mut left = self.primary();
            while let Some(ExprToken::Op(op @ ('*' | '/'))) = self.peek() {
                let op = *op;
                self.idx += 1;
                let right = self.primary();
                left = if op == '*' {
                    left * right
                } else {
                    left / right
                };
            }
            left
        }

        fn sum(&mut self) -> f64 {
            let mut left = self.product();
            while let Some(ExprToken::Op(op @ ('+' | '-'))) = self.peek() {
                let op = *op;
                self.idx += 1;
                let right = self.product();
                left = if op == '+' {
                    left + right
                } else {
                    left - right
                };
            }
            left
        }
    }

    let mut parser = Parser {
        tokens: &tokens,
        idx: 0,
        units,
        known_lower: &known_lower,
        matched_unit: None,
        bad: false,
    };
    let val = parser.sum();
    if parser.bad || parser.idx != tokens.len() || !val.is_finite() {
        None
    } else {
        Some((val, parser.matched_unit))
    }
}

/// Sampled `(enter_opacity, enter_y_px, exit_opacity, exit_y_px)` for the cycleable unit label swap.
pub fn scrub_unit_swap_sample(elapsed: f64, reduced: bool) -> (f32, f32, f32, f32) {
    if reduced {
        let t = (elapsed / 0.12).clamp(0.0, 1.0) as f32;
        return (t, 0.0, 1.0 - t, 0.0);
    }
    let t_in = (elapsed / 0.22).clamp(0.0, 1.0) as f32;
    let e_in = CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t_in);
    let blur_in = BlurFallback::evaluate(px(2.0 * (1.0 - e_in)), false);
    let enter_op = (e_in * blur_in.opacity_multiplier).clamp(0.0, 1.0);
    let enter_y = 6.0 * (1.0 - e_in);

    let t_out = (elapsed / 0.12).clamp(0.0, 1.0) as f32;
    let e_out = CubicBezier::new(0.22, 1.0, 0.36, 1.0).sample(t_out);
    let exit_op = (1.0 - e_out).clamp(0.0, 1.0);
    let exit_y = -6.0 * e_out;

    (enter_op, enter_y, exit_op, exit_y)
}

/// Size preset for [`ScrubInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrubInputSize {
    Sm,
    #[default]
    Md,
}

impl ScrubInputSize {
    pub fn height(self) -> Pixels {
        match self {
            Self::Sm => px(26.0),
            Self::Md => ControlHeights::SM,
        }
    }

    pub fn radius(self) -> Pixels {
        match self {
            Self::Sm => px(6.0),
            Self::Md => Radii::CONTROL,
        }
    }

    pub fn text_size(self) -> Pixels {
        match self {
            Self::Sm => Typography::TEXT_XS,
            Self::Md => Typography::TEXT_SM,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScrubModifier {
    Fine,
    Coarse,
}

#[derive(Clone)]
struct ScrubInputInternal {
    uncontrolled_value: f64,
    uncontrolled_unit: SharedString,
    previous_unit: Option<SharedString>,
    unit_changed_at_secs: f64,
    pressing: bool,
    scrubbing: bool,
    last_x: f32,
    travel_px: f32,
    raw_value: f64,
    start_value: f64,
    strain_target: f32,
    bump_direction: i8,
    bump_at_secs: f64,
    invalid_until_secs: f64,
    modifier: Option<ScrubModifier>,
    last_click_at_secs: f64,
    root_hovered: bool,
    handle_hovered: bool,
    was_focused: bool,
    draft: String,
    select_all: bool,
    focus_handle: FocusHandle,
}

impl ScrubInputInternal {
    fn new(
        initial_val: f64,
        initial_text: SharedString,
        initial_unit: SharedString,
        now: f64,
        focus_handle: FocusHandle,
    ) -> Self {
        Self {
            uncontrolled_value: initial_val,
            uncontrolled_unit: initial_unit,
            previous_unit: None,
            unit_changed_at_secs: now - 10.0,
            pressing: false,
            scrubbing: false,
            last_x: 0.0,
            travel_px: 0.0,
            raw_value: initial_val,
            start_value: initial_val,
            strain_target: 0.0,
            bump_direction: 0,
            bump_at_secs: now - 10.0,
            invalid_until_secs: f64::NEG_INFINITY,
            modifier: None,
            last_click_at_secs: f64::NEG_INFINITY,
            root_hovered: false,
            handle_hovered: false,
            was_focused: false,
            draft: initial_text.to_string(),
            select_all: false,
            focus_handle,
        }
    }
}

/// Arc `ScrubInput` — compact inspector scrub field with arithmetic expression parsing, cycleable
/// units, progress fill track, `Shift` / `Alt` speed modifiers, and `12px` rubber-band limit strain.
#[derive(IntoElement)]
pub struct ScrubInput {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    value: Option<f64>,
    default_value: f64,
    min: f64,
    max: f64,
    step: f64,
    fine_step: Option<f64>,
    coarse_step: Option<f64>,
    precision: Option<usize>,
    pixels_per_step: f32,
    wrap: bool,
    unit: Option<SharedString>,
    default_unit: Option<SharedString>,
    units: Vec<SharedString>,
    reset_value: Option<f64>,
    track: Option<bool>,
    size: ScrubInputSize,
    disabled: bool,
    width: Option<Pixels>,
    on_value_change: Option<ScrubValueChangeHandler>,
    on_unit_change: Option<ScrubUnitChangeHandler>,
}

impl ScrubInput {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            value: None,
            default_value: 0.0,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            step: 1.0,
            fine_step: None,
            coarse_step: None,
            precision: None,
            pixels_per_step: 2.0,
            wrap: false,
            unit: None,
            default_unit: None,
            units: Vec::new(),
            reset_value: None,
            track: None,
            size: ScrubInputSize::Md,
            disabled: false,
            width: None,
            on_value_change: None,
            on_unit_change: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = value;
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = if step > 0.0 { step } else { 1.0 };
        self
    }

    pub fn fine_step(mut self, fine: f64) -> Self {
        self.fine_step = Some(fine.max(1e-6));
        self
    }

    pub fn coarse_step(mut self, coarse: f64) -> Self {
        self.coarse_step = Some(coarse.max(self.step));
        self
    }

    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = Some(precision);
        self
    }

    pub fn pixels_per_step(mut self, pixels: f32) -> Self {
        self.pixels_per_step = pixels.max(0.5);
        self
    }

    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn default_unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.default_unit = Some(unit.into());
        self
    }

    pub fn units<I, S>(mut self, units: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.units = units.into_iter().map(Into::into).collect();
        self
    }

    pub fn reset_value(mut self, reset: f64) -> Self {
        self.reset_value = Some(reset);
        self
    }

    pub fn track(mut self, track: bool) -> Self {
        self.track = Some(track);
        self
    }

    pub fn size(mut self, size: ScrubInputSize) -> Self {
        self.size = size;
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
        handler: impl Fn(&f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn on_unit_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_unit_change = Some(Rc::new(handler));
        self
    }
}

fn decimals_of(value: f64) -> usize {
    let text = format!("{value}");
    if let Some((_, exp)) = text.split_once("e-") {
        return exp.parse().unwrap_or(0);
    }
    text.split('.').nth(1).map(|f| f.len()).unwrap_or(0)
}

fn constrain_scrub_value(next: f64, min: f64, max: f64, places: usize, can_wrap: bool) -> f64 {
    let rounded = scrub_round_to(next, places);
    if can_wrap {
        let span = max - min;
        scrub_round_to(((rounded - min).rem_euclid(span)) + min, places)
    } else {
        rounded.clamp(min, max)
    }
}

impl RenderOnce for ScrubInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let step = self.step;
        let fine = self.fine_step.unwrap_or(step / 10.0);
        let coarse = self.coarse_step.unwrap_or(step * 10.0);
        let places = self
            .precision
            .unwrap_or_else(|| decimals_of(step).max(decimals_of(fine)));
        let min_v = self.min;
        let max_v = self.max;
        let finite_bounds = min_v.is_finite() && max_v.is_finite() && max_v > min_v;
        let can_wrap = self.wrap && finite_bounds;
        let show_track = self.track.unwrap_or(true) && finite_bounds;

        let initial_unit: SharedString = self
            .default_unit
            .clone()
            .or_else(|| self.unit.clone())
            .or_else(|| self.units.first().cloned())
            .unwrap_or_default();
        let initial_val = constrain_scrub_value(
            self.value.unwrap_or(self.default_value),
            min_v,
            max_v,
            places,
            can_wrap,
        );
        let initial_text = SharedString::from(format_scrub_number(initial_val, places));

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-scrub-input-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            ScrubInputInternal::new(
                initial_val,
                initial_text,
                initial_unit,
                now,
                cx.focus_handle(),
            )
        });

        let current = constrain_scrub_value(
            self.value
                .unwrap_or_else(|| internal.read(cx).uncontrolled_value),
            min_v,
            max_v,
            places,
            can_wrap,
        );
        let current_unit: SharedString = self
            .unit
            .clone()
            .unwrap_or_else(|| internal.read(cx).uncontrolled_unit.clone());
        let unit_list: Vec<SharedString> = if !self.units.is_empty() {
            self.units.clone()
        } else if !current_unit.is_empty() {
            vec![current_unit.clone()]
        } else {
            Vec::new()
        };

        let formatted_current = SharedString::from(format_scrub_number(current, places));
        let is_input_focused = internal.read(cx).focus_handle.is_focused(window);

        // If the input just lost focus, commit any typed expression; when not focused, keep the
        // draft text synced to `formatted_current`.
        {
            let was_focused = internal.read(cx).was_focused;
            if was_focused && !is_input_focused {
                let raw_text = internal.read(cx).draft.clone();
                if raw_text.trim() != formatted_current.as_ref() {
                    if let Some((parsed_val, parsed_unit)) =
                        evaluate_scrub_expression(&raw_text, &unit_list)
                    {
                        let next_v =
                            constrain_scrub_value(parsed_val, min_v, max_v, places, can_wrap);
                        let new_fmt = format_scrub_number(next_v, places);
                        let hit_dir = if !can_wrap && parsed_val > max_v {
                            1
                        } else if !can_wrap && parsed_val < min_v {
                            -1
                        } else {
                            0
                        };
                        internal.update(cx, |s, _| {
                            s.uncontrolled_value = next_v;
                            s.draft = new_fmt;
                            s.select_all = false;
                            s.was_focused = false;
                            if hit_dir != 0 {
                                s.bump_direction = hit_dir;
                                s.bump_at_secs = now;
                            }
                            if let Some(ref u) = parsed_unit
                                && u != &s.uncontrolled_unit
                            {
                                s.previous_unit = Some(s.uncontrolled_unit.clone());
                                s.uncontrolled_unit = u.clone();
                                s.unit_changed_at_secs = now;
                            }
                        });
                        if let Some(ref u) = parsed_unit
                            && u != &current_unit
                            && let Some(cb_u) = self.on_unit_change.clone()
                        {
                            let u_owned = u.clone();
                            window.defer(cx, move |window, cx| {
                                cb_u(&u_owned, window, cx);
                            });
                        }
                        if (next_v - current).abs() > 1e-9
                            && let Some(cb) = self.on_value_change.clone()
                        {
                            window.defer(cx, move |window, cx| {
                                cb(&next_v, window, cx);
                            });
                        }
                    } else {
                        internal.update(cx, |s, _| {
                            s.invalid_until_secs = now + 0.90;
                            s.bump_direction = -1;
                            s.bump_at_secs = now;
                            s.draft = formatted_current.to_string();
                            s.select_all = false;
                            s.was_focused = false;
                        });
                    }
                } else {
                    internal.update(cx, |s, _| {
                        s.select_all = false;
                        s.was_focused = false;
                    });
                }
            } else if !is_input_focused {
                let last_sync = internal.read(cx).draft.clone();
                if last_sync != formatted_current.as_ref() {
                    internal.update(cx, |s, _| {
                        s.draft = formatted_current.to_string();
                    });
                }
            } else if !was_focused && is_input_focused {
                internal.update(cx, |s, _| {
                    s.was_focused = true;
                    s.select_all = true;
                    s.draft = formatted_current.to_string();
                });
            }
        }

        let snap = internal.read(cx).clone();
        let is_invalid = now < snap.invalid_until_secs;
        if is_invalid {
            window.request_animation_frame();
        }

        // Strain & bump calculation (`settle = physical(0.34, 0)`).
        let bump_elapsed = (now - snap.bump_at_secs).max(0.0);
        let bump_impulse = if !reduced && snap.bump_direction != 0 && bump_elapsed < 0.34 {
            window.request_animation_frame();
            let t = bump_elapsed as f32;
            let omega = 16.0_f32;
            let env = (omega * t * std::f32::consts::E * (-omega * t).exp()).clamp(0.0, 1.0);
            (snap.bump_direction as f32) * 5.0 * env
        } else {
            0.0
        };

        let settle_spec = scrub_input_settle_spring();
        let spring_strain = if snap.scrubbing {
            let _ = arc_spring_with_options(
                (self.id.clone(), "strain"),
                snap.strain_target,
                SpringOptions::new(settle_spec).with_initial_value(snap.strain_target),
                window,
                cx,
            );
            snap.strain_target
        } else if reduced {
            0.0
        } else {
            arc_spring((self.id.clone(), "strain"), 0.0, settle_spec, window, cx)
        };
        let total_strain = spring_strain + bump_impulse;
        let lean_x = total_strain * 0.5;
        let stretch_left = (-total_strain).max(0.0);
        let stretch_right = total_strain.max(0.0);

        // Progress fill track (`0.0..=1.0`).
        let target_fraction = if show_track {
            ((current - min_v) / (max_v - min_v)).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let fill_fraction = if reduced || snap.scrubbing {
            let _ = arc_spring_with_options(
                (self.id.clone(), "track-fill"),
                target_fraction,
                SpringOptions::new(motion.spring.smooth).with_initial_value(target_fraction),
                window,
                cx,
            );
            target_fraction
        } else {
            arc_spring(
                (self.id.clone(), "track-fill"),
                target_fraction,
                motion.spring.smooth,
                window,
                cx,
            )
            .clamp(0.0, 1.0)
        };

        // Shell background & border colors.
        let shell_bg = if !self.disabled && is_input_focused {
            colors.surface
        } else {
            colors.surface_muted
        };
        let shell_border = if is_invalid {
            colors.danger
        } else if !self.disabled && (is_input_focused || snap.scrubbing) {
            colors.border_strong
        } else if !self.disabled && snap.root_hovered {
            colors.border
        } else {
            gpui_kit::Hsla::transparent_black()
        };
        let fill_tint = oklab_mix(
            colors.foreground,
            shell_bg,
            if snap.scrubbing { 0.10 } else { 0.06 },
        );

        let shell_radius = self.size.radius();
        let shell_h = self.size.height();
        let font_sz = self.size.text_size();
        let disabled = self.disabled;

        // Global scrub drag listener while `snap.pressing` is active.
        let pressing = snap.pressing;
        let int_drag = internal.clone();
        let on_change_drag = self.on_value_change.clone();
        let pps = self.pixels_per_step;

        let drag_listener = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                if pressing {
                    let st_move = int_drag.clone();
                    let cb_move = on_change_drag.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        if !st_move.read(cx).pressing {
                            return;
                        }
                        let cur_x = f32::from(event.position.x);
                        let shift = event.modifiers.shift;
                        let alt = event.modifiers.alt;
                        let amount = if shift {
                            coarse
                        } else if alt {
                            fine
                        } else {
                            step
                        };
                        let mode = if shift {
                            Some(ScrubModifier::Coarse)
                        } else if alt {
                            Some(ScrubModifier::Fine)
                        } else {
                            None
                        };

                        let mut emitted_next: Option<f64> = None;
                        st_move.update(cx, |s, _| {
                            let dx = cur_x - s.last_x;
                            s.last_x = cur_x;
                            s.travel_px += dx;
                            s.modifier = mode;
                            if !s.scrubbing {
                                if s.travel_px.abs() < SCRUB_INPUT_SLOP_PX {
                                    return;
                                }
                                s.scrubbing = true;
                            }
                            s.raw_value += (dx / pps) as f64 * amount;
                            if !can_wrap {
                                let per_px = amount / (pps as f64);
                                let over = if max_v.is_finite() && s.raw_value > max_v {
                                    ((s.raw_value - max_v) / per_px) as f32
                                } else if min_v.is_finite() && s.raw_value < min_v {
                                    ((s.raw_value - min_v) / per_px) as f32
                                } else {
                                    0.0
                                };
                                if over.abs() > SCRUB_INPUT_OVERSHOOT_CAP_PX {
                                    let edge = if over > 0.0 { max_v } else { min_v };
                                    s.raw_value = edge
                                        + (over.signum() * SCRUB_INPUT_OVERSHOOT_CAP_PX) as f64
                                            * per_px;
                                }
                                let clamped_over = over.clamp(
                                    -SCRUB_INPUT_OVERSHOOT_CAP_PX,
                                    SCRUB_INPUT_OVERSHOOT_CAP_PX,
                                );
                                s.strain_target = if reduced {
                                    0.0
                                } else {
                                    scrub_input_rubber(clamped_over, SCRUB_INPUT_STRAIN_LIMIT_PX)
                                };
                            }
                            let snapped = (s.raw_value / amount).round() * amount;
                            let next =
                                constrain_scrub_value(snapped, min_v, max_v, places, can_wrap);
                            if (next - s.uncontrolled_value).abs() > 1e-9 {
                                s.uncontrolled_value = next;
                                emitted_next = Some(next);
                            }
                        });
                        if let Some(next_v) = emitted_next {
                            let fmt = format_scrub_number(next_v, places);
                            st_move.update(cx, |s, _| {
                                s.draft = fmt;
                                s.select_all = false;
                            });
                            if let Some(cb) = &cb_move {
                                cb(&next_v, window, cx);
                            }
                        }
                        window.refresh();
                    });

                    let st_up = int_drag.clone();
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        if st_up.read(cx).pressing {
                            st_up.update(cx, |s, _| {
                                s.pressing = false;
                                s.scrubbing = false;
                                s.strain_target = 0.0;
                                s.modifier = None;
                            });
                            window.refresh();
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0();

        // Left scrub handle (`.handle`).
        let handle_fg = if !disabled && (snap.scrubbing || snap.handle_hovered) {
            colors.foreground
        } else {
            colors.text_muted
        };
        let int_h_hover = internal.clone();
        let int_h_down = internal.clone();
        let reset_opt = self.reset_value;
        let on_change_reset = self.on_value_change.clone();

        let handle_el = div()
            .id(ElementId::NamedChild(
                self.id.clone().into(),
                "handle".into(),
            ))
            .test_support()
            .relative()
            .min_w(px(30.0))
            .h_full()
            .pl(px(10.0))
            .pr(px(4.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(4.0))
            .text_size(font_sz)
            .font_medium()
            .text_color(handle_fg)
            .when(!disabled, |this| this.cursor_ew_resize())
            .on_hover(move |hovered, window, cx| {
                int_h_hover.update(cx, |s, _| s.handle_hovered = *hovered);
                window.refresh();
            })
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    if disabled {
                        return;
                    }
                    let t_now = motion_now(cx);
                    let is_double = (t_now - int_h_down.read(cx).last_click_at_secs) < 0.32;
                    if is_double && let Some(rst) = reset_opt {
                        let next_v = constrain_scrub_value(rst, min_v, max_v, places, can_wrap);
                        let fmt = format_scrub_number(next_v, places);
                        int_h_down.update(cx, |s, _| {
                            s.uncontrolled_value = next_v;
                            s.draft = fmt;
                            s.select_all = false;
                            s.last_click_at_secs = f64::NEG_INFINITY;
                            s.pressing = false;
                            s.scrubbing = false;
                        });
                        if let Some(cb) = &on_change_reset {
                            cb(&next_v, window, cx);
                        }
                        window.refresh();
                        return;
                    }
                    int_h_down.update(cx, |s, _| {
                        s.last_click_at_secs = t_now;
                        s.pressing = true;
                        s.scrubbing = false;
                        s.last_x = f32::from(event.position.x);
                        s.travel_px = 0.0;
                        s.raw_value = current;
                        s.start_value = current;
                        s.strain_target = 0.0;
                        s.modifier = if event.modifiers.shift {
                            Some(ScrubModifier::Coarse)
                        } else if event.modifiers.alt {
                            Some(ScrubModifier::Fine)
                        } else {
                            None
                        };
                    });
                    window.refresh();
                },
            )
            .child(drag_listener)
            .when_some(self.icon, |this, ic| {
                this.child(Icon::new(ic).text_size(px(14.0)))
            })
            .when(!self.label.is_empty(), |this| this.child(self.label));

        // Trailing unit display or cycle button (`.unit`).
        let unit_el = if !current_unit.is_empty() {
            let can_cycle = unit_list.len() > 1;
            let unit_elapsed = (now - snap.unit_changed_at_secs).max(0.0);
            let (u_in_op, u_in_y, u_out_op, u_out_y) = if unit_elapsed < 0.24 {
                window.request_animation_frame();
                scrub_unit_swap_sample(unit_elapsed, reduced)
            } else {
                (1.0, 0.0, 0.0, 0.0)
            };

            let mut unit_text_slot = div()
                .relative()
                .h(px(18.0))
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .mt(px(u_in_y))
                        .opacity(u_in_op)
                        .child(current_unit.clone()),
                );
            if u_out_op > 0.01
                && let Some(prev_u) = snap.previous_unit.clone()
            {
                unit_text_slot = unit_text_slot.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .mt(px(u_out_y))
                        .opacity(u_out_op)
                        .child(prev_u),
                );
            }

            if can_cycle {
                let int_cycle = internal.clone();
                let units_for_cycle = unit_list.clone();
                let cur_u_for_cycle = current_unit.clone();
                let on_u_change = self.on_unit_change.clone();
                let hover_bg = oklab_mix(colors.foreground, shell_bg, 0.07);
                let hover_fg = colors.foreground;

                Some(
                    div()
                        .id(ElementId::NamedChild(self.id.clone().into(), "unit".into()))
                        .test_support()
                        .role(Role::Button)
                        .aria_label(SharedString::from(format!(
                            "Unit: {current_unit}. Change unit"
                        )))
                        .on_click(move |_, window, cx| {
                            if disabled || units_for_cycle.len() < 2 {
                                return;
                            }
                            let t_now = motion_now(cx);
                            let pos = units_for_cycle
                                .iter()
                                .position(|u| u == &cur_u_for_cycle)
                                .unwrap_or(0);
                            let next_u = units_for_cycle[(pos + 1) % units_for_cycle.len()].clone();
                            int_cycle.update(cx, |s, _| {
                                s.previous_unit = Some(cur_u_for_cycle.clone());
                                s.uncontrolled_unit = next_u.clone();
                                s.unit_changed_at_secs = t_now;
                            });
                            if let Some(cb) = &on_u_change {
                                cb(&next_u, window, cx);
                            }
                            window.refresh();
                        })
                        .min_w(px(18.0))
                        .h(px(22.0))
                        .px(px(4.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(6.0))
                        .text_size(Typography::TEXT_XS)
                        .text_color(colors.text_muted)
                        .when(!disabled, |this| {
                            this.cursor_pointer()
                                .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                        })
                        .child(unit_text_slot)
                        .into_any_element(),
                )
            } else {
                Some(
                    div()
                        .min_w(px(18.0))
                        .h(px(22.0))
                        .px(px(4.0))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(Typography::TEXT_XS)
                        .text_color(colors.text_muted)
                        .child(unit_text_slot)
                        .into_any_element(),
                )
            }
        } else {
            None
        };

        // Floating speed multiplier tag (`×10` / `×0.1`) when `Shift` or `Alt` is held while scrubbing.
        let multiplier_text: Option<SharedString> = match snap.modifier {
            Some(ScrubModifier::Coarse) => Some(SharedString::from(format!(
                "×{}",
                format_scrub_number(coarse / step, 2)
            ))),
            Some(ScrubModifier::Fine) => Some(SharedString::from(format!(
                "×{}",
                format_scrub_number(fine / step, 3)
            ))),
            None => None,
        };
        let show_tag = snap.scrubbing && multiplier_text.is_some();
        let tag_op = arc_transition(
            (self.id.clone(), "tag-op"),
            if show_tag { 1.0 } else { 0.0 },
            motion.duration.instant,
            motion.ease.standard,
            window,
            cx,
        );
        let tag_y = if reduced {
            0.0
        } else {
            arc_spring(
                (self.id.clone(), "tag-y"),
                if show_tag { 0.0 } else { 4.0 },
                motion.spring.snappy,
                window,
                cx,
            )
        };

        let tag_el = if tag_op > 0.01 {
            let txt = multiplier_text.unwrap_or_else(|| "×10".into());
            Some(
                deferred(
                    div()
                        .absolute()
                        .bottom_full()
                        .left(px(6.0))
                        .mb(px(6.0 - tag_y))
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(Radii::PILL)
                        .bg(colors.foreground)
                        .text_color(colors.background)
                        .text_size(Typography::TEXT_XS)
                        .opacity(tag_op)
                        .child(txt),
                )
                .with_priority(25),
            )
        } else {
            None
        };

        // Keyboard handling (`ArrowUp` / `ArrowDown` with `Shift` / `Alt`, `Enter` to evaluate
        // arithmetic expression, `Escape` to cancel scrub or revert draft).
        let int_root_hover = internal.clone();
        let int_key = internal.clone();
        let int_field_click = internal.clone();
        let units_for_key = unit_list;
        let cur_u_for_key = current_unit;
        let on_change_key = self.on_value_change.clone();
        let on_u_change_key = self.on_unit_change.clone();
        let focus_handle = snap.focus_handle.clone();
        let focus_for_click = snap.focus_handle.clone();
        let formatted_for_click = formatted_current.clone();
        let value_input_id = ElementId::NamedChild(self.id.clone().into(), "value-input".into());
        let shown_text: SharedString = if is_input_focused {
            SharedString::from(snap.draft.clone())
        } else {
            formatted_current.clone()
        };
        let caret_color = colors.control_fill;
        let select_bg = oklab_mix(colors.control_fill, shell_bg, 0.22);

        div()
            .id(self.id)
            .test_support()
            .role(Role::SpinButton)
            .track_focus(&focus_handle)
            .relative()
            .when_some(self.width, |this, w| this.w(w))
            .when(self.width.is_none(), |this| this.w(px(148.0)))
            .h(shell_h)
            .flex()
            .flex_row()
            .items_center()
            .opacity(if disabled { 0.5 } else { 1.0 })
            .on_hover(move |hovered, window, cx| {
                int_root_hover.update(cx, |s, _| s.root_hovered = *hovered);
                window.refresh();
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if disabled {
                    return;
                }
                let t_now = motion_now(cx);

                match event.keystroke.key.as_str() {
                    "escape" => {
                        if int_key.read(cx).scrubbing {
                            let restore_v = int_key.read(cx).start_value;
                            let fmt = format_scrub_number(restore_v, places);
                            int_key.update(cx, |s, _| {
                                s.uncontrolled_value = restore_v;
                                s.draft = fmt;
                                s.select_all = false;
                                s.pressing = false;
                                s.scrubbing = false;
                                s.strain_target = 0.0;
                                s.modifier = None;
                            });
                            if let Some(cb) = &on_change_key {
                                cb(&restore_v, window, cx);
                            }
                            window.refresh();
                        } else {
                            int_key.update(cx, |s, _| {
                                s.draft = formatted_current.to_string();
                                s.select_all = true;
                            });
                            window.refresh();
                        }
                    }
                    "enter" => {
                        let raw_text = int_key.read(cx).draft.clone();
                        if let Some((parsed_val, parsed_unit)) =
                            evaluate_scrub_expression(&raw_text, &units_for_key)
                        {
                            let next_v =
                                constrain_scrub_value(parsed_val, min_v, max_v, places, can_wrap);
                            let fmt = format_scrub_number(next_v, places);
                            let hit_dir = if !can_wrap && parsed_val > max_v {
                                1
                            } else if !can_wrap && parsed_val < min_v {
                                -1
                            } else {
                                0
                            };
                            int_key.update(cx, |s, _| {
                                s.uncontrolled_value = next_v;
                                s.draft = fmt;
                                s.select_all = true;
                                if hit_dir != 0 {
                                    s.bump_direction = hit_dir;
                                    s.bump_at_secs = t_now;
                                }
                                if let Some(ref u) = parsed_unit
                                    && u != &s.uncontrolled_unit
                                {
                                    s.previous_unit = Some(s.uncontrolled_unit.clone());
                                    s.uncontrolled_unit = u.clone();
                                    s.unit_changed_at_secs = t_now;
                                }
                            });
                            if let Some(ref u) = parsed_unit
                                && u != &cur_u_for_key
                                && let Some(cb_u) = &on_u_change_key
                            {
                                cb_u(u, window, cx);
                            }
                            if (next_v - current).abs() > 1e-9
                                && let Some(cb) = &on_change_key
                            {
                                cb(&next_v, window, cx);
                            }
                        } else {
                            int_key.update(cx, |s, _| {
                                s.invalid_until_secs = t_now + 0.90;
                                s.bump_direction = -1;
                                s.bump_at_secs = t_now;
                                s.draft = formatted_current.to_string();
                                s.select_all = true;
                            });
                        }
                        window.refresh();
                    }
                    "up" | "arrowup" | "down" | "arrowdown" => {
                        let dir: f64 = if matches!(event.keystroke.key.as_str(), "up" | "arrowup") {
                            1.0
                        } else {
                            -1.0
                        };
                        let shift = event.keystroke.modifiers.shift;
                        let alt = event.keystroke.modifiers.alt;
                        let amount = if shift {
                            coarse
                        } else if alt {
                            fine
                        } else {
                            step
                        };
                        if !can_wrap
                            && ((dir > 0.0 && current >= max_v) || (dir < 0.0 && current <= min_v))
                        {
                            int_key.update(cx, |s, _| {
                                s.bump_direction = dir as i8;
                                s.bump_at_secs = t_now;
                            });
                            window.refresh();
                            return;
                        }
                        let snapped = if shift {
                            let grid = if dir > 0.0 {
                                (current / amount + 1e-9).floor() + 1.0
                            } else {
                                (current / amount - 1e-9).ceil() - 1.0
                            };
                            grid * amount
                        } else {
                            current + dir * amount
                        };
                        let next_v = constrain_scrub_value(snapped, min_v, max_v, places, can_wrap);
                        let fmt = format_scrub_number(next_v, places);
                        int_key.update(cx, |s, _| {
                            s.uncontrolled_value = next_v;
                            s.draft = fmt;
                            s.select_all = true;
                        });
                        if (next_v - current).abs() > 1e-9
                            && let Some(cb) = &on_change_key
                        {
                            cb(&next_v, window, cx);
                        }
                        window.refresh();
                    }
                    "backspace" | "delete" => {
                        int_key.update(cx, |s, _| {
                            if s.select_all {
                                s.draft.clear();
                                s.select_all = false;
                            } else {
                                s.draft.pop();
                            }
                        });
                        window.refresh();
                    }
                    "a" if event.keystroke.modifiers.control
                        || event.keystroke.modifiers.platform =>
                    {
                        int_key.update(cx, |s, _| {
                            if !s.draft.is_empty() {
                                s.select_all = true;
                            }
                        });
                        window.refresh();
                    }
                    "v" if event.keystroke.modifiers.control
                        || event.keystroke.modifiers.platform =>
                    {
                        let pasted = cx
                            .read_from_clipboard()
                            .and_then(|item| item.text())
                            .unwrap_or_default();
                        let trimmed = pasted.trim();
                        if !trimmed.is_empty() {
                            int_key.update(cx, |s, _| {
                                if s.select_all {
                                    s.draft = trimmed.to_string();
                                    s.select_all = false;
                                } else {
                                    s.draft.push_str(trimmed);
                                }
                            });
                            window.refresh();
                        }
                    }
                    k => {
                        let ch_opt = event
                            .keystroke
                            .key_char
                            .as_deref()
                            .and_then(|kc| {
                                (kc.chars().count() == 1)
                                    .then(|| kc.chars().next())
                                    .flatten()
                            })
                            .or_else(|| {
                                (k.chars().count() == 1).then(|| k.chars().next()).flatten()
                            });
                        if let Some(ch) = ch_opt
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.platform
                            && (ch.is_ascii_alphanumeric()
                                || matches!(
                                    ch,
                                    '.' | '+' | '-' | '*' | '/' | '(' | ')' | '%' | '°' | ' '
                                ))
                        {
                            int_key.update(cx, |s, _| {
                                if s.select_all {
                                    s.draft.clear();
                                    s.select_all = false;
                                }
                                s.draft.push(ch);
                            });
                            window.refresh();
                        }
                    }
                }
            })
            .child(
                // Background `.shell` that stretches past limits without distorting the text.
                // Painted via canvas with `with_content_mask` so the fill bar shares the exact
                // rounded corners of the shell and sits underneath the 1px shell border.
                canvas(
                    |_, _, _| {},
                    move |rect, _, window, _| {
                        let shell_corners = Corners::all(shell_radius);
                        window.paint_quad(quad(
                            rect,
                            shell_corners,
                            shell_bg,
                            Edges::default(),
                            Hsla::transparent_black(),
                            gpui_kit::BorderStyle::Solid,
                        ));
                        if show_track && fill_fraction > 0.001 {
                            let fill_w = f32::from(rect.size.width) * fill_fraction.clamp(0.0, 1.0);
                            if fill_w > 0.5 {
                                let mask = gpui_kit::ContentMask {
                                    bounds: Bounds {
                                        origin: rect.origin,
                                        size: size(px(fill_w), rect.size.height),
                                    },
                                };
                                window.with_content_mask(Some(mask), |window| {
                                    window.paint_quad(quad(
                                        rect,
                                        shell_corners,
                                        fill_tint,
                                        Edges::default(),
                                        Hsla::transparent_black(),
                                        gpui_kit::BorderStyle::Solid,
                                    ));
                                });
                            }
                        }
                        window.paint_quad(quad(
                            rect,
                            shell_corners,
                            Hsla::transparent_black(),
                            Edges::all(px(1.0)),
                            shell_border,
                            gpui_kit::BorderStyle::Solid,
                        ));
                    },
                )
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(-stretch_left))
                .right(px(-stretch_right)),
            )
            .child(handle_el)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .pr(px(10.0))
                    .ml(px(lean_x))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .id(value_input_id)
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .pl(px(4.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .overflow_hidden()
                            .text_size(font_sz)
                            .text_color(colors.foreground)
                            .when(!disabled, |this| {
                                this.cursor_text().on_mouse_down(
                                    MouseButton::Left,
                                    move |_, window, cx| {
                                        let already_focused = focus_for_click.is_focused(window);
                                        window.focus(&focus_for_click, cx);
                                        int_field_click.update(cx, |s, _| {
                                            if !already_focused {
                                                s.was_focused = true;
                                                s.draft = formatted_for_click.to_string();
                                                s.select_all = true;
                                            } else {
                                                s.select_all = !s.select_all;
                                            }
                                        });
                                        window.refresh();
                                    },
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .px(px(2.0))
                                    .rounded(px(4.0))
                                    .when(
                                        is_input_focused
                                            && snap.select_all
                                            && !shown_text.is_empty(),
                                        |this| this.bg(select_bg),
                                    )
                                    .child(shown_text)
                                    .when(is_input_focused && !snap.select_all, |this| {
                                        this.child(
                                            div().ml(px(1.0)).w(px(1.5)).h(px(14.0)).child(
                                                canvas(
                                                    |_, _, _| {},
                                                    move |rect, _, window, _| {
                                                        window.paint_quad(quad(
                                                            Bounds {
                                                                origin: point(
                                                                    rect.origin.x,
                                                                    rect.origin.y,
                                                                ),
                                                                size: size(
                                                                    px(1.5),
                                                                    rect.size.height,
                                                                ),
                                                            },
                                                            Corners::all(px(0.75)),
                                                            caret_color,
                                                            Edges::default(),
                                                            Hsla::transparent_black(),
                                                            gpui_kit::BorderStyle::Solid,
                                                        ));
                                                    },
                                                )
                                                .size_full(),
                                            ),
                                        )
                                    }),
                            ),
                    )
                    .when_some(unit_el, |this, u| this.child(u)),
            )
            .when_some(tag_el, |this, tag| this.child(tag))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_scrub_expression_parses_arithmetic_parentheses_and_units() {
        let units: Vec<SharedString> = vec!["px".into(), "%".into(), "deg".into()];

        let (v1, u1) = evaluate_scrub_expression("12 * 2", &units).expect("valid product");
        assert!((v1 - 24.0).abs() < 1e-6);
        assert_eq!(u1, None);

        let (v2, u2) =
            evaluate_scrub_expression("(100 - 24) / 2 %", &units).expect("valid paren + unit");
        assert!((v2 - 38.0).abs() < 1e-6);
        assert_eq!(u2, Some(SharedString::from("%")));

        // Degree symbol alias `°` -> `deg`
        let (v3, u3) = evaluate_scrub_expression("45° * 2", &units).expect("degree alias");
        assert!((v3 - 90.0).abs() < 1e-6);
        assert_eq!(u3, Some(SharedString::from("deg")));

        // Unknown unit or invalid syntax returns None
        assert!(evaluate_scrub_expression("50vw", &units).is_none());
        assert!(evaluate_scrub_expression("10 / 0", &units).is_none());
        assert!(evaluate_scrub_expression("(10 + 2", &units).is_none());
    }

    #[test]
    fn scrub_input_rubber_approaches_12px_limit() {
        assert!(scrub_input_rubber(0.0, 12.0).abs() < 1e-5);
        let r18 = scrub_input_rubber(18.0, 12.0);
        let r90 = scrub_input_rubber(90.0, 12.0);
        assert!(r18 > 4.0 && r18 < 12.0);
        assert!(r90 > r18 && r90 < 12.0);
    }

    #[test]
    fn constrain_scrub_value_wraps_angles_and_clamps_linear_ranges() {
        assert!((constrain_scrub_value(370.0, 0.0, 360.0, 0, true) - 10.0).abs() < 1e-6);
        assert!((constrain_scrub_value(-15.0, 0.0, 360.0, 0, true) - 345.0).abs() < 1e-6);
        assert!((constrain_scrub_value(120.0, 0.0, 100.0, 0, false) - 100.0).abs() < 1e-6);
    }
}
