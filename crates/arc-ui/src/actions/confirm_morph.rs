//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/confirm-morph/confirm-morph.tsx` & `.module.css`
//!
//! P5 Component #4: `confirm-morph`
//!
//! - An in-place morphing pill button for destructive or important actions:
//!   - `Idle`: neutral pill trigger (`ControlHeights::SM = 36px`, `Radii::PILL`, `surface_raised`,
//!     `1px border`, `Shadows::resting`).
//!   - `Confirming`: expands in place on `motion.spring.morph` (growing) / `motion.spring.smooth`
//!     (shrinking) to reveal an inline prompt, `Cancel`, and `Confirm` (`28px` inner pill).
//!   - Three confirmation modes (`ConfirmMorphMode`):
//!     - `Press`: confirms on a press (after `280ms` `CONFIRM_MORPH_ARM_SECS` guard against the
//!       opening click's tail).
//!     - `Hold`: requires holding the inner confirm pill for `hold_duration_ms` (default `1000ms`),
//!       filling from left to right and flipping text colour at the advancing clip edge; releasing
//!       early rewinds on `spring.smooth`.
//!     - `Countdown`: transitions to the `Counting` face with a draining SVG circular ring and
//!       tabular countdown seconds that `Cancel` or `Escape` can still abort.
//!   - `Pending`: spinning arc loader + `pending_label` (or `undoing_label` while undoing).
//!   - `Done`: popping success disc (`spring.snappy`) + self-drawing checkmark (`140ms` delay +
//!     `300ms` `ease.enter`) + optional `Undo` button.
//!   - `Error`: danger alert icon + `error_label` + `Retry` button.
//!   - Auto-return timeouts (`confirm_timeout_ms = 6000`, `result_timeout_ms = 5000`) pause while
//!     the pointer rests on the control.

use std::{cell::RefCell, f32::consts::TAU, rc::Rc};

use arc_motion::{
    CubicBezier, PathPoint, PolylinePath, arc_spring, arc_spring_with_options, is_reduced_motion,
    motion_now, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, ControlHeights, Radii, Shadows, Typography, oklab_mix};
use gpui_kit::{
    AnyElement, App, Bounds, ContentMask, Corners, Edges, ElementId, FocusHandle, IntoElement,
    KeyDownEvent, KeyUpEvent, MouseButton, ParentElement, PathBuilder, RenderOnce, Role,
    SharedString, Styled, TestSupportExt as _, Window, assets::IconName, base::StyledExt as _,
    canvas, div, point, prelude::*, px, quad, svg,
};

type SimpleCallback = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type StateChangeCallback = Rc<dyn Fn(&ConfirmMorphState, &mut Window, &mut App)>;

/// Guard window (`280ms`) after opening the question so the tail of the opening press cannot
/// accidentally answer `Confirm`.
pub const CONFIRM_MORPH_ARM_SECS: f64 = 0.280;

/// Lifecycle state of [`ConfirmMorph`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ConfirmMorphState {
    #[default]
    Idle,
    Confirming,
    Pending,
    Done,
    Error,
}

/// How the confirmation question is answered inside [`ConfirmMorph`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ConfirmMorphMode {
    #[default]
    Press,
    Hold,
    Countdown,
}

/// Visual tone of the inner `Confirm` action inside [`ConfirmMorph`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ConfirmMorphTone {
    #[default]
    Danger,
    Neutral,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FaceKey {
    Idle,
    Confirming,
    Counting,
    Pending,
    Done,
    Error,
}

/// Computes the countdown ring progress (`0.0..=1.0`, draining from `1.0 -> 0.0`) and the displayed
/// tabular integer seconds (`1..=total_seconds`).
#[inline]
pub fn confirm_morph_countdown_metrics(elapsed_secs: f64, total_seconds: u32) -> (f32, u32, bool) {
    let total = (total_seconds.max(1)) as f64;
    let remaining_ratio = (1.0 - elapsed_secs.max(0.0) / total).clamp(0.0, 1.0);
    let secs = (remaining_ratio * total).ceil().max(1.0) as u32;
    let finished = elapsed_secs >= total;
    (remaining_ratio as f32, secs, finished)
}

/// Computes `(disc_scale, disc_opacity, tick_draw_progress)` for the `Done` face's self-drawing
/// success badge (`140ms` delay + `300ms` `ease.enter`).
pub fn confirm_morph_done_check_sample(elapsed_secs: f64, reduced: bool) -> (f32, f32, f32) {
    if reduced {
        return (1.0, 1.0, 1.0);
    }
    let disc_op = (elapsed_secs / 0.12).clamp(0.0, 1.0) as f32;
    let disc_t = (elapsed_secs / 0.24).clamp(0.0, 1.0) as f32;
    let disc_scale = 0.5 + 0.5 * CubicBezier::new(0.22, 1.0, 0.36, 1.0).sample(disc_t);

    let tick_delay = 0.14;
    let tick_dur = 0.30;
    let tick_progress = if elapsed_secs <= tick_delay {
        0.0
    } else {
        let t = ((elapsed_secs - tick_delay) / tick_dur).clamp(0.0, 1.0) as f32;
        CubicBezier::new(0.22, 1.0, 0.36, 1.0).sample(t)
    };
    (disc_scale, disc_op, tick_progress)
}

#[derive(Clone)]
struct ConfirmMorphInternal {
    uncontrolled_state: ConfirmMorphState,
    last_state: ConfirmMorphState,
    state_entered_at: f64,
    asked_at: f64,
    counting: bool,
    counting_started_at: f64,
    working_undo: bool,
    auto_pending_until: Option<f64>,
    holding: bool,
    hold_started_at: f64,
    hold_start_progress: f32,
    hold_rewind_progress: f32,
    hovered: bool,
    pause_accumulated_secs: f64,
    pause_started_at: Option<f64>,
    measured_face_width: f32,
    last_face_key: FaceKey,
    growing: bool,
    focus_handle: FocusHandle,
}

impl ConfirmMorphInternal {
    fn new(initial: ConfirmMorphState, now: f64, focus_handle: FocusHandle) -> Self {
        Self {
            uncontrolled_state: initial,
            last_state: initial,
            state_entered_at: now,
            asked_at: now - 10.0,
            counting: false,
            counting_started_at: now,
            working_undo: false,
            auto_pending_until: None,
            holding: false,
            hold_started_at: now,
            hold_start_progress: 0.0,
            hold_rewind_progress: 0.0,
            hovered: false,
            pause_accumulated_secs: 0.0,
            pause_started_at: None,
            measured_face_width: 0.0,
            last_face_key: match initial {
                ConfirmMorphState::Idle => FaceKey::Idle,
                ConfirmMorphState::Confirming => FaceKey::Confirming,
                ConfirmMorphState::Pending => FaceKey::Pending,
                ConfirmMorphState::Done => FaceKey::Done,
                ConfirmMorphState::Error => FaceKey::Error,
            },
            growing: true,
            focus_handle,
        }
    }

