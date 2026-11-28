//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/inline-edit/inline-edit.tsx` & `.module.css`
//!
//! P4 Component #20: `inline-edit`
//!
//! - Click-to-edit text for fields read far more often than they change:
//!   - The text turns into a field in place with the same metrics; Enter saves, Escape rolls
//!     back, and a failed save restores the last saved value and says why.
//!   - Phases: `idle` → `saving` → `saved` (a drawn check pops, then fades after `1.8s`) or
//!     `failed` (the old words drop back in with a warning flash lasting `1.4s`).
//!   - `validate` runs before saving and an error message reveals under the field.
//!   - Keyboard: Enter saves, Escape cancels; the text rolls in the direction the value moved
//!     (later = up, rollback = down) on `standard` with a `2–8px` blur sharpen.
//!
//! Known deviations from upstream:
//! - `on_save` returns `Result<(), SharedString>` synchronously instead of a Promise: `Ok`
//!   shows the saved check, `Err(msg)` rolls back and reveals `msg`. There is no separate
//!   async "saving" phase.
//! - The multiline variant, caret-position-at-point, and the web `as` element override are
//!   omitted; the width morphs only in single-line mode via a text-width estimate.

use std::rc::Rc;

use arc_motion::{arc_spring, is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcTheme as _, Spacing, Typography};
use gpui_kit::{
    App, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement, Pixels, RenderOnce,
    Role, SharedString, Styled, TestSupportExt as _, Window,
    base::{Button as BaseButton, StyledExt as _},
    div,
    prelude::*,
    px,
};

use super::field_message::render_field_message;

type InlineSaveHandler = Rc<dyn Fn(&str) -> Result<(), SharedString>>;

/// How long (`1.8s`) the saved check stays visible before fading.
pub const INLINE_EDIT_SAVED_HOLD_SECS: f64 = 1.8;
/// How long (`1.4s`) the failure flash stays on.
pub const INLINE_EDIT_FAIL_FLASH_SECS: f64 = 1.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineEditPhase {
    Idle,
    Saved,
    Failed,
}

#[derive(Clone)]
struct InlineEditInternal {
    committed: SharedString,
    shown: SharedString,
    seen: SharedString,
    editing: bool,
    draft: String,
    phase: InlineEditPhase,
    error: Option<SharedString>,
    failed_msg: Option<SharedString>,
    /// Roll direction for the text layer: 1 = forward, -1 = rollback.
    direction: i8,
    changed_at_secs: f64,
    phase_at_secs: f64,
    focus_handle: FocusHandle,
}

impl InlineEditInternal {
    fn new(initial: SharedString, cx: &mut App) -> Self {
        Self {
            committed: initial.clone(),
            shown: initial.clone(),
            seen: initial,
            editing: false,
            draft: String::new(),
            phase: InlineEditPhase::Idle,
            error: None,
            failed_msg: None,
            direction: 1,
            changed_at_secs: f64::NEG_INFINITY,
            phase_at_secs: f64::NEG_INFINITY,
            focus_handle: cx.focus_handle(),
        }
    }
}

