//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/card/card.tsx` & `.module.css`
//!
//! P6 Component #1: `card`
//!
//! - Media / content / footer card with hover lift (`y: 0 -> -2px` on `motion.spring.snappy`),
//!   raised shadow (`Shadows::raised`), `border_strong` border tint, and slow subtle media zoom.
//! - Status line (`status`): when the text changes, the old line lifts out quickly while the new
//!   words rise in staggered (`stagger.word = 40ms`) with `ease.enter`.
//! - Optional quick-look `details`: clicking anywhere on the card (except action buttons) opens a
//!   centered `480px` modal panel (`Radii::SURFACE`, `Shadows::floating`, `oklch(10% 0 0 / 0.46)`
//!   backdrop) with `motion.spring.smooth` (`0.30s` open / `0.26s` close), close button (`Escape`
//!   or click), and `120ms`-delayed details reveal.

use std::{cell::RefCell, rc::Rc, time::Duration};

use arc_motion::{
    ArcPresence, ArcPresenceConfig, BlurFallback, CubicBezier, arc_spring, arc_spring_with_options,
    is_reduced_motion, motion_now, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Spacing, SpringSpec, Typography, oklab_mix};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, ParentElement, PathBuilder, Pixels, RenderOnce, Role, SharedString, Styled,
    Window, base::StyledExt as _, canvas, deferred, div, point, prelude::*, px,
};

/// Maximum quick-look modal width (`30rem = 480px`).
pub const CARD_QUICK_LOOK_MAX_W: f32 = 480.0;
/// Hover vertical lift (`-2px` matching `whileHover={{ y: -2 }}`).
pub const CARD_HOVER_LIFT_PX: f32 = -2.0;
/// Word-by-word stagger delay for status updates (`40ms`).
pub const CARD_STATUS_WORD_STAGGER_SECS: f64 = 0.04;

type OpenChangeCallback = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type SlotBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Samples `(old_alpha, old_y_px)` for the departing status line over `duration.fast` (`160ms`).
pub fn card_status_exit_sample(elapsed_secs: f64, reduced: bool) -> (f32, f32) {
    if reduced || elapsed_secs >= 0.16 {
        return (0.0, -4.0);
    }
    let t = (elapsed_secs / 0.16).clamp(0.0, 1.0) as f32;
    let eased = CubicBezier::new(0.22, 1.0, 0.36, 1.0).sample(t);
    let blur = BlurFallback::evaluate(px(eased * 2.0), reduced);
    (
        ((1.0 - eased) * blur.opacity_multiplier).clamp(0.0, 1.0),
        -4.0 * eased,
    )
}

/// Samples `(alpha, y_px)` for word `word_index` of an entering status line (`stagger.word = 40ms`).
pub fn card_status_word_sample(elapsed_secs: f64, word_index: usize, reduced: bool) -> (f32, f32) {
    if reduced {
        return (1.0, 0.0);
    }
    let delay = word_index as f64 * CARD_STATUS_WORD_STAGGER_SECS;
    let local = elapsed_secs - delay;
    if local <= 0.0 {
        return (0.0, 4.5);
    }
    if local >= 0.24 {
        return (1.0, 0.0);
    }
    let t = (local / 0.24).clamp(0.0, 1.0) as f32;
    let eased = CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t);
    let blur = BlurFallback::evaluate(px((1.0 - eased) * 4.0), reduced);
    (
        (eased * blur.opacity_multiplier).clamp(0.0, 1.0),
        4.5 * (1.0 - eased),
    )
}

/// Samples `(alpha, y_px)` for the quick-look details reveal (`120ms` delay + `240ms ease.enter`).
pub fn card_details_reveal_sample(elapsed_secs: f64, returning: bool, reduced: bool) -> (f32, f32) {
    if returning {
        return (0.0, 0.0);
    }
    if reduced {
        return (1.0, 0.0);
    }
    let local = elapsed_secs - 0.12;
    if local <= 0.0 {
        return (0.0, 6.0);
    }
    if local >= 0.24 {
        return (1.0, 0.0);
    }
    let t = (local / 0.24).clamp(0.0, 1.0) as f32;
    let eased = CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t);
    (eased.clamp(0.0, 1.0), 6.0 * (1.0 - eased))
}