    fn transition_to(&mut self, next: ConfirmMorphState, now: f64) {
        if next != ConfirmMorphState::Confirming {
            self.counting = false;
            self.holding = false;
            self.hold_start_progress = 0.0;
            self.hold_rewind_progress = 0.0;
        }
        if next == ConfirmMorphState::Confirming {
            self.asked_at = now;
        }
        self.uncontrolled_state = next;
        self.last_state = next;
        self.state_entered_at = now;
        self.pause_accumulated_secs = 0.0;
        self.pause_started_at = if self.hovered { Some(now) } else { None };
    }

    fn active_elapsed_secs(&self, now: f64) -> f64 {
        let current_pause = self
            .pause_started_at
            .map(|start| (now - start).max(0.0))
            .unwrap_or(0.0);
        (now - self.state_entered_at - self.pause_accumulated_secs - current_pause).max(0.0)
    }
}

/// In-place morphing confirmation pill (`confirm-morph`).
#[derive(IntoElement)]
pub struct ConfirmMorph {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    prompt: Option<SharedString>,
    confirm_label: SharedString,
    cancel_label: SharedString,
    pending_label: SharedString,
    done_label: SharedString,
    error_label: SharedString,
    retry_label: SharedString,
    undo_label: SharedString,
    undoing_label: SharedString,
    countdown_label: Option<SharedString>,
    tone: ConfirmMorphTone,
    confirm_mode: ConfirmMorphMode,
    hold_duration_ms: u64,
    countdown_secs: u32,
    pending_duration_ms: u64,
    simulate_error: bool,
    confirm_timeout_ms: u64,
    result_timeout_ms: u64,
    state: Option<ConfirmMorphState>,
    default_state: ConfirmMorphState,
    disabled: bool,
    on_confirm: Option<SimpleCallback>,
    on_undo: Option<SimpleCallback>,
    on_cancel: Option<SimpleCallback>,
    on_state_change: Option<StateChangeCallback>,
}

impl ConfirmMorph {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            prompt: None,
            confirm_label: SharedString::from("Delete"),
            cancel_label: SharedString::from("Cancel"),
            pending_label: SharedString::from("Deleting"),
            done_label: SharedString::from("Deleted"),
            error_label: SharedString::from("Couldn't finish"),
            retry_label: SharedString::from("Retry"),
            undo_label: SharedString::from("Undo"),
            undoing_label: SharedString::from("Restoring"),
            countdown_label: None,
            tone: ConfirmMorphTone::Danger,
            confirm_mode: ConfirmMorphMode::Press,
            hold_duration_ms: 1000,
            countdown_secs: 3,
            pending_duration_ms: 0,
            simulate_error: false,
            confirm_timeout_ms: 6000,
            result_timeout_ms: 5000,
            state: None,
            default_state: ConfirmMorphState::Idle,
            disabled: false,
            on_confirm: None,
            on_undo: None,
            on_cancel: None,
            on_state_change: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn prompt(mut self, prompt: impl Into<SharedString>) -> Self {
        self.prompt = Some(prompt.into());
        self
    }

