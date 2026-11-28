//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/reactions/reactions.tsx` & `.module.css`
//!
//! P5 Component #3: `reactions`
//!
//! - Reaction bar for comments, posts, and release notes. Each pill shows one reaction icon and a
//!   tabular rolling count; the viewer's own reactions carry the accent tint (`accent_subtle` fill,
//!   `45% accent` mixed border, `accent_strong` foreground).
//! - Impulse KickIcon (`stiffness: 420, damping: 39`, `+11` scale velocity impulse): tapping a pill
//!   gives the icon an additive spring impulse that overshoots and settles back to `1.0`.
//! - Directional RollingCount: digits roll in the direction the count moved (`+1` up, `-1` down)
//!   while the count slot width springs on `motion.spring.morph`.
//! - Add button (`38px × 32px` pill): toggles between `+` and `×` and opens a compact floating
//!   picker (`40px × 40px` option buttons, `2px` gap) with a shared `spring.morph` gliding highlight
//!   pill and a bottom caption that names the active reaction (with a checkmark when already reacted).

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use arc_motion::{
    CubicBezier, arc_spring, arc_spring_with_options, is_reduced_motion, motion_now,
    spring::SpringOptions,
};
use arc_tokens::{
    ActiveArcTheme as _, Radii, Shadows, Spacing, SpringSpec, Typography, oklab_mix,
};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, KeyDownEvent, MouseButton,
    MouseMoveEvent, ParentElement, Pixels, RenderOnce, Role, SharedString, Styled, Window,
    assets::IconName,
    base::StyledExt as _,
    canvas, deferred, div, point,
    prelude::*,
    px, size, svg,
};

/// Change payload emitted by [`Reactions`] when a reaction is added or removed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionChange {
    pub id: SharedString,
    pub reacted: bool,
}

type ReactionChangeCallback =
    Rc<dyn Fn(&(Vec<Reaction>, ReactionChange), &mut Window, &mut App)>;

/// Spring preset (`stiffness: 420, damping: 39`) for the additive icon kick impulse.
pub const REACTION_KICK_SPRING: SpringSpec = SpringSpec::physics(420.0, 39.0);
/// Width (`40px`) of one option button inside the reaction picker tray.
pub const REACTION_PICKER_OPTION_SIZE_PX: f32 = 40.0;
/// Gap (`2px`) between option buttons inside the reaction picker tray.
pub const REACTION_PICKER_OPTION_GAP_PX: f32 = 2.0;

/// One reaction offered by the [`Reactions`] picker tray.
#[derive(Clone, Debug)]
pub struct ReactionOption {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: IconName,
}

impl ReactionOption {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
        }
    }
}

/// Active state of a single reaction pill inside [`Reactions`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reaction {
    pub id: SharedString,
    pub count: usize,
    pub reacted: bool,
}

impl Reaction {
    pub fn new(id: impl Into<SharedString>, count: usize, reacted: bool) -> Self {
        Self {
            id: id.into(),
            count,
            reacted,
        }
    }
}

/// Pure state transition helper: toggles the viewer's reaction for `id` in `current` and filters out
/// any reaction whose count drops to `0`.
pub fn toggle_reaction_list(
    current: &[Reaction],
    options: &[ReactionOption],
    target_id: &str,
) -> Option<(Vec<Reaction>, ReactionChange)> {
    if !options.iter().any(|opt| opt.id.as_ref() == target_id) {
        return None;
    }
    let existing = current
        .iter()
        .find(|r| r.id.as_ref() == target_id && r.count > 0);
    let add = !existing.map(|r| r.reacted).unwrap_or(false);
    let next_count = if add {
        existing.map(|r| r.count).unwrap_or(0) + 1
    } else {
        existing.map(|r| r.count).unwrap_or(0).saturating_sub(1)
    };

    let mut next: Vec<Reaction> = if existing.is_some() {
        current
            .iter()
            .filter_map(|r| {
                if r.id.as_ref() == target_id {
                    if next_count > 0 {
                        Some(Reaction {
                            id: r.id.clone(),
                            count: next_count,
                            reacted: add,
                        })
                    } else {
                        None
                    }
                } else if r.count > 0 {
                    Some(r.clone())
                } else {
                    None
                }
            })
            .collect()
    } else {
        let mut list: Vec<Reaction> = current
            .iter()
            .filter(|r| r.count > 0 && r.id.as_ref() != target_id)
            .cloned()
            .collect();
        list.push(Reaction {
            id: SharedString::from(target_id.to_owned()),
            count: 1,
            reacted: true,
        });
        list
    };

    // Keep only reactions that exist in `options` and have `count > 0`.
    next.retain(|r| r.count > 0 && options.iter().any(|o| o.id == r.id));

    Some((
        next,
        ReactionChange {
            id: SharedString::from(target_id.to_owned()),
            reacted: add,
        },
    ))
}