fn paint_close_icon(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let r = 4.2;
    for (x1, y1, x2, y2) in [
        (cx - r, cy - r, cx + r, cy + r),
        (cx + r, cy - r, cx - r, cy + r),
    ] {
        let mut pb = PathBuilder::stroke(px(1.75));
        pb.move_to(point(px(x1), px(y1)));
        pb.line_to(point(px(x2), px(y2)));
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }
}

#[derive(Clone)]
struct CardInternal {
    open: bool,
    open_changed_at: f64,
    hovered: bool,
    prev_status: Option<SharedString>,
    last_status: Option<SharedString>,
    status_changed_at: f64,
    root_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    panel_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus_handle: FocusHandle,
}

impl CardInternal {
    fn new(
        default_open: bool,
        status: Option<SharedString>,
        now: f64,
        focus_handle: FocusHandle,
    ) -> Self {
        Self {
            open: default_open,
            open_changed_at: now - 1.0,
            hovered: false,
            prev_status: None,
            last_status: status,
            status_changed_at: now - 1.0,
            root_bounds: Rc::new(RefCell::new(None)),
            panel_bounds: Rc::new(RefCell::new(None)),
            focus_handle,
        }
    }
}

/// Content card with hover lift, animated status word-roll, and optional quick-look morph (`card`).
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    media: Option<SlotBuilder>,
    body: Option<SlotBuilder>,
    action: Option<SlotBuilder>,
    avatar: Option<SlotBuilder>,
    meta: Option<SharedString>,
    status: Option<SharedString>,
    details: Option<SlotBuilder>,
    open_override: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChangeCallback>,
}

impl Card {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            media: None,
            body: None,
            action: None,
            avatar: None,
            meta: None,
            status: None,
            details: None,
            open_override: None,
            default_open: false,
            on_open_change: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn media(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.media = Some(Rc::new(builder));
        self
    }

    pub fn body(mut self, builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.body = Some(Rc::new(builder));
        self
    }

    pub fn action(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.action = Some(Rc::new(builder));
        self
    }

    pub fn avatar(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.avatar = Some(Rc::new(builder));
        self
    }

    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn status(mut self, status: impl Into<SharedString>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Quick-look details slot; setting this makes the card clickable to expand into a modal view.
    pub fn details(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.details = Some(Rc::new(builder));
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open_override = Some(open);
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    pub fn on_open_change(mut self, cb: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(cb));
        self
    }
}

fn render_status_line(
    current: &str,
    previous: Option<&str>,
    elapsed_secs: f64,
    text_muted: Hsla,
    reduced: bool,
) -> AnyElement {
    let words: Vec<&str> = current.split_whitespace().collect();
    let mut incoming_row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(3.0))
        .text_size(Typography::TEXT_XS)
        .text_color(text_muted);

    for (idx, word) in words.iter().enumerate() {
        let (alpha, y_px) = card_status_word_sample(elapsed_secs, idx, reduced);
        incoming_row = incoming_row.child(
            div()
                .relative()
                .top(px(y_px))
                .opacity(alpha)
                .child(SharedString::from(*word)),
        );
    }

    let outgoing_el = previous.and_then(|prev| {
        let (old_alpha, old_y) = card_status_exit_sample(elapsed_secs, reduced);
        if old_alpha <= 0.01 {
            None
        } else {
            Some(
                div()
                    .absolute()
                    .left_0()
                    .top(px(old_y))
                    .opacity(old_alpha)
                    .text_size(Typography::TEXT_XS)
                    .text_color(text_muted)
                    .whitespace_nowrap()
                    .child(SharedString::from(prev.to_string())),
            )
        }
    });