    pub fn confirm_label(mut self, label: impl Into<SharedString>) -> Self {
        self.confirm_label = label.into();
        self
    }

    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = label.into();
        self
    }

    pub fn pending_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pending_label = label.into();
        self
    }

    pub fn done_label(mut self, label: impl Into<SharedString>) -> Self {
        self.done_label = label.into();
        self
    }

    pub fn error_label(mut self, label: impl Into<SharedString>) -> Self {
        self.error_label = label.into();
        self
    }

    pub fn retry_label(mut self, label: impl Into<SharedString>) -> Self {
        self.retry_label = label.into();
        self
    }

    pub fn undo_label(mut self, label: impl Into<SharedString>) -> Self {
        self.undo_label = label.into();
        self
    }

    pub fn undoing_label(mut self, label: impl Into<SharedString>) -> Self {
        self.undoing_label = label.into();
        self
    }

    pub fn countdown_label(mut self, label: impl Into<SharedString>) -> Self {
        self.countdown_label = Some(label.into());
        self
    }

    pub fn tone(mut self, tone: ConfirmMorphTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn confirm_mode(mut self, mode: ConfirmMorphMode) -> Self {
        self.confirm_mode = mode;
        self
    }

    pub fn hold_duration_ms(mut self, ms: u64) -> Self {
        self.hold_duration_ms = ms.max(100);
        self
    }

    pub fn countdown(mut self, seconds: u32) -> Self {
        self.countdown_secs = seconds.max(1);
        self
    }

    /// Optional simulated async pending duration (`ms`) before transitioning to `Done` or `Error`.
    pub fn pending_duration_ms(mut self, ms: u64) -> Self {
        self.pending_duration_ms = ms;
        self
    }

    /// When `true`, completing the pending phase lands on `ConfirmMorphState::Error` with `Retry`.
    pub fn simulate_error(mut self, simulate_error: bool) -> Self {
        self.simulate_error = simulate_error;
        self
    }

    pub fn confirm_timeout_ms(mut self, ms: u64) -> Self {
        self.confirm_timeout_ms = ms;
        self
    }

    pub fn result_timeout_ms(mut self, ms: u64) -> Self {
        self.result_timeout_ms = ms;
        self
    }

    pub fn state(mut self, state: ConfirmMorphState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn default_state(mut self, state: ConfirmMorphState) -> Self {
        self.default_state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_confirm(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(callback));
        self
    }

    pub fn on_undo(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_undo = Some(Rc::new(callback));
        self
    }

    pub fn on_cancel(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(callback));
        self
    }

    pub fn on_state_change(
        mut self,
        callback: impl Fn(&ConfirmMorphState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_state_change = Some(Rc::new(callback));
        self
    }
}

fn estimate_face_width(
    face_key: FaceKey,
    component: &ConfirmMorph,
    prompt: &str,
    countdown_label: &str,
    pending_label: &str,
) -> f32 {
    let ConfirmMorph {
        label,
        icon,
        cancel_label,
        confirm_label,
        done_label,
        on_undo,
        undo_label,
        error_label,
        retry_label,
        ..
    } = component;
    let has_icon = icon.is_some();
    let has_undo = on_undo.is_some();
    let text_w = |s: &str| -> f32 {
        s.chars()
            .map(|c| if c.is_ascii() { 7.8 } else { 14.0 })
            .sum::<f32>()
    };
    match face_key {
        FaceKey::Idle => {
            let icon_w = if has_icon { 24.0 } else { 0.0 };
            (30.0 + icon_w + text_w(label)).max(72.0)
        }
        FaceKey::Confirming => {
            let prompt_w = (20.0 + text_w(prompt)).min(256.0);
            let cancel_w = 24.0 + text_w(cancel_label);
            let confirm_w = 24.0 + text_w(confirm_label);
            prompt_w + cancel_w + confirm_w + 16.0
        }
        FaceKey::Counting => {
            let status_w = 18.0 + 16.0 + 8.0 + text_w(countdown_label) + 18.0;
            let cancel_w = 24.0 + text_w(cancel_label);
            status_w + cancel_w + 12.0
        }
        FaceKey::Pending => 28.0 + 16.0 + 8.0 + text_w(pending_label) + 8.0,
        FaceKey::Done => {
            let base = 22.0 + 18.0 + 8.0 + text_w(done_label);
            if has_undo {
                base + 24.0 + text_w(undo_label) + 12.0
            } else {
                base + 14.0
            }
        }
        FaceKey::Error => {
            let base = 22.0 + 16.0 + 8.0 + text_w(error_label);
            base + 24.0 + text_w(retry_label) + 12.0
        }
    }
}

impl RenderOnce for ConfirmMorph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let initial_state = self.state.unwrap_or(self.default_state);
        let state_cell = window
            .use_keyed_state(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("cm-state")),
                cx,
                |_, cx| {
                    // 事件闭包与后续帧共享同一份状态，不能 clone RefCell 的内部值。
                    Rc::new(RefCell::new(ConfirmMorphInternal::new(
                        initial_state,
                        now,
                        cx.focus_handle(),
                    )))
                },
            )
            .read(cx)
            .clone();

        let is_controlled = self.state.is_some();
        let mut current_state = self
            .state
            .unwrap_or_else(|| state_cell.borrow().uncontrolled_state);

        // Sync controlled prop changes
        let prev_state = state_cell.borrow().last_state;
        if current_state != prev_state {
            state_cell.borrow_mut().transition_to(current_state, now);
        }

        // Check active timers: countdown completion, hold completion, simulated pending, and auto-return timeouts
        let mut fire_confirm = false;
        let mut fire_undo = false;
        let mut fire_cancel = false;
        let mut notify_state: Option<ConfirmMorphState> = None;

        {
            let mut st = state_cell.borrow_mut();

            // 1. Hold mode progression while holding Confirm button
            if current_state == ConfirmMorphState::Confirming
                && self.confirm_mode == ConfirmMorphMode::Hold
                && st.holding
            {
                let hold_dur_secs = (self.hold_duration_ms as f64 / 1000.0).max(0.1);
                let elapsed = (now - st.hold_started_at).max(0.0);
                let remaining_span =
                    ((1.0 - st.hold_start_progress) as f64 * hold_dur_secs).max(1e-4);
                let p =
                    (st.hold_start_progress + (elapsed / remaining_span) as f32).clamp(0.0, 1.0);
                st.hold_rewind_progress = p;
                if p >= 1.0 - 1e-4 {
                    st.holding = false;
                    st.working_undo = false;
                    if self.pending_duration_ms > 0 {
                        let next = ConfirmMorphState::Pending;
                        st.transition_to(next, now);
                        st.auto_pending_until =
                            Some(now + self.pending_duration_ms as f64 / 1000.0);
                        current_state = next;
                        notify_state = Some(next);
                    } else {
                        let next = if self.simulate_error {
                            ConfirmMorphState::Error
                        } else {
                            ConfirmMorphState::Done
                        };
                        st.transition_to(next, now);
                        current_state = next;
                        notify_state = Some(next);
                        if !self.simulate_error {
                            fire_confirm = true;
                        }
                    }
                } else {
                    window.request_animation_frame();
                }
            }

            // 2. Countdown mode progression
            if current_state == ConfirmMorphState::Confirming && st.counting {
                let elapsed = (now - st.counting_started_at).max(0.0);
                let (_, _, finished) =
                    confirm_morph_countdown_metrics(elapsed, self.countdown_secs);
                if finished {
                    st.counting = false;
                    st.working_undo = false;
                    if self.pending_duration_ms > 0 {
                        let next = ConfirmMorphState::Pending;
                        st.transition_to(next, now);
                        st.auto_pending_until =
                            Some(now + self.pending_duration_ms as f64 / 1000.0);
                        current_state = next;
                        notify_state = Some(next);
                    } else {
                        let next = if self.simulate_error {
                            ConfirmMorphState::Error
                        } else {
                            ConfirmMorphState::Done
                        };
                        st.transition_to(next, now);
                        current_state = next;
                        notify_state = Some(next);
                        if !self.simulate_error {
                            fire_confirm = true;
                        }
                    }
                } else {
                    window.request_animation_frame();
                }
            }

            // 3. Simulated async pending completion
            if current_state == ConfirmMorphState::Pending {
                window.request_animation_frame();
                if let Some(until) = st.auto_pending_until
                    && now >= until
                {
                    st.auto_pending_until = None;
                    if st.working_undo {
                        let next = ConfirmMorphState::Idle;
                        st.transition_to(next, now);
                        current_state = next;
                        notify_state = Some(next);
                        fire_undo = true;
                    } else if self.simulate_error {
                        let next = ConfirmMorphState::Error;
                        st.transition_to(next, now);
                        current_state = next;
                        notify_state = Some(next);
                    } else {
                        let next = ConfirmMorphState::Done;
                        st.transition_to(next, now);
                        current_state = next;
                        notify_state = Some(next);
                        fire_confirm = true;
                    }
                }
            }

            // 4. Inactivity timeout (pauses while hovered)
            let timeout_ms =
                if current_state == ConfirmMorphState::Confirming && !st.counting && !st.holding {
                    self.confirm_timeout_ms
                } else if current_state == ConfirmMorphState::Done
                    || current_state == ConfirmMorphState::Error
                {
                    self.result_timeout_ms
                } else {
                    0
                };

            if timeout_ms > 0 && !st.hovered {
                let timeout_secs = timeout_ms as f64 / 1000.0;
                let active_elapsed = st.active_elapsed_secs(now);
                if active_elapsed >= timeout_secs {
                    if current_state == ConfirmMorphState::Confirming {
                        fire_cancel = true;
                    }
                    let next = ConfirmMorphState::Idle;
                    st.transition_to(next, now);
                    current_state = next;
                    notify_state = Some(next);
                } else {
                    window.request_animation_frame();
                }
            }
        }

        if fire_confirm && let Some(cb) = self.on_confirm.clone() {
            window.defer(cx, move |window, cx| {
                cb(&(), window, cx);
            });
        }
        if fire_undo && let Some(cb) = self.on_undo.clone() {
            window.defer(cx, move |window, cx| {
                cb(&(), window, cx);
            });
        }
        if fire_cancel && let Some(cb) = self.on_cancel.clone() {
            window.defer(cx, move |window, cx| {
                cb(&(), window, cx);
            });
        }
        if let Some(next_st) = notify_state
            && let Some(cb) = self.on_state_change.clone()
        {
            window.defer(cx, move |window, cx| {
                cb(&next_st, window, cx);
            });
        }

        let shown_prompt = self
            .prompt
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}?", self.label)));
        let shown_countdown = self
            .countdown_label
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{} in", self.pending_label)));

        let (
            counting,
            counting_started_at,
            working_undo,
            holding,
            hold_rewind_progress,
            state_entered_at,
            focus_handle,
        ) = {
            let st = state_cell.borrow();
            (
                st.counting,
                st.counting_started_at,
                st.working_undo,
                st.holding,
                st.hold_rewind_progress,
                st.state_entered_at,
                st.focus_handle.clone(),
            )
        };

        let face_key = if current_state == ConfirmMorphState::Confirming && counting {
            FaceKey::Counting
        } else {
            match current_state {
                ConfirmMorphState::Idle => FaceKey::Idle,
                ConfirmMorphState::Confirming => FaceKey::Confirming,
                ConfirmMorphState::Pending => FaceKey::Pending,
                ConfirmMorphState::Done => FaceKey::Done,
                ConfirmMorphState::Error => FaceKey::Error,
            }
        };

        let active_pending_text = if working_undo {
            &self.undoing_label
        } else {
            &self.pending_label
        };

        let fallback_w = estimate_face_width(
            face_key,
            &self,
            shown_prompt.as_ref(),
            shown_countdown.as_ref(),
            active_pending_text.as_ref(),
        );

        let (target_w, is_growing) = {
            let mut st = state_cell.borrow_mut();
            if st.last_face_key != face_key {
                let prev_w = if st.measured_face_width > 10.0 {
                    st.measured_face_width
                } else {
                    fallback_w
                };
                st.growing = fallback_w >= prev_w;
                st.last_face_key = face_key;
                st.measured_face_width = fallback_w;
            }
            let w = if st.measured_face_width > 10.0 {
                st.measured_face_width
            } else {
                fallback_w
            };
            (w, st.growing)
        };

        // Width spring: `spring.morph` when growing, `spring.smooth` when shrinking
        let width_key =
            ElementId::NamedChild(self.id.clone().into(), SharedString::from("pill-width"));
        let width_spec = if is_growing {
            motion.spring.morph
        } else {
            motion.spring.smooth
        };
        let animated_width = if reduced {
            let _ = arc_spring_with_options(
                width_key,
                target_w,
                SpringOptions::new(width_spec).with_initial_value(target_w),
                window,
                cx,
            );
            target_w
        } else {
            arc_spring_with_options(
                width_key,
                target_w,
                SpringOptions::new(width_spec).with_initial_value(target_w),
                window,
                cx,
            )
            .value
        };

        // Hold fill progress spring (linear while holding, `spring.smooth` rewind on early release)
        let hold_key =
            ElementId::NamedChild(self.id.clone().into(), SharedString::from("hold-fill"));
        let hold_progress = if holding {
            let _ = arc_spring_with_options(
                hold_key,
                hold_rewind_progress,
                SpringOptions::new(motion.spring.smooth).with_initial_value(hold_rewind_progress),
                window,
                cx,
            );
            hold_rewind_progress
        } else if reduced {
            0.0
        } else {
            let sp = arc_spring(hold_key, 0.0, motion.spring.smooth, window, cx).clamp(0.0, 1.0);
            state_cell.borrow_mut().hold_rewind_progress = sp;
            sp
        };

        // Build current face content
        let face_content: AnyElement = match face_key {
            FaceKey::Idle => {
                let click_state = state_cell.clone();
                let on_state_cb = self.on_state_change.clone();
                let is_disabled = self.disabled;
                let fg = if is_disabled {
                    colors.text_muted
                } else {
                    colors.foreground
                };
                let hover_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.05);

                div()
                    .id(ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from("trigger-btn"),
                    ))
                    .test_support()
                    .h_full()
                    .pl(px(14.0))
                    .pr(px(16.0))
                    .rounded(Radii::PILL)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .text_color(fg)
                    .font_medium()
                    .when(!is_disabled, |s| {
                        s.cursor_pointer().hover(move |h| h.bg(hover_bg))
                    })
                    .when_some(self.icon, |s, ic| {
                        s.child(
                            svg()
                                .path(ic.path())
                                .size(px(16.0))
                                .text_color(if is_disabled {
                                    colors.text_muted
                                } else {
                                    colors.text_secondary
                                }),
                        )
                    })
                    .child(self.label.clone())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        if is_disabled {
                            return;
                        }
                        let now_t = motion_now(cx);
                        if !is_controlled {
                            click_state
                                .borrow_mut()
                                .transition_to(ConfirmMorphState::Confirming, now_t);
                        } else {
                            click_state.borrow_mut().asked_at = now_t;
                        }
                        if let Some(cb) = &on_state_cb {
                            cb(&ConfirmMorphState::Confirming, window, cx);
                        }
                        window.refresh();
                    })
                    .into_any_element()
            }
            FaceKey::Confirming => {
                let cancel_state = state_cell.clone();
                let cancel_cb = self.on_cancel.clone();
                let cancel_st_cb = self.on_state_change.clone();
                let sec_hover_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.07);

                let cancel_btn = div()
                    .id(ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from("cancel-btn"),
                    ))
                    .test_support()
                    .h(px(28.0))
                    .px(px(12.0))
                    .rounded(Radii::PILL)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(colors.text_secondary)
                    .font_medium()
                    .hover(move |s| s.bg(sec_hover_bg).text_color(colors.foreground))
                    .child(self.cancel_label.clone())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        let now_t = motion_now(cx);
                        if !is_controlled {
                            cancel_state
                                .borrow_mut()
                                .transition_to(ConfirmMorphState::Idle, now_t);
                        }
                        if let Some(cb) = &cancel_cb {
                            cb(&(), window, cx);
                        }
                        if let Some(cb) = &cancel_st_cb {
                            cb(&ConfirmMorphState::Idle, window, cx);
                        }
                        window.refresh();
                    });

                let (confirm_base_bg, confirm_hover_bg, confirm_base_fg, fill_bg, fill_fg) =
                    match self.tone {
                        ConfirmMorphTone::Danger => (
                            oklab_mix(colors.danger, colors.surface_raised, 0.13),
                            oklab_mix(colors.danger, colors.surface_raised, 0.18),
                            colors.danger,
                            colors.danger,
                            colors.background,
                        ),
                        ConfirmMorphTone::Neutral => (
                            colors.accent,
                            colors.accent_strong,
                            colors.accent_foreground,
                            colors.accent_strong,
                            colors.accent_foreground,
                        ),
                    };

                let confirm_btn = if self.confirm_mode == ConfirmMorphMode::Hold {
                    let down_state = state_cell.clone();
                    let up_state = state_cell.clone();
                    let label_txt = self.confirm_label.clone();
                    let p = hold_progress;

                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from("confirm-hold-btn"),
                        ))
                        .test_support()
                        .relative()
                        .h(px(28.0))
                        .px(px(12.0))
                        .rounded(Radii::PILL)
                        .cursor_pointer()
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .justify_center()
                        .font_medium()
                        .text_color(confirm_base_fg)
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    let r = Corners::all(bounds.size.height * 0.5);
                                    window.paint_quad(quad(
                                        bounds,
                                        r,
                                        confirm_base_bg,
                                        Edges::all(px(0.0)),
                                        gpui_kit::transparent_black(),
                                        gpui_kit::BorderStyle::Solid,
                                    ));
                                    if p > 0.001 {
                                        let clip_w = bounds.size.width * p;
                                        let clip_bounds = Bounds::new(
                                            bounds.origin,
                                            gpui_kit::size(clip_w, bounds.size.height),
                                        );
                                        window.with_content_mask(
                                            Some(ContentMask {
                                                bounds: clip_bounds,
                                            }),
                                            |window| {
                                                window.paint_quad(quad(
                                                    bounds,
                                                    r,
                                                    fill_bg,
                                                    Edges::all(px(0.0)),
                                                    gpui_kit::transparent_black(),
                                                    gpui_kit::BorderStyle::Solid,
                                                ));
                                            },
                                        );
                                    }
                                },
                            )
                            .size_full()
                            .absolute()
                            .top_0()
                            .left_0(),
                        )
                        .child(
                            div()
                                .relative()
                                .text_color(if p > 0.52 { fill_fg } else { confirm_base_fg })
                                .child(label_txt),
                        )
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            let now_t = motion_now(cx);
                            let mut st = down_state.borrow_mut();
                            st.holding = true;
                            st.hold_started_at = now_t;
                            st.hold_start_progress = st.hold_rewind_progress;
                            window.refresh();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            let mut st = up_state.borrow_mut();
                            st.holding = false;
                            window.refresh();
                        })
                        .into_any_element()
                } else {
                    let ans_state = state_cell.clone();
                    let ans_confirm_cb = self.on_confirm.clone();
                    let ans_state_cb = self.on_state_change.clone();
                    let mode = self.confirm_mode;
                    let pending_ms = self.pending_duration_ms;
                    let sim_err = self.simulate_error;

                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from("confirm-btn"),
                        ))
                        .test_support()
                        .h(px(28.0))
                        .px(px(12.0))
                        .rounded(Radii::PILL)
                        .bg(confirm_base_bg)
                        .text_color(confirm_base_fg)
                        .font_medium()
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.bg(confirm_hover_bg))
                        .child(self.confirm_label.clone())
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            let now_t = motion_now(cx);
                            let mut fire_now = false;
                            let mut next_notify = None;
                            {
                                let mut st = ans_state.borrow_mut();
                                if now_t - st.asked_at < CONFIRM_MORPH_ARM_SECS {
                                    return;
                                }
                                if mode == ConfirmMorphMode::Countdown {
                                    st.counting = true;
                                    st.counting_started_at = now_t;
                                } else if pending_ms > 0 {
                                    st.working_undo = false;
                                    let next = ConfirmMorphState::Pending;
                                    if !is_controlled {
                                        st.transition_to(next, now_t);
                                    }
                                    st.auto_pending_until =
                                        Some(now_t + pending_ms as f64 / 1000.0);
                                    next_notify = Some(next);
                                } else {
                                    st.working_undo = false;
                                    let next = if sim_err {
                                        ConfirmMorphState::Error
                                    } else {
                                        ConfirmMorphState::Done
                                    };
                                    if !is_controlled {
                                        st.transition_to(next, now_t);
                                    }
                                    next_notify = Some(next);
                                    if !sim_err {
                                        fire_now = true;
                                    }
                                }
                            }
                            if fire_now && let Some(cb) = &ans_confirm_cb {
                                cb(&(), window, cx);
                            }
                            if let Some(nst) = next_notify
                                && let Some(cb) = &ans_state_cb
                            {
                                cb(&nst, window, cx);
                            }
                            window.refresh();
                        })
                        .into_any_element()
                };

                div()
                    .h_full()
                    .px(px(4.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .pl(px(8.0))
                            .pr(px(8.0))
                            .font_medium()
                            .text_color(colors.foreground)
                            .whitespace_nowrap()
                            .child(shown_prompt),
                    )
                    .child(cancel_btn)
                    .child(confirm_btn)
                    .into_any_element()
            }
            FaceKey::Counting => {
                let elapsed = (now - counting_started_at).max(0.0);
                let (ring_progress, secs, _) =
                    confirm_morph_countdown_metrics(elapsed, self.countdown_secs);
                let ring_track = colors.border;
                let ring_fill = match self.tone {
                    ConfirmMorphTone::Danger => colors.danger,
                    ConfirmMorphTone::Neutral => colors.accent,
                };

                let cancel_state = state_cell.clone();
                let cancel_cb = self.on_cancel.clone();
                let cancel_st_cb = self.on_state_change.clone();
                let sec_hover_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.07);

                div()
                    .h_full()
                    .px(px(4.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .pl(px(8.0))
                            .pr(px(6.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                canvas(
                                    |_, _, _| {},
                                    move |bounds, _, window, _| {
                                        let cx_pt = f32::from(bounds.origin.x)
                                            + f32::from(bounds.size.width) * 0.5;
                                        let cy_pt = f32::from(bounds.origin.y)
                                            + f32::from(bounds.size.height) * 0.5;
                                        let r = 6.25_f32;
                                        let steps = 28;
                                        let mut track_pb = PathBuilder::stroke(px(1.75));
                                        for i in 0..=steps {
                                            let a = (i as f32 / steps as f32) * TAU;
                                            let pt = point(
                                                px(cx_pt + r * a.cos()),
                                                px(cy_pt + r * a.sin()),
                                            );
                                            if i == 0 {
                                                track_pb.move_to(pt);
                                            } else {
                                                track_pb.line_to(pt);
                                            }
                                        }
                                        if let Ok(path) = track_pb.build() {
                                            window.paint_path(path, ring_track);
                                        }

                                        if ring_progress > 0.01 {
                                            let mut fill_pb = PathBuilder::stroke(px(1.75));
                                            let active_steps =
                                                ((steps as f32 * ring_progress).ceil() as usize)
                                                    .max(1);
                                            for i in 0..=active_steps {
                                                let frac =
                                                    (i as f32 / steps as f32).min(ring_progress);
                                                let a = -std::f32::consts::FRAC_PI_2 + frac * TAU;
                                                let pt = point(
                                                    px(cx_pt + r * a.cos()),
                                                    px(cy_pt + r * a.sin()),
                                                );
                                                if i == 0 {
                                                    fill_pb.move_to(pt);
                                                } else {
                                                    fill_pb.line_to(pt);
                                                }
                                            }
                                            if let Ok(path) = fill_pb.build() {
                                                window.paint_path(path, ring_fill);
                                            }
                                        }
                                    },
                                )
                                .w(px(16.0))
                                .h(px(16.0)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .font_medium()
                                    .text_color(colors.text_secondary)
                                    .whitespace_nowrap()
                                    .child(shown_countdown)
                                    .child(
                                        div()
                                            .text_color(colors.foreground)
                                            .child(format!("{secs}")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from("counting-cancel-btn"),
                            ))
                            .test_support()
                            .h(px(28.0))
                            .px(px(12.0))
                            .rounded(Radii::PILL)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(colors.text_secondary)
                            .font_medium()
                            .hover(move |s| s.bg(sec_hover_bg).text_color(colors.foreground))
                            .child(self.cancel_label.clone())
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                let now_t = motion_now(cx);
                                {
                                    let mut st = cancel_state.borrow_mut();
                                    st.counting = false;
                                    if !is_controlled {
                                        st.transition_to(ConfirmMorphState::Idle, now_t);
                                    }
                                }
                                if let Some(cb) = &cancel_cb {
                                    cb(&(), window, cx);
                                }
                                if let Some(cb) = &cancel_st_cb {
                                    cb(&ConfirmMorphState::Idle, window, cx);
                                }
                                window.refresh();
                            }),
                    )
                    .into_any_element()
            }
            FaceKey::Pending => {
                let spin_angle = ((now * TAU as f64 / 0.70) % (TAU as f64)) as f32;
                let spinner_fg = colors.text_secondary;

                div()
                    .h_full()
                    .pl(px(12.0))
                    .pr(px(16.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .font_medium()
                    .text_color(colors.text_secondary)
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                let cx_pt =
                                    f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
                                let cy_pt = f32::from(bounds.origin.y)
                                    + f32::from(bounds.size.height) * 0.5;
                                let r = 6.2_f32;
                                let mut pb = PathBuilder::stroke(px(1.75));
                                let arc_steps = 18;
                                for i in 0..=arc_steps {
                                    let a =
                                        spin_angle + (i as f32 / arc_steps as f32) * (TAU * 0.72);
                                    let pt =
                                        point(px(cx_pt + r * a.cos()), px(cy_pt + r * a.sin()));
                                    if i == 0 {
                                        pb.move_to(pt);
                                    } else {
                                        pb.line_to(pt);
                                    }
                                }
                                if let Ok(path) = pb.build() {
                                    window.paint_path(path, spinner_fg);
                                }
                            },
                        )
                        .w(px(16.0))
                        .h(px(16.0)),
                    )
                    .child(active_pending_text.clone())
                    .into_any_element()
            }
            FaceKey::Done => {
                let elapsed = (now - state_entered_at).max(0.0);
                let (disc_scale, disc_op, tick_p) =
                    confirm_morph_done_check_sample(elapsed, reduced);
                if !reduced && elapsed < 0.46 {
                    window.request_animation_frame();
                }
                let disc_color = colors.success.opacity(disc_op);
                let tick_color = colors.background;

                let has_undo = self.on_undo.is_some();
                let undo_state = state_cell.clone();
                let undo_cb = self.on_undo.clone();
                let undo_st_cb = self.on_state_change.clone();
                let pending_ms = self.pending_duration_ms;
                let sec_hover_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.07);

                div()
                    .h_full()
                    .px(px(4.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .pl(px(8.0))
                            .pr(if has_undo { px(6.0) } else { px(10.0) })
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(
                                canvas(
                                    |_, _, _| {},
                                    move |bounds, _, window, _| {
                                        let cx_pt = f32::from(bounds.origin.x)
                                            + f32::from(bounds.size.width) * 0.5;
                                        let cy_pt = f32::from(bounds.origin.y)
                                            + f32::from(bounds.size.height) * 0.5;
                                        let r = 8.0 * disc_scale;
                                        let disc_bounds = Bounds::new(
                                            point(px(cx_pt - r), px(cy_pt - r)),
                                            gpui_kit::size(px(r * 2.0), px(r * 2.0)),
                                        );
                                        window.paint_quad(quad(
                                            disc_bounds,
                                            Corners::all(px(r)),
                                            disc_color,
                                            Edges::all(px(0.0)),
                                            gpui_kit::transparent_black(),
                                            gpui_kit::BorderStyle::Solid,
                                        ));

                                        if tick_p > 0.01 {
                                            let ox = f32::from(bounds.origin.x);
                                            let oy = f32::from(bounds.origin.y);
                                            let poly = PolylinePath::new(vec![
                                                PathPoint::new(ox + 5.6, oy + 9.3),
                                                PathPoint::new(ox + 7.8, oy + 11.4),
                                                PathPoint::new(ox + 12.4, oy + 6.7),
                                            ]);
                                            let sliced = poly.slice(0.0, tick_p);
                                            if sliced.points.len() >= 2 {
                                                let mut pb = PathBuilder::stroke(px(1.9));
                                                for (i, pt) in sliced.points.iter().enumerate() {
                                                    let gp = point(px(pt.x), px(pt.y));
                                                    if i == 0 {
                                                        pb.move_to(gp);
                                                    } else {
                                                        pb.line_to(gp);
                                                    }
                                                }
                                                if let Ok(path) = pb.build() {
                                                    window.paint_path(path, tick_color);
                                                }
                                            }
                                        }
                                    },
                                )
                                .w(px(18.0))
                                .h(px(18.0)),
                            )
                            .child(self.done_label.clone()),
                    )
                    .when(has_undo, |this| {
                        this.child(
                            div()
                                .id(ElementId::NamedChild(
                                    self.id.clone().into(),
                                    SharedString::from("undo-btn"),
                                ))
                                .test_support()
                                .h(px(28.0))
                                .px(px(12.0))
                                .rounded(Radii::PILL)
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .font_medium()
                                .text_color(colors.foreground)
                                .hover(move |s| s.bg(sec_hover_bg))
                                .child(self.undo_label.clone())
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    let now_t = motion_now(cx);
                                    let mut fire_now = false;
                                    let next_notify = {
                                        let mut st = undo_state.borrow_mut();
                                        st.working_undo = true;
                                        if pending_ms > 0 {
                                            let next = ConfirmMorphState::Pending;
                                            if !is_controlled {
                                                st.transition_to(next, now_t);
                                            }
                                            st.auto_pending_until =
                                                Some(now_t + pending_ms as f64 / 1000.0);
                                            next
                                        } else {
                                            let next = ConfirmMorphState::Idle;
                                            if !is_controlled {
                                                st.transition_to(next, now_t);
                                            }
                                            fire_now = true;
                                            next
                                        }
                                    };
                                    if fire_now && let Some(cb) = &undo_cb {
                                        cb(&(), window, cx);
                                    }
                                    if let Some(cb) = &undo_st_cb {
                                        cb(&next_notify, window, cx);
                                    }
                                    window.refresh();
                                }),
                        )
                    })
                    .into_any_element()
            }
            FaceKey::Error => {
                let retry_state = state_cell.clone();
                let retry_confirm_cb = self.on_confirm.clone();
                let retry_state_cb = self.on_state_change.clone();
                let pending_ms = self.pending_duration_ms;
                let sec_hover_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.07);

                div()
                    .h_full()
                    .px(px(4.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .pl(px(8.0))
                            .pr(px(6.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(
                                svg()
                                    .path(IconName::Info.path())
                                    .size(px(16.0))
                                    .text_color(colors.danger),
                            )
                            .child(self.error_label.clone()),
                    )
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from("retry-btn"),
                            ))
                            .h(px(28.0))
                            .px(px(12.0))
                            .rounded(Radii::PILL)
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_medium()
                            .text_color(colors.foreground)
                            .hover(move |s| s.bg(sec_hover_bg))
                            .child(self.retry_label.clone())
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                let now_t = motion_now(cx);
                                let mut fire_now = false;
                                let next_notify = {
                                    let mut st = retry_state.borrow_mut();
                                    if pending_ms > 0 {
                                        let next = ConfirmMorphState::Pending;
                                        if !is_controlled {
                                            st.transition_to(next, now_t);
                                        }
                                        st.auto_pending_until =
                                            Some(now_t + pending_ms as f64 / 1000.0);
                                        next
                                    } else {
                                        let next = ConfirmMorphState::Done;
                                        if !is_controlled {
                                            st.transition_to(next, now_t);
                                        }
                                        fire_now = true;
                                        next
                                    }
                                };
                                if fire_now && let Some(cb) = &retry_confirm_cb {
                                    cb(&(), window, cx);
                                }
                                if let Some(cb) = &retry_state_cb {
                                    cb(&next_notify, window, cx);
                                }
                                window.refresh();
                            }),
                    )
                    .into_any_element()
            }
        };

        // Measure natural width of the active face
        let measure_state = state_cell.clone();
        let face_wrapper = div()
            .relative()
            .h_full()
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            .whitespace_nowrap()
            .child(
                canvas(
                    move |bounds, window, _| {
                        let w = f32::from(bounds.size.width);
                        if w > 10.0 {
                            let mut st = measure_state.borrow_mut();
                            if (st.measured_face_width - w).abs() > 0.5 {
                                st.measured_face_width = w;
                                window.request_animation_frame();
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .size_full()
                .absolute()
                .top_0()
                .left_0(),
            )
            .child(face_content);

        let hover_state = state_cell.clone();
        let key_down_state = state_cell.clone();
        let key_up_state = state_cell.clone();
        let key_cancel_cb = self.on_cancel.clone();
        let key_state_cb = self.on_state_change.clone();
        let mode = self.confirm_mode;

        let border_col = if self.disabled && current_state == ConfirmMorphState::Idle {
            colors.border_subtle
        } else {
            colors.border
        };

        let mut surface = div()
            .w(px(animated_width))
            .max_w_full()
            .h(ControlHeights::SM)
            .rounded(Radii::PILL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(border_col)
            .overflow_hidden()
            .flex()
            .flex_row()
            .items_center()
            .justify_start()
            .child(face_wrapper);

        if !(self.disabled && current_state == ConfirmMorphState::Idle) {
            surface = surface.shadow(Shadows::resting(theme.mode));
        }

        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .track_focus(&focus_handle)
            .flex_shrink_0()
            .max_w_full()
            .flex()
            .items_center()
            .text_size(Typography::TEXT_SM)
            .text_color(colors.foreground)
            .on_hover(move |hovered: &bool, window, cx| {
                let now_t = motion_now(cx);
                let mut st = hover_state.borrow_mut();
                if *hovered && !st.hovered {
                    st.hovered = true;
                    st.pause_started_at = Some(now_t);
                } else if !*hovered && st.hovered {
                    st.hovered = false;
                    if let Some(start) = st.pause_started_at.take() {
                        st.pause_accumulated_secs += (now_t - start).max(0.0);
                    }
                    st.holding = false;
                }
                window.refresh();
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let now_t = motion_now(cx);
                if key == "escape" {
                    let mut cancelled_question = false;
                    let mut returned_idle = false;
                    {
                        let mut st = key_down_state.borrow_mut();
                        let cur = self.state.unwrap_or(st.uncontrolled_state);
                        if cur == ConfirmMorphState::Confirming {
                            cancelled_question = true;
                            returned_idle = true;
                            if !is_controlled {
                                st.transition_to(ConfirmMorphState::Idle, now_t);
                            }
                        } else if cur == ConfirmMorphState::Done || cur == ConfirmMorphState::Error
                        {
                            returned_idle = true;
                            if !is_controlled {
                                st.transition_to(ConfirmMorphState::Idle, now_t);
                            }
                        }
                    }
                    if cancelled_question && let Some(cb) = &key_cancel_cb {
                        cb(&(), window, cx);
                    }
                    if returned_idle {
                        if let Some(cb) = &key_state_cb {
                            cb(&ConfirmMorphState::Idle, window, cx);
                        }
                        window.refresh();
                    }
                } else if (key == "enter" || key == "space" || key == " ")
                    && mode == ConfirmMorphMode::Hold
                {
                    let mut st = key_down_state.borrow_mut();
                    let cur = self.state.unwrap_or(st.uncontrolled_state);
                    if cur == ConfirmMorphState::Confirming && !st.holding {
                        st.holding = true;
                        st.hold_started_at = now_t;
                        st.hold_start_progress = st.hold_rewind_progress;
                        window.refresh();
                    }
                }
            })
            .on_key_up(move |event: &KeyUpEvent, window, _| {
                let key = event.keystroke.key.as_str();
                if (key == "enter" || key == "space" || key == " ")
                    && mode == ConfirmMorphMode::Hold
                {
                    let mut st = key_up_state.borrow_mut();
                    if st.holding {
                        st.holding = false;
                        window.refresh();
                    }
                }
            })
            .child(surface)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{
        Context, Render, TestAppContext,
        test::{TestEventExt as _, TestWindowExt as _},
    };

    fn part(name: &'static str) -> ElementId {
        ElementId::NamedChild(ElementId::from("cm-test").into(), name.into())
    }

    struct Host {
        mode: ConfirmMorphMode,
        confirms: Rc<std::cell::Cell<usize>>,
        undos: Rc<std::cell::Cell<usize>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let confirms = self.confirms.clone();
            let undos = self.undos.clone();
            div().size_full().child(
                ConfirmMorph::new("cm-test", "Delete")
                    .confirm_mode(self.mode)
                    .prompt("Really delete this item?")
                    .confirm_timeout_ms(0)
                    .pending_duration_ms(100)
                    .on_confirm(move |_, _, _| confirms.set(confirms.get() + 1))
                    .on_undo(move |_, _, _| undos.set(undos.get() + 1)),
            )
        }
    }

    #[gpui_kit::test]
    fn confirm_morph_click_persists_question_across_frames(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::install_arc_theme(
                arc_tokens::ThemeMode::Light,
                arc_tokens::Accent::Neutral,
                cx,
            );
        });
        let (_, window) = cx.add_window_view(|_, _| Host {
            mode: ConfirmMorphMode::Press,
            confirms: Rc::default(),
            undos: Rc::default(),
        });
        window.update(|window, cx| {
            window.render_frame(cx);
            let before = window.find(part("trigger-btn")).bounds();
            assert!(
                before.size.width > px(0.) && before.size.height > px(0.),
                "trigger bounds: {before:?}"
            );
            window.pointer_move(before.center(), None, cx);
            window.pointer_down(before.center(), MouseButton::Left, cx);
            window.pointer_up(before.center(), MouseButton::Left, cx);
            window.render_frame(cx);
            // 不能只检查回调：旧实现修改了状态副本，下一帧又回到 Idle。
            assert!(
                window.try_find(part("cancel-btn")).is_some(),
                "click must render the question face"
            );
            window.render_frame(cx);
            assert!(
                window.try_find(part("cancel-btn")).is_some(),
                "question must persist on the next frame"
            );
        });
    }

    fn exercise_mode(cx: &mut TestAppContext, mode: ConfirmMorphMode) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::install_arc_theme(
                arc_tokens::ThemeMode::Light,
                arc_tokens::Accent::Neutral,
                cx,
            );
        });
        let confirms = Rc::new(std::cell::Cell::new(0));
        let undos = Rc::new(std::cell::Cell::new(0));
        let (_, window) = cx.add_window_view(|_, _| Host {
            mode,
            confirms: confirms.clone(),
            undos: undos.clone(),
        });
        window.update(|w, cx| {
            w.render_frame(cx);
            w.click(part("trigger-btn"), cx);
        });
        // 等展开弹簧结束，同时越过防误触保护期。
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(600));
        window.update(|w, cx| {
            w.render_frame(cx);
        });
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(600));
        window.update(|w, cx| {
            w.render_frame(cx);
            if mode == ConfirmMorphMode::Hold {
                let p = w.find(part("confirm-hold-btn")).bounds().center();
                w.pointer_down(p, MouseButton::Left, cx);
            } else {
                w.click(part("confirm-btn"), cx);
            }
        });
        if mode != ConfirmMorphMode::Press {
            window
                .executor()
                .advance_clock(std::time::Duration::from_millis(
                    if mode == ConfirmMorphMode::Hold {
                        1100
                    } else {
                        3100
                    },
                ));
            window.update(|w, cx| {
                w.render_frame(cx);
            });
        }
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(150));
        window.update(|w, cx| {
            w.render_frame(cx);
        });
        assert_eq!(confirms.get(), 1, "{mode:?} must complete exactly once");
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(600));
        window.update(|w, cx| {
            w.render_frame(cx);
        });
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(600));
        window.update(|w, cx| {
            w.render_frame(cx);
            w.click(part("undo-btn"), cx);
        });
        window
            .executor()
            .advance_clock(std::time::Duration::from_millis(150));
        window.update(|w, cx| {
            w.render_frame(cx);
        });
        assert_eq!(undos.get(), 1, "{mode:?} must undo exactly once");
    }

    #[gpui_kit::test]
    fn confirm_morph_press_completes_and_undoes(cx: &mut TestAppContext) {
        exercise_mode(cx, ConfirmMorphMode::Press);
    }

    #[gpui_kit::test]
    fn confirm_morph_hold_completes_and_undoes(cx: &mut TestAppContext) {
        exercise_mode(cx, ConfirmMorphMode::Hold);
    }

    #[gpui_kit::test]
    fn confirm_morph_countdown_completes_and_undoes(cx: &mut TestAppContext) {
        exercise_mode(cx, ConfirmMorphMode::Countdown);
    }

    #[test]
    fn confirm_morph_countdown_metrics_drains_and_ticks_whole_seconds() {
        let (p0, s0, done0) = confirm_morph_countdown_metrics(0.0, 3);
        assert!((p0 - 1.0).abs() < 1e-6);
        assert_eq!(s0, 3);
        assert!(!done0);

        let (p1, s1, done1) = confirm_morph_countdown_metrics(1.2, 3);
        assert!((p1 - 0.6).abs() < 1e-5);
        assert_eq!(s1, 2);
        assert!(!done1);

        let (p3, s3, done3) = confirm_morph_countdown_metrics(3.05, 3);
        assert!(p3.abs() < 1e-6);
        assert_eq!(s3, 1);
        assert!(done3);
    }

    #[test]
    fn confirm_morph_done_check_sample_waits_140ms_before_drawing_tick() {
        let (scale0, op0, tick0) = confirm_morph_done_check_sample(0.05, false);
        assert!(scale0 > 0.5 && scale0 < 1.0);
        assert!(op0 > 0.0);
        assert_eq!(tick0, 0.0);

        let (_, _, tick_mid) = confirm_morph_done_check_sample(0.28, false);
        assert!(tick_mid > 0.2 && tick_mid < 0.99);

        let (scale_end, op_end, tick_end) = confirm_morph_done_check_sample(0.50, false);
        assert!((scale_end - 1.0).abs() < 1e-5);
        assert!((op_end - 1.0).abs() < 1e-5);
        assert!((tick_end - 1.0).abs() < 1e-5);
    }
}