/// Computes the x-offset (`px`) of the picker tray's travelling highlight pill for `active_index`.
#[inline]
pub fn reaction_picker_highlight_x(active_index: usize) -> f32 {
    active_index as f32 * (REACTION_PICKER_OPTION_SIZE_PX + REACTION_PICKER_OPTION_GAP_PX)
}

#[derive(Clone, Debug)]
struct PillRuntime {
    last_count: usize,
    direction: f32,
    count_changed_at: f64,
    kick_velocity_pending: f32,
    hovered_at: Option<f64>,
    pressed: bool,
}

impl PillRuntime {
    fn new(count: usize, now: f64) -> Self {
        Self {
            last_count: count,
            direction: 1.0,
            count_changed_at: now - 10.0,
            kick_velocity_pending: 0.0,
            hovered_at: None,
            pressed: false,
        }
    }
}

#[derive(Clone)]
struct ReactionsInternal {
    uncontrolled: Vec<Reaction>,
    pills: HashMap<SharedString, PillRuntime>,
    picker_open: bool,
    picker_opened_at: f64,
    picker_focus_index: usize,
    picker_hovered_index: Option<usize>,
    add_hovered_at: Option<f64>,
    add_bounds: Option<Bounds<Pixels>>,
    focus_handle: FocusHandle,
}

impl ReactionsInternal {
    fn new(default_value: Vec<Reaction>, now: f64, focus_handle: FocusHandle) -> Self {
        let mut pills = HashMap::new();
        for r in &default_value {
            pills.insert(r.id.clone(), PillRuntime::new(r.count, now));
        }
        Self {
            uncontrolled: default_value,
            pills,
            picker_open: false,
            picker_opened_at: now - 10.0,
            picker_focus_index: 0,
            picker_hovered_index: None,
            add_hovered_at: None,
            add_bounds: None,
            focus_handle,
        }
    }
}

/// Reaction bar with rolling counts, additive icon kick, and floating reaction picker (`reactions`).
#[derive(IntoElement)]
pub struct Reactions {
    id: ElementId,
    label: SharedString,
    options: Vec<ReactionOption>,
    value: Option<Vec<Reaction>>,
    default_value: Vec<Reaction>,
    on_value_change: Option<ReactionChangeCallback>,
}