    div()
        .relative()
        .min_w(px(0.0))
        .when_some(outgoing_el, |el, out| el.child(out))
        .child(incoming_row)
        .into_any_element()
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);
        let has_details = self.details.is_some();

        let state_cell = window
            .use_keyed_state(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("card-state")),
                cx,
                |_, cx| {
                    Rc::new(RefCell::new(CardInternal::new(
                        self.default_open,
                        self.status.clone(),
                        now,
                        cx.focus_handle(),
                    )))
                },
            )
            .read(cx)
            .clone();

        let is_controlled = self.open_override.is_some();
        let mut request_anim = false;

        let (
            is_open,
            open_elapsed,
            hovered,
            prev_status,
            status_elapsed,
            focus_handle,
            root_bounds,
            panel_bounds,
        ) = {
            let mut st = state_cell.borrow_mut();
            let resolved_open = if has_details {
                self.open_override.unwrap_or(st.open)
            } else {
                false
            };
            if resolved_open != st.open {
                st.open = resolved_open;
                st.open_changed_at = now;
            }
            if st.last_status != self.status {
                st.prev_status = st.last_status.take();
                st.last_status = self.status.clone();
                st.status_changed_at = now;
            }
            let status_dt = (now - st.status_changed_at).max(0.0);
            let word_count = self
                .status
                .as_ref()
                .map(|s| s.split_whitespace().count())
                .unwrap_or(0);
            let max_status_dur = 0.26 + word_count as f64 * CARD_STATUS_WORD_STAGGER_SECS;
            if !reduced && st.prev_status.is_some() {
                if status_dt < max_status_dur {
                    request_anim = true;
                } else {
                    st.prev_status = None;
                }
            }
            let open_dt = (now - st.open_changed_at).max(0.0);
            if !reduced && st.open && open_dt < 0.40 {
                request_anim = true;
            }
            (
                st.open,
                open_dt,
                st.hovered,
                st.prev_status.clone(),
                status_dt,
                st.focus_handle.clone(),
                st.root_bounds.clone(),
                st.panel_bounds.clone(),
            )
        };

        if request_anim {
            window.request_animation_frame();
        }

        // Hover vertical lift (`0 -> -2px`) on `spring.snappy`
        let lift_target = if hovered && !reduced {
            CARD_HOVER_LIFT_PX
        } else {
            0.0
        };
        let lift_y = if reduced {
            0.0
        } else {
            arc_spring(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("card-lift")),
                lift_target,
                motion.spring.snappy,
                window,
                cx,
            )
        };

        // Subtle media zoom inset while hovered (slow zoom in, quicker ease out)
        let zoom_target = if hovered && !reduced {
            1.0_f32
        } else {
            0.0_f32
        };
        let zoom_spec = if hovered {
            SpringSpec::visual(0.68, 0.0)
        } else {
            SpringSpec::visual(0.42, 0.0)
        };
        let zoom_t = if reduced {
            0.0
        } else {
            arc_spring_with_options(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("card-zoom")),
                zoom_target,
                SpringOptions::new(zoom_spec).with_initial_value(0.0),
                window,
                cx,
            )
            .value
            .clamp(0.0, 1.0)
        };

        // Presence for quick-look modal
        let presence = ArcPresence::new((self.id.clone(), "quick-look"), is_open)
            .config(ArcPresenceConfig {
                enter_duration: Duration::from_millis(240),
                exit_duration: Duration::from_millis(200),
                ..ArcPresenceConfig::default()
            })
            .animate_initial(false)
            .sample(window, cx);
        let modal_spring_t = if reduced {
            if is_open { 1.0 } else { 0.0 }
        } else {
            let spec = if is_open {
                SpringSpec::visual(0.30, 0.0)
            } else {
                SpringSpec::visual(0.26, 0.0)
            };
            arc_spring_with_options(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("modal-morph")),
                if is_open { 1.0 } else { 0.0 },
                SpringOptions::new(spec).with_initial_value(0.0),
                window,
                cx,
            )
            .value
            .clamp(0.0, 1.0)
        };

        let render_footer = |window: &mut Window, cx: &mut App| -> Option<AnyElement> {
            let has_footer = self.avatar.is_some()
                || self.meta.is_some()
                || self.status.is_some()
                || self.action.is_some();
            if !has_footer {
                return None;
            }
            let byline = if self.avatar.is_some() || self.meta.is_some() || self.status.is_some() {
                Some(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(Spacing::S3)
                        .when_some(self.avatar.as_ref(), |el, av| {
                            el.child(
                                div()
                                    .w(Spacing::S8)
                                    .h(Spacing::S8)
                                    .rounded(Radii::PILL)
                                    .overflow_hidden()
                                    .bg(colors.surface_muted)
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(av(window, cx)),
                            )
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .when_some(self.meta.clone(), |el, meta| {
                                    el.child(
                                        div()
                                            .text_size(Typography::TEXT_XS)
                                            .font_medium()
                                            .text_color(colors.foreground)
                                            .truncate()
                                            .child(meta),
                                    )
                                })
                                .when_some(self.status.as_ref(), |el, st| {
                                    el.child(render_status_line(
                                        st.as_ref(),
                                        prev_status.as_deref(),
                                        status_elapsed,
                                        colors.text_muted,
                                        reduced,
                                    ))
                                }),
                        ),
                )
            } else {
                None
            };

            let action_el = self.action.as_ref().map(|act| {
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S2)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(act(window, cx))
            });

            Some(
                div()
                    .w_full()
                    .mt(Spacing::S5)
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S3)
                    .when_some(byline, |el, b| el.child(b))
                    .when_some(action_el, |el, a| el.child(a))
                    .into_any_element(),
            )
        };

        let media_card_el = self.media.as_ref().map(|m| {
            let expand = zoom_t * 3.0;
            div()
                .w_full()
                .min_h(px(112.0))
                .overflow_hidden()
                .bg(colors.surface_muted)
                .rounded_tl(Radii::PANEL)
                .rounded_tr(Radii::PANEL)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w_full()
                        .mx(px(-expand))
                        .my(px(-expand * 0.5))
                        .child(m(window, cx)),
                )
        });
        let body_card_el = self.body.as_ref().map(|b| b(window, cx));
        let footer_card_el = render_footer(window, cx);

        let border_col = if hovered {
            colors.border_strong
        } else {
            colors.border
        };

        let hover_state = state_cell.clone();
        let open_state = state_cell.clone();
        let on_open_card = self.on_open_change.clone();

        let mut card_box = div()
            .id(self.id.clone())
            .role(Role::Region)
            .relative()
            .top(px(lift_y))
            .w_full()
            .min_w(px(0.0))
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(border_col)
            .bg(colors.surface)
            .text_color(colors.foreground)
            .overflow_hidden()
            .when(has_details, |el| el.cursor_pointer())
            .on_hover(move |is_hov: &bool, window, _| {
                let changed = {
                    let mut st = hover_state.borrow_mut();
                    if st.hovered != *is_hov {
                        st.hovered = *is_hov;
                        true
                    } else {
                        false
                    }
                };
                if changed {
                    window.refresh();
                }
            })
            .when(has_details, |el| {
                el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    let t_now = motion_now(cx);
                    if !is_controlled {
                        let mut st = open_state.borrow_mut();
                        st.open = true;
                        st.open_changed_at = t_now;
                    }
                    if let Some(ref cb) = on_open_card {
                        cb(&true, window, cx);
                    }
                    window.refresh();
                })
            })
            .when_some(media_card_el, |el, m| el.child(m))
            .child(
                div()
                    .w_full()
                    .p(Spacing::S5)
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(Typography::TEXT_LG)
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(self.title.clone()),
                    )
                    .when_some(self.description.clone(), |el, desc| {
                        el.child(
                            div()
                                .mt(Spacing::S2)
                                .text_size(Typography::TEXT_SM)
                                .text_color(colors.text_secondary)
                                .child(desc),
                        )
                    })
                    .when_some(body_card_el, |el, b| el.child(b))
                    .when_some(footer_card_el, |el, f| el.child(f)),
            );

        if hovered {
            card_box = card_box.shadow(Shadows::raised(theme.mode));
        }

        // Quick-look modal portal when details are present and presence is mounted
        let modal_layer: Option<AnyElement> = if has_details && presence.should_render() {
            let returning = !is_open;
            let overlay_alpha = (presence.progress * 0.46).clamp(0.0, 0.46);
            let overlay_bg = Hsla::black().opacity(overlay_alpha);
            let panel_y = if reduced {
                0.0
            } else {
                (1.0 - modal_spring_t) * 18.0
            };
            let panel_alpha = presence.progress.clamp(0.0, 1.0);
            let (details_alpha, details_y) =
                card_details_reveal_sample(open_elapsed, returning, reduced);
            let viewport = window.viewport_size();
            let (rel_left, rel_top) = root_bounds
                .borrow()
                .map(|b| (-f32::from(b.origin.x), -f32::from(b.origin.y)))
                .unwrap_or((0.0, 0.0));

            let media_modal_el = self.media.as_ref().map(|m| {
                div()
                    .w_full()
                    .min_h(px(140.0))
                    .overflow_hidden()
                    .bg(colors.surface_muted)
                    .rounded_tl(Radii::SURFACE)
                    .rounded_tr(Radii::SURFACE)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(m(window, cx))
            });
            let body_modal_el = self.body.as_ref().map(|b| b(window, cx));
            let footer_modal_el = render_footer(window, cx);
            let details_modal_el = self.details.as_ref().map(|d| d(window, cx));

            let close_bg = oklab_mix(colors.surface_raised, Hsla::transparent_black(), 0.78);
            let close_border = oklab_mix(colors.border, Hsla::transparent_black(), 0.70);
            let close_fg = colors.foreground;

            let close_state_btn = state_cell.clone();
            let on_open_close = self.on_open_change.clone();
            let close_state_bg = state_cell.clone();
            let on_open_bg = self.on_open_change.clone();
            let close_state_key = state_cell.clone();
            let on_open_key = self.on_open_change.clone();
            let panel_bounds_hit = panel_bounds.clone();
            let panel_bounds_write = panel_bounds.clone();

            Some(
                deferred(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from("quick-look-overlay"),
                        ))
                        .track_focus(&focus_handle)
                        .absolute()
                        .left(px(rel_left))
                        .top(px(rel_top))
                        .w(viewport.width)
                        .h(viewport.height)
                        .bg(overlay_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(Spacing::S4)
                        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
                            if let Some(pb) = *panel_bounds_hit.borrow()
                                && pb.contains(&ev.position)
                            {
                                return;
                            }
                            let t_now = motion_now(cx);
                            if !is_controlled {
                                let mut st = close_state_bg.borrow_mut();
                                st.open = false;
                                st.open_changed_at = t_now;
                            }
                            if let Some(ref cb) = on_open_bg {
                                cb(&false, window, cx);
                            }
                            window.refresh();
                        })
                        .on_key_down(move |ev: &KeyDownEvent, window, cx| {
                            if ev.keystroke.key.as_str() == "escape" {
                                let t_now = motion_now(cx);
                                if !is_controlled {
                                    let mut st = close_state_key.borrow_mut();
                                    st.open = false;
                                    st.open_changed_at = t_now;
                                }
                                if let Some(ref cb) = on_open_key {
                                    cb(&false, window, cx);
                                }
                                window.refresh();
                            }
                        })
                        .child(
                            div()
                                .relative()
                                .top(px(panel_y))
                                .opacity(panel_alpha)
                                .w(px(CARD_QUICK_LOOK_MAX_W))
                                .max_w_full()
                                .rounded(Radii::SURFACE)
                                .border_1()
                                .border_color(colors.border)
                                .bg(colors.surface_raised)
                                .text_color(colors.foreground)
                                .shadow(Shadows::floating(theme.mode))
                                .overflow_hidden()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .child(
                                    canvas(
                                        move |bounds, _, _| {
                                            *panel_bounds_write.borrow_mut() = Some(bounds);
                                        },
                                        |_, _, _, _| {},
                                    )
                                    .size_full()
                                    .absolute()
                                    .inset_0(),
                                )
                                .when_some(media_modal_el, |el, m| el.child(m))
                                .child(
                                    div()
                                        .id(ElementId::NamedChild(
                                            self.id.clone().into(),
                                            SharedString::from("quick-look-close"),
                                        ))
                                        .absolute()
                                        .top(Spacing::S4)
                                        .right(Spacing::S4)
                                        .w(Spacing::S8)
                                        .h(Spacing::S8)
                                        .rounded(Radii::PILL)
                                        .border_1()
                                        .border_color(close_border)
                                        .bg(close_bg)
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(colors.surface_raised))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                            cx.stop_propagation();
                                            let t_now = motion_now(cx);
                                            if !is_controlled {
                                                let mut st = close_state_btn.borrow_mut();
                                                st.open = false;
                                                st.open_changed_at = t_now;
                                            }
                                            if let Some(ref cb) = on_open_close {
                                                cb(&false, window, cx);
                                            }
                                            window.refresh();
                                        })
                                        .child(
                                            canvas(
                                                |_, _, _| {},
                                                move |bounds, _, window, _| {
                                                    let cx_p = f32::from(bounds.origin.x)
                                                        + f32::from(bounds.size.width) * 0.5;
                                                    let cy_p = f32::from(bounds.origin.y)
                                                        + f32::from(bounds.size.height) * 0.5;
                                                    paint_close_icon(cx_p, cy_p, close_fg, window);
                                                },
                                            )
                                            .size_full(),
                                        ),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .p(Spacing::S6)
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(Typography::TEXT_XL)
                                                .font_medium()
                                                .text_color(colors.foreground)
                                                .child(self.title),
                                        )
                                        .when_some(self.description, |el, desc| {
                                            el.child(
                                                div()
                                                    .mt(Spacing::S2)
                                                    .text_size(Typography::TEXT_SM)
                                                    .text_color(colors.text_secondary)
                                                    .child(desc),
                                            )
                                        })
                                        .when_some(body_modal_el, |el, b| el.child(b))
                                        .when_some(footer_modal_el, |el, f| el.child(f))
                                        .when_some(details_modal_el, |el, d| {
                                            el.child(
                                                div()
                                                    .relative()
                                                    .top(px(details_y))
                                                    .opacity(details_alpha)
                                                    .mt(Spacing::S6)
                                                    .pt(Spacing::S5)
                                                    .border_t_1()
                                                    .border_color(colors.border)
                                                    .text_size(Typography::TEXT_SM)
                                                    .text_color(colors.text_secondary)
                                                    .child(d),
                                            )
                                        }),
                                ),
                        ),
                )
                .with_priority(10)
                .into_any_element(),
            )
        } else {
            None
        };

        let root_bounds_write = root_bounds.clone();
        div()
            .relative()
            .w_full()
            .min_w(px(0.0))
            .child(
                canvas(
                    move |bounds, _, _| {
                        *root_bounds_write.borrow_mut() = Some(bounds);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(card_box)
            .when_some(modal_layer, |el, m| el.child(m))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_status_word_stagger_and_details_reveal_timings() {
        let (a0, y0) = card_status_word_sample(0.02, 0, false);
        let (a1, y1) = card_status_word_sample(0.02, 2, false);
        assert!(a0 > 0.0 && y0 < 4.5);
        assert_eq!(a1, 0.0);
        assert_eq!(y1, 4.5);

        let (da_early, dy_early) = card_details_reveal_sample(0.05, false, false);
        assert_eq!(da_early, 0.0);
        assert_eq!(dy_early, 6.0);

        let (da_done, dy_done) = card_details_reveal_sample(0.40, false, false);
        assert_eq!(da_done, 1.0);
        assert_eq!(dy_done, 0.0);

        let (da_ret, _) = card_details_reveal_sample(0.40, true, false);
        assert_eq!(da_ret, 0.0);
    }
}