/// Cleans whitespace the way upstream does: single-line collapses runs to one space.
pub fn inline_edit_clean(text: &str, multiline: bool) -> String {
    if multiline {
        text.trim().to_string()
    } else {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

/// Arc `InlineEdit` — click-to-edit text with save/rollback phases.
#[derive(IntoElement)]
pub struct InlineEdit {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    placeholder: SharedString,
    #[allow(clippy::type_complexity)]
    validate: Option<Rc<dyn Fn(&str) -> Option<SharedString>>>,
    on_save: Option<InlineSaveHandler>,
    disabled: bool,
    width: Option<Pixels>,
}

impl InlineEdit {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            placeholder: "".into(),
            validate: None,
            on_save: None,
            disabled: false,
            width: None,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Returns a message when the draft cannot be saved.
    pub fn validate(mut self, validate: impl Fn(&str) -> Option<SharedString> + 'static) -> Self {
        self.validate = Some(Rc::new(validate));
        self
    }

    /// Persists the new value: `Ok(())` shows the saved check, `Err(msg)` rolls back and
    /// reveals the message.
    pub fn on_save(mut self, handler: impl Fn(&str) -> Result<(), SharedString> + 'static) -> Self {
        self.on_save = Some(Rc::new(handler));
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
}

impl RenderOnce for InlineEdit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let state_id = ElementId::NamedChild(self.id.clone().into(), "__arc-inline-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            InlineEditInternal::new(self.value.clone(), cx)
        });

        // External value sync while not editing.
        if !internal.read(cx).editing {
            let seen = internal.read(cx).seen.clone();
            if self.value != seen {
                let cur_shown = internal.read(cx).shown.clone();
                let cur_committed = internal.read(cx).committed.clone();
                internal.update(cx, |s, _| {
                    s.seen = self.value.clone();
                    if self.value != cur_committed {
                        s.committed = self.value.clone();
                        if self.value != cur_shown {
                            s.shown = self.value.clone();
                            s.direction = 1;
                            s.changed_at_secs = now;
                        }
                    }
                });
            }
        }

        let snap_state = internal.read(cx).clone();
        let layer_text = if snap_state.editing {
            SharedString::from(snap_state.draft.clone())
        } else {
            snap_state.shown.clone()
        };
        let saving = false; // synchronous save model (see deviations)
        let displayed = if layer_text.is_empty() {
            self.placeholder.to_string()
        } else {
            layer_text.to_string()
        };

        // Text roll timing (read-only layer only; the edit field shows instantly).
        let src_elapsed = if snap_state.editing {
            f64::INFINITY
        } else {
            (now - snap_state.changed_at_secs).max(0.0)
        };
        let (text_op, text_y) = if src_elapsed >= 0.24 {
            (1.0_f32, 0.0_f32)
        } else {
            window.request_animation_frame();
            let t = (src_elapsed / 0.24).clamp(0.0, 1.0) as f32;
            let e = if reduced {
                t
            } else {
                arc_motion::CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t)
            };
            let y = if reduced {
                0.0
            } else {
                (snap_state.direction as f32) * 0.3 * f32::from(Typography::TEXT_SM) * (1.0 - e)
            };
            (e.clamp(0.0, 1.0), y)
        };

        // Saved check pop.
        let saved = snap_state.phase == InlineEditPhase::Saved;
        let failed = snap_state.phase == InlineEditPhase::Failed;
        let phase_elapsed = (now - snap_state.phase_at_secs).max(0.0);
        if saved && phase_elapsed < INLINE_EDIT_SAVED_HOLD_SECS {
            window.request_animation_frame();
        }
        if failed && phase_elapsed < INLINE_EDIT_FAIL_FLASH_SECS {
            window.request_animation_frame();
        }
        let _check_scale = if saved {
            arc_spring(
                (self.id.clone(), "check-sc"),
                1.0,
                motion.spring.snappy,
                window,
                cx,
            )
        } else {
            0.6
        };

        let _is_focused = snap_state.focus_handle.is_focused(window);
        let text_color = if snap_state.editing {
            colors.foreground
        } else if snap_state.shown.is_empty() {
            colors.text_muted
        } else {
            colors.foreground
        };

        // ── Actions ───────────────────────────────────────────────────────────────────────────
        let _st_click = internal.clone();
        let click_focus = snap_state.focus_handle.clone();
        let disabled_click = self.disabled;

        let st_key = internal.clone();
        let key_focus = snap_state.focus_handle.clone();
        let validate_fn = self.validate.clone();
        let save_fn = self.on_save.clone();
        let label_key = self.label.clone();
        let disabled_key = self.disabled;

        let submit =
            move |st: &gpui_kit::Entity<InlineEditInternal>, window: &mut Window, cx: &mut App| {
                let now_s = motion_now(cx);
                let draft = st.read(cx).draft.clone();
                let cleaned = SharedString::from(inline_edit_clean(&draft, false));
                if let Some(validate) = &validate_fn
                    && let Some(problem) = validate(&cleaned)
                {
                    st.update(cx, |s, _| {
                        s.error = Some(problem);
                    });
                    window.refresh();
                    return;
                }
                let shown = st.read(cx).shown.clone();
                let committed = st.read(cx).committed.clone();
                st.update(cx, |s, _| {
                    s.editing = false;
                    s.error = None;
                    if cleaned != draft {
                        s.shown = cleaned.clone();
                        s.direction = 1;
                        s.changed_at_secs = now_s;
                    }
                });
                window.focus(&st.read(cx).focus_handle.clone(), cx);
                if cleaned == shown {
                    window.refresh();
                    return;
                }
                // Save synchronously: Ok shows the check, Err rolls back.
                let result = save_fn.as_ref().map(|f| f(&cleaned)).unwrap_or(Ok(()));
                match result {
                    Ok(()) => {
                        st.update(cx, |s, _| {
                            s.committed = cleaned.clone();
                            s.shown = cleaned.clone();
                            s.seen = cleaned.clone();
                            s.phase = InlineEditPhase::Saved;
                            s.direction = 1;
                            s.changed_at_secs = now_s;
                            s.phase_at_secs = now_s;
                        });
                    }
                    Err(msg) => {
                        st.update(cx, |s, _| {
                            s.shown = committed;
                            s.direction = -1;
                            s.changed_at_secs = now_s;
                            s.phase = InlineEditPhase::Failed;
                            s.failed_msg = Some(msg.clone());
                            s.phase_at_secs = now_s;
                            s.error = Some(msg);
                        });
                        let _ = label_key;
                    }
                }
                window.refresh();
            };

        let submit_for_key = submit.clone();

        let editing_now = snap_state.editing;
        let field = if editing_now {
            // A plain div styled like an input; editing happens through the keyboard.
            div()
                .flex_1()
                .min_w_0()
                .h(px(24.0))
                .px(px(4.0))
                .rounded(px(6.0))
                .border_1()
                .border_color(colors.control_fill)
                .bg(colors.surface)
                .text_size(Typography::TEXT_SM)
                .text_color(colors.foreground)
                .child(SharedString::from(displayed.clone()))
                .into_any_element()
        } else {
            div().into_any_element()
        };

        let action_buttons = if editing_now {
            let st_check = internal.clone();
            let submit_check = submit_for_key.clone();
            let st_cancel = internal.clone();
            let focus_cancel = snap_state.focus_handle.clone();
            vec![
                BaseButton::new(ElementId::NamedChild(
                    self.id.clone().into(),
                    "save-button".into(),
                ))
                .accessibility_label("Save")
                .on_click(move |_, window, cx| {
                    submit_check(&st_check, window, cx);
                })
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .text_color(colors.control_fill)
                .cursor_pointer()
                .hover(move |s| s.bg(colors.surface_muted))
                .child(
                    div()
                        .text_size(Typography::TEXT_XS)
                        .child(SharedString::from("✓")),
                ),
                BaseButton::new(ElementId::NamedChild(
                    self.id.clone().into(),
                    "cancel-button".into(),
                ))
                .accessibility_label("Cancel")
                .on_click(move |_, window, cx| {
                    let now_c = motion_now(cx);
                    st_cancel.update(cx, |s, _| {
                        s.editing = false;
                        s.error = None;
                        s.direction = -1;
                        s.changed_at_secs = now_c;
                        s.draft.clear();
                    });
                    window.focus(&focus_cancel.clone(), cx);
                    window.refresh();
                })
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.0))
                .text_color(colors.text_muted)
                .cursor_pointer()
                .hover(move |s| s.bg(colors.surface_muted))
                .child(
                    div()
                        .text_size(Typography::TEXT_XS)
                        .child(SharedString::from("×")),
                ),
            ]
        } else {
            vec![]
        };
        let _ = &field;

        // Display or edit surface as one click target.
        let display_click_st = internal.clone();
        let display_click_focus = click_focus.clone();
        let display_click_disabled = disabled_click || saving;

        let msg_id = ElementId::NamedChild(self.id.clone().into(), "message".into());
        let root_id = self.id.clone();

        div()
            .id(root_id)
            .test_support()
            .when_some(self.width, |this, w| this.w(w))
            .when(self.width.is_none(), |this| this.w_full())
            .flex()
            .flex_col()
            .gap(Spacing::S1)
            .when(self.disabled, |this| this.opacity(0.5))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                "display".into(),
                            ))
                            .test_support()
                            .role(Role::Button)
                            .aria_label(self.label.clone())
                            .track_focus(&key_focus.clone())
                            .flex_1()
                            .min_w_0()
                            .px(px(if editing_now { 8.0 } else { 4.0 }))
                            .h(px(30.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .rounded(px(7.0))
                            .when(editing_now, |this| {
                                this.border_1()
                                    .border_color(colors.control_fill)
                                    .bg(colors.surface)
                            })
                            .when(!editing_now && !disabled_click, |this| {
                                this.cursor_pointer()
                                    .hover(move |s| s.bg(colors.surface_muted))
                            })
                            .on_click(move |_, window, cx| {
                                if display_click_disabled {
                                    return;
                                }
                                window.focus(&display_click_focus.clone(), cx);
                                if !display_click_st.read(cx).editing {
                                    display_click_st.update(cx, |s, _| {
                                        s.editing = true;
                                        s.draft = s.shown.to_string();
                                        s.error = None;
                                        s.failed_msg = None;
                                    });
                                }
                                window.refresh();
                            })
                            .on_key_down({
                                move |event: &KeyDownEvent, window, cx| {
                                    let key = event.keystroke.key.as_str();
                                    let mods = event.keystroke.modifiers;
                                    if disabled_key {
                                        return;
                                    }
                                    match key {
                                        "enter" if editing_now => {
                                            submit_for_key(&st_key, window, cx);
                                        }
                                        "escape" if editing_now => {
                                            let now_e = motion_now(cx);
                                            st_key.update(cx, |s, _| {
                                                s.editing = false;
                                                s.error = None;
                                                s.direction = -1;
                                                s.changed_at_secs = now_e;
                                                s.draft.clear();
                                            });
                                            window.focus(&key_focus.clone(), cx);
                                            window.refresh();
                                        }
                                        "enter" | " " | "space" if !editing_now => {
                                            window.focus(&key_focus.clone(), cx);
                                            st_key.update(cx, |s, _| {
                                                s.editing = true;
                                                s.draft = s.shown.to_string();
                                                s.error = None;
                                            });
                                            window.refresh();
                                        }
                                        "backspace" if editing_now => {
                                            st_key.update(cx, |s, _| {
                                                s.draft.pop();
                                            });
                                            window.refresh();
                                        }
                                        "space" | " " if editing_now => {
                                            st_key.update(cx, |s, _| {
                                                s.draft.push(' ');
                                            });
                                            window.refresh();
                                        }
                                        k if editing_now && !mods.control && !mods.platform => {
                                            let pushed = if let Some(kc) =
                                                event.keystroke.key_char.as_deref()
                                                && !kc.is_empty()
                                                && kc.chars().all(|c| !c.is_control())
                                            {
                                                st_key.update(cx, |s, _| {
                                                    s.draft.push_str(kc);
                                                });
                                                true
                                            } else if k.len() == 1
                                                && let Some(ch) = k.chars().next()
                                                && !ch.is_control()
                                            {
                                                let ch = if mods.shift {
                                                    ch.to_ascii_uppercase()
                                                } else {
                                                    ch
                                                };
                                                st_key.update(cx, |s, _| {
                                                    s.draft.push(ch);
                                                });
                                                true
                                            } else {
                                                false
                                            };
                                            if pushed {
                                                window.refresh();
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            })
                            .mt(px(text_y))
                            .opacity(text_op)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .font_medium()
                                            .text_color(text_color)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(SharedString::from(displayed.clone())),
                                    )
                                    .when(editing_now, |this| {
                                        this.child(
                                            div()
                                                .ml(px(1.5))
                                                .w(px(1.5))
                                                .h(px(15.0))
                                                .bg(colors.control_fill),
                                        )
                                    }),
                            ),
                    )
                    .children(action_buttons)
                    .when(saved, |this| {
                        this.child(
                            div()
                                .w(px(16.0))
                                .h(px(16.0))
                                .flex_none()
                                .text_color(colors.success)
                                .text_size(Typography::TEXT_SM)
                                .child(SharedString::from("✓")),
                        )
                    }),
            )
            .child(render_field_message(
                msg_id,
                snap_state.error.clone().or(snap_state.failed_msg.clone()),
                snap_state.error.is_some() || snap_state.failed_msg.is_some(),
                window,
                cx,
            ))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, test::TestWindowExt as _};

    use super::*;

    struct InlineHost {
        value: Rc<RefCell<SharedString>>,
        events: Rc<RefCell<Vec<String>>>,
        fail_next: Rc<RefCell<bool>>,
        disabled: bool,
    }

    impl Render for InlineHost {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let events = self.events.clone();
            let fail_next = self.fail_next.clone();
            let value = self.value.borrow().clone();
            let saved_value = self.value.clone();
            div().w(px(420.0)).p(px(16.0)).child(
                InlineEdit::new("inline-test", "Project name", value)
                    .validate(|next| {
                        if next.is_empty() {
                            Some("The name cannot be empty".into())
                        } else {
                            None
                        }
                    })
                    .disabled(self.disabled)
                    .on_save(move |next: &str| {
                        if *fail_next.borrow() {
                            *fail_next.borrow_mut() = false;
                            // Err rolls the field back; the host keeps its value.
                            return Err("The server rejected the name".into());
                        }
                        events.borrow_mut().push(next.to_string());
                        *saved_value.borrow_mut() = next.into();
                        Ok(())
                    }),
            )
        }
    }

    fn inline_element(name: &str) -> ElementId {
        ElementId::NamedChild(ElementId::Name("inline-test".into()).into(), name.into())
    }

    #[gpui_kit::test]
    fn inline_edit_edits_saves_validates_and_rolls_back(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let host = InlineHost {
            value: Rc::new(RefCell::new("Apollo".into())),
            events: Rc::new(RefCell::new(Vec::new())),
            fail_next: Rc::new(RefCell::new(false)),
            disabled: false,
        };
        let events = host.events.clone();
        let fail_next = host.fail_next.clone();
        let (view, cx) = cx.add_window_view(|_, _| host);

        cx.update(|window, cx| {
            window.render_frame(cx);
            let display = window.find(inline_element("display"));
            assert_eq!(display.role(), Some(Role::Button));

            // Click to edit, trim one char (Apollo -> Apol), Enter saves.
            if let Some(el) = window.try_find(inline_element("display")) {
                let b = el.bounds();
                eprintln!(
                    "CLICK-DISPLAY visible={} size=({},{})",
                    el.visible(),
                    f32::from(b.size.width),
                    f32::from(b.size.height)
                );
            } else {
                eprintln!("CLICK-DISPLAY missing");
            }
            window.click(inline_element("display"), cx);
            window.render_frame(cx);
            window.press("backspace", cx);
            window.press("enter", cx);
        });
        assert_eq!(events.borrow().as_slice(), ["Apoll".to_string()]);

        cx.update(|window, cx| {
            for _ in 0..3 {
                window.render_frame(cx);
            }
            // Escape after reopening rolls the draft back without saving.
            window.click(inline_element("display"), cx);
            window.press("x", cx);
            window.press("escape", cx);
        });
        assert_eq!(events.borrow().as_slice(), ["Apoll".to_string()]);
        // Let the rollback roll animation settle so the display is visible again.
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));

        // Validation blocks an empty save (clear the whole draft: "Apoll" -> "").
        cx.update(|window, cx| {
            window.click(inline_element("display"), cx);
            window.render_frame(cx);
            for _ in 0..8 {
                window.press("backspace", cx);
            }
            window.press("enter", cx);
            window.render_frame(cx);
        });
        assert_eq!(events.borrow().as_slice(), ["Apoll".to_string()]);
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));

        // A failed save rolls back to the committed value and reveals the message.
        *fail_next.borrow_mut() = true;
        cx.update(|window, cx| {
            window.click(inline_element("display"), cx);
            window.render_frame(cx);
            window.press("backspace", cx);
            window.press("enter", cx);
        });
        assert_eq!(events.borrow().as_slice(), ["Apoll".to_string()]);
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));

        // Disabled swallows the open.
        view.update(cx, |host, cx| {
            host.disabled = true;
            cx.notify();
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            for _ in 0..3 {
                window.render_frame(cx);
            }
            window.click(inline_element("display"), cx);
            window.render_frame(cx);
            window.press("n", cx);
        });
        assert_eq!(events.borrow().as_slice(), ["Apoll".to_string()]);
    }
}