impl Reactions {
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = ReactionOption>,
    ) -> Self {
        Self {
            id: id.into(),
            label: SharedString::from("Reactions"),
            options: options.into_iter().collect(),
            value: None,
            default_value: Vec::new(),
            on_value_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl IntoIterator<Item = Reaction>) -> Self {
        self.value = Some(value.into_iter().collect());
        self
    }

    pub fn default_value(mut self, default_value: impl IntoIterator<Item = Reaction>) -> Self {
        self.default_value = default_value.into_iter().collect();
        self
    }

    pub fn on_value_change(
        mut self,
        callback: impl Fn(&(Vec<Reaction>, ReactionChange), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for Reactions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);
        let _ = &self.label;

        let default_init = self.default_value.clone();
        let state_cell = window
            .use_keyed_state(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("reactions-st")),
                cx,
                |_, cx| {
                    RefCell::new(ReactionsInternal::new(
                        default_init,
                        now,
                        cx.focus_handle(),
                    ))
                },
            )
            .read(cx)
            .clone();

        let is_controlled = self.value.is_some();
        let current_list: Vec<Reaction> = self
            .value
            .clone()
            .unwrap_or_else(|| state_cell.borrow().uncontrolled.clone());

        let shown: Vec<(Reaction, ReactionOption)> = current_list
            .iter()
            .filter(|r| r.count > 0)
            .filter_map(|r| {
                self.options
                    .iter()
                    .find(|o| o.id == r.id)
                    .map(|opt| (r.clone(), opt.clone()))
            })
            .collect();

        // Synchronize pill runtime states & detect count changes
        {
            let mut st = state_cell.borrow_mut();
            for (reaction, _) in &shown {
                let entry = st
                    .pills
                    .entry(reaction.id.clone())
                    .or_insert_with(|| PillRuntime::new(reaction.count, now));
                if entry.last_count != reaction.count {
                    entry.direction = if reaction.count > entry.last_count {
                        1.0
                    } else {
                        -1.0
                    };
                    entry.last_count = reaction.count;
                    entry.count_changed_at = now;
                }
            }
        }

        let options_rc = Rc::new(self.options);
        let current_rc = Rc::new(current_list);
        let on_change_cb = self.on_value_change.clone();

        let mut pill_elements: Vec<AnyElement> = Vec::with_capacity(shown.len() + 1);

        for (reaction, option) in &shown {
            let r_id = reaction.id.clone();
            let count = reaction.count;
            let reacted = reaction.reacted;

            let (direction, count_changed_at, kick_vel, hovered_at, pressed) = {
                let mut st = state_cell.borrow_mut();
                let rt = st.pills.get_mut(&r_id).expect("pill runtime");
                let kv = rt.kick_velocity_pending;
                rt.kick_velocity_pending = 0.0;
                (
                    rt.direction,
                    rt.count_changed_at,
                    kv,
                    rt.hovered_at,
                    rt.pressed,
                )
            };

            // KickIcon scale impulse (starts at 1.0, receives +11 velocity kick on add)
            let kick_key = ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("kick-{r_id}")),
            );
            let kick_scale = if reduced {
                1.0
            } else if kick_vel > 0.0 {
                arc_spring_with_options(
                    kick_key,
                    1.0,
                    SpringOptions::new(REACTION_KICK_SPRING).with_initial_velocity(kick_vel),
                    window,
                    cx,
                )
                .value
            } else {
                arc_spring(kick_key, 1.0, REACTION_KICK_SPRING, window, cx)
            };

            let icon_px = (16.0 * kick_scale.clamp(0.75, 1.35)).round();

            // RollingCount width spring & directional digit offset
            let count_text = count.to_string();
            let target_count_w = (count_text.len() as f32 * 8.4).max(8.4);
            let count_w_key = ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("count-w-{r_id}")),
            );
            let count_w = if reduced {
                target_count_w
            } else {
                arc_spring(
                    count_w_key,
                    target_count_w,
                    motion.spring.morph,
                    window,
                    cx,
                )
            };

            let count_elapsed = (now - count_changed_at).max(0.0);
            let fast_dur = motion.duration.fast.as_secs_f64().max(0.001);
            let (digit_y, digit_op) = if reduced || count_elapsed >= fast_dur {
                (0.0_f32, 1.0_f32)
            } else {
                window.request_animation_frame();
                let t = (count_elapsed / fast_dur).clamp(0.0, 1.0) as f32;
                let e = CubicBezier::from(motion.ease.enter).sample(t);
                (direction * 7.0 * (1.0 - e), e)
            };

            let is_hovered = hovered_at.is_some();
            let (pill_bg, pill_border, pill_fg) = if reacted {
                let bg = if pressed {
                    oklab_mix(colors.accent, colors.surface, 0.18)
                } else if is_hovered {
                    oklab_mix(colors.accent, colors.surface, 0.17)
                } else {
                    colors.accent_subtle
                };
                let border = if is_hovered {
                    oklab_mix(colors.accent, colors.border, 0.65)
                } else {
                    oklab_mix(colors.accent, colors.border, 0.45)
                };
                (bg, border, colors.accent_strong)
            } else {
                let bg = if pressed || is_hovered {
                    colors.surface_muted
                } else {
                    colors.surface
                };
                let border = if is_hovered {
                    colors.border_strong
                } else {
                    colors.border
                };
                let fg = if is_hovered {
                    colors.foreground
                } else {
                    colors.text_secondary
                };
                (bg, border, fg)
            };

            // Tooltip (`tip`) appears when hovered
            let show_tip = is_hovered;

            let hover_state = state_cell.clone();
            let hover_id = r_id.clone();
            let down_state = state_cell.clone();
            let down_id = r_id.clone();
            let click_state = state_cell.clone();
            let click_id = r_id.clone();
            let click_opts = options_rc.clone();
            let click_curr = current_rc.clone();
            let click_cb = on_change_cb.clone();

            let pill = div()
                .id(ElementId::NamedChild(
                    self.id.clone().into(),
                    SharedString::from(format!("pill-{r_id}")),
                ))
                .relative()
                .h(px(32.0))
                .pl(px(9.0))
                .pr(px(11.0))
                .rounded(Radii::PILL)
                .border_1()
                .border_color(pill_border)
                .bg(pill_bg)
                .text_color(pill_fg)
                .text_size(Typography::TEXT_SM)
                .font_medium()
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .on_hover(move |hovered: &bool, window, cx| {
                    let now_t = motion_now(cx);
                    if let Some(rt) = hover_state.borrow_mut().pills.get_mut(&hover_id) {
                        rt.hovered_at = if *hovered { Some(now_t) } else { None };
                        if !*hovered {
                            rt.pressed = false;
                        }
                    }
                    window.refresh();
                })
                .on_mouse_down(MouseButton::Left, move |_, window, _| {
                    if let Some(rt) = down_state.borrow_mut().pills.get_mut(&down_id) {
                        rt.pressed = true;
                    }
                    window.refresh();
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    let now_t = motion_now(cx);
                    let mut result = None;
                    {
                        let mut st = click_state.borrow_mut();
                        if let Some(rt) = st.pills.get_mut(&click_id) {
                            rt.pressed = false;
                        }
                        let base_list = if is_controlled {
                            click_curr.as_slice()
                        } else {
                            st.uncontrolled.as_slice()
                        };
                        if let Some((next_list, change)) =
                            toggle_reaction_list(base_list, click_opts.as_slice(), click_id.as_ref())
                        {
                            if change.reacted {
                                let entry = st
                                    .pills
                                    .entry(click_id.clone())
                                    .or_insert_with(|| PillRuntime::new(1, now_t));
                                entry.kick_velocity_pending += 11.0;
                            }
                            if !is_controlled {
                                st.uncontrolled = next_list.clone();
                            }
                            result = Some((next_list, change));
                        }
                    }
                    if let Some(payload) = result {
                        if let Some(cb) = &click_cb {
                            cb(&payload, window, cx);
                        }
                    }
                    window.refresh();
                })
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(option.icon.path())
                                .size(px(icon_px))
                                .text_color(pill_fg),
                        ),
                )
                .child(
                    div()
                        .w(px(count_w))
                        .h(px(18.0))
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .relative()
                                .top(px(digit_y))
                                .text_color(pill_fg.opacity(digit_op))
                                .whitespace_nowrap()
                                .child(count_text),
                        ),
                )
                .when(show_tip, |this| {
                    this.child(
                        div()
                            .absolute()
                            .bottom(px(38.0))
                            .left(px(0.0))
                            .px(px(9.0))
                            .py(px(4.0))
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_raised)
                            .shadow(Shadows::raised(theme.mode))
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.foreground)
                            .whitespace_nowrap()
                            .child(option.label.clone()),
                    )
                });

            pill_elements.push(pill.into_any_element());
        }

        // Build `+` / `×` Add reaction trigger button (`38px × 32px` pill)
        let (picker_open, add_hovered, add_bounds, picker_focus_idx, picker_hover_idx, focus_handle) =
        {
            let st = state_cell.borrow();
            (
                st.picker_open,
                st.add_hovered_at.is_some(),
                st.add_bounds,
                st.picker_focus_index,
                st.picker_hovered_index,
                st.focus_handle.clone(),
            )
        };

        let add_bg = if picker_open || add_hovered {
            colors.surface_muted
        } else {
            colors.surface
        };
        let add_border = if picker_open || add_hovered {
            colors.border_strong
        } else {
            colors.border
        };
        let add_fg = if picker_open || add_hovered {
            colors.foreground
        } else {
            colors.text_muted
        };

        let add_probe_state = state_cell.clone();
        let add_hover_state = state_cell.clone();
        let add_click_state = state_cell.clone();

        let add_btn = div()
            .id(ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from("add-trigger"),
            ))
            .relative()
            .w(px(38.0))
            .h(px(32.0))
            .rounded(Radii::PILL)
            .border_1()
            .border_color(add_border)
            .bg(add_bg)
            .text_color(add_fg)
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .child(
                canvas(
                    move |bounds, _, _| {
                        add_probe_state.borrow_mut().add_bounds = Some(bounds);
                    },
                    |_, _, _, _| {},
                )
                .size_full()
                .absolute()
                .top_0()
                .left_0(),
            )
            .child(
                svg()
                    .path(if picker_open {
                        IconName::Close.path()
                    } else {
                        IconName::Plus.path()
                    })
                    .size(px(16.0))
                    .text_color(add_fg),
            )
            .on_hover(move |hovered: &bool, window, cx| {
                let now_t = motion_now(cx);
                add_hover_state.borrow_mut().add_hovered_at =
                    if *hovered { Some(now_t) } else { None };
                window.refresh();
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                let now_t = motion_now(cx);
                let mut st = add_click_state.borrow_mut();
                st.picker_open = !st.picker_open;
                if st.picker_open {
                    st.picker_opened_at = now_t;
                    st.picker_hovered_index = None;
                }
                window.refresh();
            });

        pill_elements.push(add_btn.into_any_element());

        // Floating Picker tray when `picker_open` is true
        let picker_portal = if picker_open && !options_rc.is_empty() {
            let opt_count = options_rc.len();
            let active_idx = picker_hover_idx
                .unwrap_or(picker_focus_idx)
                .min(opt_count.saturating_sub(1));
            let highlight_target_x = reaction_picker_highlight_x(active_idx);
            let highlight_key = ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from("picker-highlight-x"),
            );
            let highlight_x = if reduced {
                highlight_target_x
            } else {
                arc_spring(
                    highlight_key,
                    highlight_target_x,
                    motion.spring.morph,
                    window,
                    cx,
                )
            };

            let tray_inner_w = opt_count as f32 * REACTION_PICKER_OPTION_SIZE_PX
                + opt_count.saturating_sub(1) as f32 * REACTION_PICKER_OPTION_GAP_PX;
            let tray_w = tray_inner_w + 10.0;
            let tray_h = 74.0_f32;

            let anchor = add_bounds.unwrap_or_else(|| {
                Bounds::new(point(px(180.0), px(120.0)), size(px(38.0), px(32.0)))
            });
            let anchor_center_x = f32::from(anchor.origin.x) + f32::from(anchor.size.width) * 0.5;
            let tray_left = (anchor_center_x - tray_w * 0.5).max(12.0);
            let anchor_top = f32::from(anchor.origin.y);
            let tray_top = if anchor_top > tray_h + 16.0 {
                anchor_top - tray_h - 8.0
            } else {
                anchor_top + f32::from(anchor.size.height) + 8.0
            };

            let mut option_buttons: Vec<AnyElement> = Vec::with_capacity(opt_count);
            for (idx, opt) in options_rc.iter().enumerate() {
                let opt_id = opt.id.clone();
                let is_lit = idx == active_idx;
                let is_reacted = shown.iter().any(|(r, _)| r.id == opt_id && r.reacted);

                let opt_scale_key = ElementId::NamedChild(
                    self.id.clone().into(),
                    SharedString::from(format!("opt-scale-{idx}")),
                );
                let opt_scale = if reduced {
                    1.0
                } else {
                    arc_spring(
                        opt_scale_key,
                        if is_lit { 1.14 } else { 1.0 },
                        motion.spring.snappy,
                        window,
                        cx,
                    )
                };
                let opt_icon_px = (20.0 * opt_scale).round();

                let opt_fg = if is_reacted {
                    colors.accent_strong
                } else if is_lit {
                    colors.foreground
                } else {
                    colors.text_secondary
                };

                let hover_st = state_cell.clone();
                let pick_st = state_cell.clone();
                let pick_opts = options_rc.clone();
                let pick_curr = current_rc.clone();
                let pick_cb = on_change_cb.clone();
                let pick_id = opt_id.clone();

                let mut opt_btn = div()
                    .id(ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from(format!("picker-opt-{opt_id}")),
                    ))
                    .relative()
                    .w(px(REACTION_PICKER_OPTION_SIZE_PX))
                    .h(px(REACTION_PICKER_OPTION_SIZE_PX))
                    .rounded(Radii::PILL)
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(is_reacted, |s| {
                        s.bg(colors.accent_subtle)
                            .border_1()
                            .border_color(oklab_mix(colors.accent, colors.border, 0.45))
                    })
                    .on_mouse_move(move |_: &MouseMoveEvent, window, _| {
                        let mut st = hover_st.borrow_mut();
                        if st.picker_hovered_index != Some(idx) {
                            st.picker_hovered_index = Some(idx);
                            st.picker_focus_index = idx;
                            window.refresh();
                        }
                    })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        let now_t = motion_now(cx);
                        let mut result = None;
                        {
                            let mut st = pick_st.borrow_mut();
                            st.picker_open = false;
                            let base_list = if is_controlled {
                                pick_curr.as_slice()
                            } else {
                                st.uncontrolled.as_slice()
                            };
                            if let Some((next_list, change)) = toggle_reaction_list(
                                base_list,
                                pick_opts.as_slice(),
                                pick_id.as_ref(),
                            ) {
                                if change.reacted {
                                    let entry = st
                                        .pills
                                        .entry(pick_id.clone())
                                        .or_insert_with(|| PillRuntime::new(1, now_t));
                                    entry.kick_velocity_pending += 11.0;
                                }
                                if !is_controlled {
                                    st.uncontrolled = next_list.clone();
                                }
                                result = Some((next_list, change));
                            }
                        }
                        if let Some(payload) = result {
                            if let Some(cb) = &pick_cb {
                                cb(&payload, window, cx);
                            }
                        }
                        window.refresh();
                    })
                    .child(
                        svg()
                            .path(opt.icon.path())
                            .size(px(opt_icon_px))
                            .text_color(opt_fg),
                    );

                if is_lit && !reduced {
                    opt_btn = opt_btn.top(px(-1.0));
                }

                option_buttons.push(opt_btn.into_any_element());
            }

            let active_opt = &options_rc[active_idx];
            let active_chosen = shown
                .iter()
                .any(|(r, _)| r.id == active_opt.id && r.reacted);
            let backdrop_state = state_cell.clone();

            Some(
                deferred(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from("picker-backdrop"),
                        ))
                        .occlude()
                        .absolute()
                        .inset_0()
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            backdrop_state.borrow_mut().picker_open = false;
                            window.refresh();
                        })
                        .child(
                            div()
                                .id(ElementId::NamedChild(
                                    self.id.clone().into(),
                                    SharedString::from("picker-tray"),
                                ))
                                .absolute()
                                .left(px(tray_left))
                                .top(px(tray_top))
                                .p(px(5.0))
                                .rounded(Radii::PANEL)
                                .border_1()
                                .border_color(colors.border)
                                .bg(colors.surface_raised)
                                .shadow(Shadows::floating(theme.mode))
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .child(
                                    div()
                                        .relative()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(REACTION_PICKER_OPTION_GAP_PX))
                                        .child(
                                            div()
                                                .absolute()
                                                .top_0()
                                                .left(px(highlight_x))
                                                .w(px(REACTION_PICKER_OPTION_SIZE_PX))
                                                .h(px(REACTION_PICKER_OPTION_SIZE_PX))
                                                .rounded(Radii::PILL)
                                                .bg(colors.surface_muted),
                                        )
                                        .children(option_buttons),
                                )
                                .child(
                                    div()
                                        .h(px(22.0))
                                        .w_full()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(4.0))
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_secondary)
                                        .when(active_chosen, |s| {
                                            s.child(
                                                svg()
                                                    .path(IconName::Check.path())
                                                    .size(px(12.0))
                                                    .text_color(colors.accent_strong),
                                            )
                                        })
                                        .child(active_opt.label.clone()),
                                ),
                        ),
                )
                .with_priority(130)
                .into_any_element(),
            )
        } else {
            None
        };

        let key_state = state_cell.clone();
        let key_opts = options_rc.clone();
        let key_curr = current_rc.clone();
        let key_cb = on_change_cb.clone();

        div()
            .id(self.id)
            .role(Role::Group)
            .track_focus(&focus_handle)
            .relative()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let count = key_opts.len();
                if count == 0 {
                    return;
                }
                let mut result = None;
                {
                    let mut st = key_state.borrow_mut();
                    if !st.picker_open {
                        return;
                    }
                    match key {
                        "escape" => {
                            st.picker_open = false;
                            window.refresh();
                            return;
                        }
                        "right" | "down" => {
                            st.picker_hovered_index = None;
                            st.picker_focus_index = (st.picker_focus_index + 1) % count;
                            window.refresh();
                            return;
                        }
                        "left" | "up" => {
                            st.picker_hovered_index = None;
                            st.picker_focus_index = (st.picker_focus_index + count - 1) % count;
                            window.refresh();
                            return;
                        }
                        "home" => {
                            st.picker_hovered_index = None;
                            st.picker_focus_index = 0;
                            window.refresh();
                            return;
                        }
                        "end" => {
                            st.picker_hovered_index = None;
                            st.picker_focus_index = count - 1;
                            window.refresh();
                            return;
                        }
                        "enter" | "space" | " " => {
                            let idx = st.picker_focus_index.min(count - 1);
                            let pick_id = key_opts[idx].id.clone();
                            st.picker_open = false;
                            let base_list = if is_controlled {
                                key_curr.as_slice()
                            } else {
                                st.uncontrolled.as_slice()
                            };
                            if let Some((next_list, change)) = toggle_reaction_list(
                                base_list,
                                key_opts.as_slice(),
                                pick_id.as_ref(),
                            ) {
                                if change.reacted {
                                    let now_t = motion_now(cx);
                                    let entry = st
                                        .pills
                                        .entry(pick_id.clone())
                                        .or_insert_with(|| PillRuntime::new(1, now_t));
                                    entry.kick_velocity_pending += 11.0;
                                }
                                if !is_controlled {
                                    st.uncontrolled = next_list.clone();
                                }
                                result = Some((next_list, change));
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(payload) = result {
                    if let Some(cb) = &key_cb {
                        cb(&payload, window, cx);
                    }
                    window.refresh();
                }
            })
            .children(pill_elements)
            .children(picker_portal)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_options() -> Vec<ReactionOption> {
        vec![
            ReactionOption::new("heart", "Love", IconName::Heart),
            ReactionOption::new("star", "Star", IconName::Star),
            ReactionOption::new("bell", "Subscribe", IconName::Bell),
        ]
    }

    #[test]
    fn toggle_reaction_list_adds_increments_and_removes_when_count_hits_zero() {
        let opts = sample_options();
        let initial = vec![
            Reaction::new("heart", 3, false),
            Reaction::new("star", 1, true),
        ];

        // Adding viewer's reaction to `heart` increments count 3 -> 4 and marks reacted = true
        let (after_heart, change1) =
            toggle_reaction_list(&initial, &opts, "heart").expect("valid option");
        assert_eq!(
            change1,
            ReactionChange {
                id: SharedString::from("heart"),
                reacted: true
            }
        );
        assert_eq!(after_heart[0].count, 4);
        assert!(after_heart[0].reacted);

        // Removing viewer's sole reaction on `star` drops count 1 -> 0 and removes the pill
        let (after_star, change2) =
            toggle_reaction_list(&after_heart, &opts, "star").expect("valid option");
        assert_eq!(
            change2,
            ReactionChange {
                id: SharedString::from("star"),
                reacted: false
            }
        );
        assert_eq!(after_star.len(), 1);
        assert_eq!(after_star[0].id.as_ref(), "heart");

        // Adding a brand-new reaction `bell` appends it with count = 1, reacted = true
        let (after_bell, change3) =
            toggle_reaction_list(&after_star, &opts, "bell").expect("valid option");
        assert!(change3.reacted);
        assert_eq!(after_bell.len(), 2);
        assert_eq!(after_bell[1], Reaction::new("bell", 1, true));
    }

    #[test]
    fn reaction_picker_highlight_x_steps_by_42px() {
        assert!((reaction_picker_highlight_x(0) - 0.0).abs() < 1e-6);
        assert!((reaction_picker_highlight_x(1) - 42.0).abs() < 1e-6);
        assert!((reaction_picker_highlight_x(3) - 126.0).abs() < 1e-6);
    }
}
