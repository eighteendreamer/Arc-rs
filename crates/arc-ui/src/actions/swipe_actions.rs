//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/swipe-actions/swipe-actions.tsx` & `.module.css`
//!
//! P5 Component #2: `swipe-actions`
//!
//! - Mail-inbox style list where rows reveal `leading` (left) or `trailing` (right) actions on horizontal swipe.
//! - Resting action width: `ACTION_WIDTH = 76px`; drag slop: `8px`; velocity projection: `0.10s`;
//!   flick speed threshold: `900 px/s`; past-limit rubber-band resistance (`0.55` coefficient).
//! - Revealed actions share the uncovered width evenly, scale their icon (`0.6 -> 1.0`) and fade in
//!   their label (`72% -> 96%` of `76px`).
//! - Full swipe threshold (`max(open_width + 48px, row_width * 0.56)`): stretches the outermost action
//!   across the revealed area on `motion.spring.morph` (`cover: 0 -> 1`).
//! - Only one row stays open at a time across the list; every row also includes a `More actions` (`⋯`)
//!   button and accessible floating menu with the same actions for keyboard / mouse users.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use arc_motion::{
    arc_spring, arc_spring_with_options, is_reduced_motion, motion_now, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Spacing, Typography, oklab_mix};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Role,
    SharedString, Styled, Window, assets::IconName, base::StyledExt as _, canvas, deferred, div,
    point, prelude::*, px, size, svg,
};

type ActionCallback = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// Resting width (`76px`) of one revealed action button.
pub const SWIPE_ACTION_WIDTH_PX: f64 = 76.0;
/// Pointer movement (`8px`) required before locking into a horizontal swipe.
pub const SWIPE_SLOP_PX: f64 = 8.0;
/// Seconds of travel (`0.10s`) projected from release velocity.
pub const SWIPE_PROJECTION_SECS: f64 = 0.10;
/// Release speed (`900 px/s`) that counts as an outward flick.
pub const SWIPE_FLICK_VELOCITY: f64 = 900.0;

#[inline]
fn clamp01(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

/// Asymptotic rubber-band curve (`0.55` factor) past the action stop.
#[inline]
pub fn swipe_rubber_band(overshoot: f64, dimension: f64) -> f64 {
    let dim = dimension.max(1.0);
    (1.0 - 1.0 / (overshoot.max(0.0) * 0.55 / dim + 1.0)) * dim
}

/// Computes the full-swipe arm threshold (`max(open_width + 48, row_width * 0.56)`).
#[inline]
pub fn swipe_full_threshold(open_width: f64, row_width: f64) -> f64 {
    (open_width + 48.0).max(row_width * 0.56)
}

/// Constrains raw horizontal displacement `raw_x` given the side's action count, `full_swipe`, and `row_width`.
#[inline]
pub fn swipe_constrain_x(raw_x: f64, action_count: usize, full_swipe: bool, row_width: f64) -> f64 {
    if raw_x == 0.0 {
        return 0.0;
    }
    let dim = if row_width > 1.0 { row_width } else { 360.0 };
    let open_width = action_count as f64 * SWIPE_ACTION_WIDTH_PX;
    let limit = if action_count == 0 {
        0.0
    } else if full_swipe {
        dim
    } else {
        open_width
    };
    let distance = raw_x.abs();
    let constrained = if distance <= limit {
        distance
    } else {
        limit + swipe_rubber_band(distance - limit, dim)
    };
    raw_x.signum() * constrained
}

/// Computes the visual metrics of a single revealed action layer (`rank` from inner `0` to outer `count - 1`).
///
/// Returns `(inner_inset_px, width_px, icon_reveal_0_to_1, label_reveal_0_to_1)`.
#[inline]
pub fn swipe_action_layer_metrics(
    revealed_px: f64,
    rank: usize,
    count: usize,
    cover_rank: Option<usize>,
    cover_progress: f64,
) -> (f64, f64, f64, f64) {
    if count == 0 || revealed_px <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let progress = clamp01(cover_progress);
    let share = revealed_px / (count as f64);

    let edge_inset = |r: usize| -> f64 {
        if r >= count {
            return 0.0;
        }
        let base = ((count - r) as f64) * revealed_px / (count as f64);
        if cover_rank == Some(r) {
            base + progress * (revealed_px - base)
        } else if let Some(cr) = cover_rank {
            if r > cr {
                base * (1.0 - progress)
            } else {
                base
            }
        } else {
            base
        }
    };

    let inner_inset = edge_inset(rank);
    let outer_inset = edge_inset(rank + 1);
    let width = (inner_inset - outer_inset).max(0.0);

    let own_icon = clamp01((share - SWIPE_ACTION_WIDTH_PX * 0.25) / (SWIPE_ACTION_WIDTH_PX * 0.55));
    let icon_reveal = if cover_rank == Some(rank) {
        own_icon.max(progress)
    } else if cover_rank.is_none() {
        own_icon
    } else {
        own_icon * (1.0 - progress)
    };

    let own_label =
        clamp01((share - SWIPE_ACTION_WIDTH_PX * 0.72) / (SWIPE_ACTION_WIDTH_PX * 0.24));
    let label_reveal = if cover_rank == Some(rank) {
        own_label.max(progress)
    } else if cover_rank.is_none() {
        own_label
    } else {
        own_label * (1.0 - progress)
    };

    (inner_inset, width, icon_reveal, label_reveal)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwipeSide {
    Leading,
    Trailing,
}

impl SwipeSide {
    #[inline]
    pub const fn direction(self) -> f64 {
        match self {
            Self::Leading => 1.0,
            Self::Trailing => -1.0,
        }
    }

    #[inline]
    pub fn from_offset(x: f64) -> Option<Self> {
        if x > 0.0 {
            Some(Self::Leading)
        } else if x < 0.0 {
            Some(Self::Trailing)
        } else {
            None
        }
    }
}

/// Semantic colour fill of a [`SwipeAction`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SwipeActionTone {
    #[default]
    Neutral,
    Accent,
    Danger,
}

/// One action revealed under the leading or trailing edge of a [`SwipeActionsRow`].
#[derive(Clone)]
pub struct SwipeAction {
    pub label: SharedString,
    pub icon: IconName,
    pub tone: SwipeActionTone,
    pub keep_row: bool,
    pub on_select: Option<ActionCallback>,
}

impl SwipeAction {
    pub fn new(label: impl Into<SharedString>, icon: IconName) -> Self {
        Self {
            label: label.into(),
            icon,
            tone: SwipeActionTone::Neutral,
            keep_row: false,
            on_select: None,
        }
    }

    pub fn tone(mut self, tone: SwipeActionTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn keep_row(mut self, keep_row: bool) -> Self {
        self.keep_row = keep_row;
        self
    }

    pub fn on_select(mut self, callback: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }
}

/// One swipeable row inside [`SwipeActions`].
pub struct SwipeActionsRow {
    id: SharedString,
    label: SharedString,
    leading: Vec<SwipeAction>,
    trailing: Vec<SwipeAction>,
    full_swipe: bool,
    body: Option<AnyElement>,
}

impl SwipeActionsRow {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        body: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading: Vec::new(),
            trailing: Vec::new(),
            full_swipe: true,
            body: Some(body.into_any_element()),
        }
    }

    pub fn leading(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
        self.leading = actions.into_iter().collect();
        self
    }

    pub fn trailing(mut self, actions: impl IntoIterator<Item = SwipeAction>) -> Self {
        self.trailing = actions.into_iter().collect();
        self
    }

    pub fn full_swipe(mut self, full_swipe: bool) -> Self {
        self.full_swipe = full_swipe;
        self
    }
}

#[derive(Clone, Copy, Debug)]
struct DragSession {
    start_x: f64,
    start_y: f64,
    origin_x: f64,
    locked_x: bool,
    locked_y: bool,
    samples: [(f64, f64); 12],
    sample_len: usize,
}

impl DragSession {
    fn new(start_x: f64, start_y: f64, origin_x: f64, now_secs: f64) -> Self {
        let mut samples = [(0.0, 0.0); 12];
        samples[0] = (now_secs, start_x);
        Self {
            start_x,
            start_y,
            origin_x,
            locked_x: false,
            locked_y: false,
            samples,
            sample_len: 1,
        }
    }

    fn push_sample(&mut self, now_secs: f64, client_x: f64) {
        if self.sample_len < 12 {
            self.samples[self.sample_len] = (now_secs, client_x);
            self.sample_len += 1;
        } else {
            self.samples.copy_within(1..12, 0);
            self.samples[11] = (now_secs, client_x);
        }
    }

    fn velocity_px_per_sec(&self) -> f64 {
        if self.sample_len < 2 {
            return 0.0;
        }
        let (last_t, last_x) = self.samples[self.sample_len - 1];
        let mut first = self.samples[self.sample_len - 1];
        for i in 0..self.sample_len {
            if last_t - self.samples[i].0 <= 0.080 {
                first = self.samples[i];
                break;
            }
        }
        let elapsed = last_t - first.0;
        if elapsed > 1e-4 {
            (last_x - first.1) / elapsed
        } else {
            0.0
        }
    }
}

#[derive(Clone)]
struct RowRuntime {
    x_current: f64,
    x_target: f64,
    release_velocity: f32,
    cover_current: f64,
    cover_target: f64,
    covering: Option<(SwipeSide, usize)>,
    armed: bool,
    drag: Option<DragSession>,
    row_bounds: Option<Bounds<Pixels>>,
    more_bounds: Option<Bounds<Pixels>>,
    swallow_click: bool,
    focus_handle: FocusHandle,
}

impl RowRuntime {
    fn new(cx: &mut App) -> Self {
        Self {
            x_current: 0.0,
            x_target: 0.0,
            release_velocity: 0.0,
            cover_current: 0.0,
            cover_target: 0.0,
            covering: None,
            armed: false,
            drag: None,
            row_bounds: None,
            more_bounds: None,
            swallow_click: false,
            focus_handle: cx.focus_handle(),
        }
    }

    fn row_width(&self) -> f64 {
        self.row_bounds
            .map(|b| f64::from(b.size.width).max(200.0))
            .unwrap_or(420.0)
    }

    fn stretch_to(&mut self, target: f64, reduced: bool) {
        self.cover_target = target;
        if reduced {
            self.cover_current = target;
        }
    }

    fn settle_to(&mut self, target: f64, velocity: f64, reduced: bool) {
        if self.armed || (target != 0.0 && self.cover_target != 0.0) {
            self.stretch_to(0.0, reduced);
        }
        self.armed = false;
        self.x_target = target;
        let from = self.x_current;
        let toward_home = target == 0.0 && velocity.signum() == -from.signum();
        let launch = if toward_home {
            velocity.signum() * velocity.abs().min(from.abs() * 12.0)
        } else {
            velocity
        };
        self.release_velocity = launch as f32;
        if reduced {
            self.x_current = target;
            if target == 0.0 {
                self.cover_current = 0.0;
                self.cover_target = 0.0;
                self.covering = None;
            }
        }
    }
}

#[derive(Clone, Default)]
struct SwipeGroupState {
    open_row_id: Option<SharedString>,
    menu_row_id: Option<SharedString>,
    rows: HashMap<SharedString, RowRuntime>,
}

/// Mail-inbox style list with horizontal swipe-to-reveal and full-swipe actions (`swipe-actions`).
#[derive(IntoElement)]
pub struct SwipeActions {
    id: ElementId,
    label: SharedString,
    rows: Vec<SwipeActionsRow>,
}

impl SwipeActions {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            rows: Vec::new(),
        }
    }

    pub fn row(mut self, row: SwipeActionsRow) -> Self {
        self.rows.push(row);
        self
    }

    pub fn rows(mut self, rows: impl IntoIterator<Item = SwipeActionsRow>) -> Self {
        self.rows.extend(rows);
        self
    }
}

impl RenderOnce for SwipeActions {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let _ = &self.label;

        let state_cell = window
            .use_keyed_state(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("group-state")),
                cx,
                |_, _| RefCell::new(SwipeGroupState::default()),
            )
            .read(cx)
            .clone();

        {
            let mut state = state_cell.borrow_mut();
            let open_id = state.open_row_id.clone();
            for row in &self.rows {
                let entry = state
                    .rows
                    .entry(row.id.clone())
                    .or_insert_with(|| RowRuntime::new(cx));
                if open_id.as_ref() != Some(&row.id)
                    && entry.drag.is_none()
                    && entry.x_target != 0.0
                {
                    entry.settle_to(0.0, 0.0, reduced);
                }
            }
        }

        if self.rows.is_empty() {
            return div().id(self.id).into_any_element();
        }

        let total_rows = self.rows.len();
        let mut rendered_rows = Vec::with_capacity(total_rows);
        let mut open_menu_portal: Option<AnyElement> = None;

        for (row_idx, mut row) in self.rows.into_iter().enumerate() {
            let row_id = row.id.clone();
            let leading = Rc::new(row.leading);
            let trailing = Rc::new(row.trailing);
            let full_swipe = row.full_swipe;
            let is_last = row_idx + 1 == total_rows;

            let (
                is_dragging_x,
                drag_x,
                x_target,
                release_vel,
                cover_target,
                covering,
                is_menu_open,
                focus_handle,
                more_bounds,
            ) = {
                let state = state_cell.borrow();
                let rt = state.rows.get(&row_id).expect("row initialized");
                let dragging_x = rt.drag.map(|d| d.locked_x).unwrap_or(false);
                (
                    dragging_x,
                    rt.x_current,
                    rt.x_target,
                    rt.release_velocity,
                    rt.cover_target,
                    rt.covering,
                    state.menu_row_id.as_ref() == Some(&row_id),
                    rt.focus_handle.clone(),
                    rt.more_bounds,
                )
            };

            let x_key = ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("x-spring-{row_id}")),
            );
            let cover_key = ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("cover-spring-{row_id}")),
            );
            let x_spec = if x_target == 0.0 {
                motion.spring.smooth
            } else {
                motion.spring.snappy
            };

            let x_current = if is_dragging_x || reduced {
                let v = if is_dragging_x { drag_x } else { x_target };
                let _ = arc_spring_with_options(
                    x_key,
                    v as f32,
                    SpringOptions::new(x_spec).with_initial_value(v as f32),
                    window,
                    cx,
                );
                v
            } else {
                f64::from(
                    arc_spring_with_options(
                        x_key,
                        x_target as f32,
                        SpringOptions::new(x_spec).with_initial_velocity(release_vel),
                        window,
                        cx,
                    )
                    .value,
                )
            };

            let cover_current = if reduced {
                let _ = arc_spring_with_options(
                    cover_key,
                    cover_target as f32,
                    SpringOptions::new(motion.spring.morph).with_initial_value(cover_target as f32),
                    window,
                    cx,
                );
                cover_target
            } else {
                f64::from(arc_spring(
                    cover_key,
                    cover_target as f32,
                    motion.spring.morph,
                    window,
                    cx,
                ))
            };

            {
                let mut state = state_cell.borrow_mut();
                if let Some(rt) = state.rows.get_mut(&row_id) {
                    rt.x_current = x_current;
                    rt.cover_current = cover_current;
                    rt.release_velocity = 0.0;
                    if x_target == 0.0 && x_current.abs() < 0.5 && !is_dragging_x {
                        rt.covering = None;
                    }
                }
            }

            // Measure row bounds for width-dependent full-swipe threshold & rubber-band
            let bounds_state = state_cell.clone();
            let bounds_row_id = row_id.clone();
            let bounds_probe = canvas(
                move |bounds, _, _| {
                    if let Some(rt) = bounds_state.borrow_mut().rows.get_mut(&bounds_row_id) {
                        rt.row_bounds = Some(bounds);
                    }
                },
                |_, _, _, _| {},
            )
            .size_full()
            .absolute()
            .top_0()
            .left_0();

            // Render revealed action layers behind the content
            let mut action_layers: Vec<AnyElement> = Vec::new();
            let revealed_side = SwipeSide::from_offset(x_current);
            if let Some(side) = revealed_side {
                let revealed_px = x_current.abs();
                let side_actions = match side {
                    SwipeSide::Leading => leading.as_slice(),
                    SwipeSide::Trailing => trailing.as_slice(),
                };
                let count = side_actions.len();
                let cover_rank = covering.and_then(|(c_side, c_idx)| {
                    if c_side == side && count > 0 {
                        Some(match side {
                            SwipeSide::Leading => count.saturating_sub(1).saturating_sub(c_idx),
                            SwipeSide::Trailing => c_idx,
                        })
                    } else {
                        None
                    }
                });

                let neutral_bg = oklab_mix(colors.foreground, colors.surface, 0.20);
                for (action_idx, action) in side_actions.iter().enumerate() {
                    let rank = match side {
                        SwipeSide::Leading => count - 1 - action_idx,
                        SwipeSide::Trailing => action_idx,
                    };
                    let (inner_inset, layer_w, icon_reveal, label_reveal) =
                        swipe_action_layer_metrics(
                            revealed_px,
                            rank,
                            count,
                            cover_rank,
                            cover_current,
                        );
                    let (layer_bg, layer_fg) = match action.tone {
                        SwipeActionTone::Neutral => (neutral_bg, colors.foreground),
                        SwipeActionTone::Accent => (colors.accent, colors.accent_foreground),
                        SwipeActionTone::Danger => (colors.danger, colors.background),
                    };
                    let icon_scale = 0.6 + 0.4 * icon_reveal;
                    let icon_px = (20.0 * icon_scale).round().max(12.0);
                    let action_cb = action.on_select.clone();
                    let click_state = state_cell.clone();
                    let click_row_id = row_id.clone();

                    let mut layer = div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from(format!("action-{row_id}-{side:?}-{action_idx}")),
                        ))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(px(layer_w.max(1.0) as f32))
                        .bg(layer_bg)
                        .text_color(layer_fg)
                        .cursor_pointer()
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(3.0))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            let red = is_reduced_motion(cx);
                            {
                                let mut st = click_state.borrow_mut();
                                if let Some(rt) = st.rows.get_mut(&click_row_id) {
                                    rt.covering = Some((side, action_idx));
                                    rt.settle_to(0.0, 0.0, red);
                                }
                                st.open_row_id = None;
                            }
                            if let Some(cb) = &action_cb {
                                cb(&(), window, cx);
                            }
                            window.refresh();
                        });

                    layer = match side {
                        SwipeSide::Leading => {
                            layer.left(px((inner_inset - layer_w).max(0.0) as f32))
                        }
                        SwipeSide::Trailing => {
                            layer.right(px((inner_inset - layer_w).max(0.0) as f32))
                        }
                    };

                    layer = layer
                        .child(
                            svg()
                                .path(action.icon.path())
                                .size(px(icon_px as f32))
                                .text_color(layer_fg.opacity(icon_reveal as f32)),
                        )
                        .child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .font_medium()
                                .whitespace_nowrap()
                                .text_color(layer_fg.opacity(label_reveal as f32))
                                .child(action.label.clone()),
                        );

                    action_layers.push(layer.into_any_element());
                }
            }

            // Build `More actions` trigger button
            let has_any_actions = !leading.is_empty() || !trailing.is_empty();
            let more_button = if has_any_actions {
                let more_state_probe = state_cell.clone();
                let more_row_id_probe = row_id.clone();
                let more_state_click = state_cell.clone();
                let more_row_id_click = row_id.clone();

                let more_bg = if is_menu_open {
                    colors.surface_muted
                } else {
                    gpui_kit::transparent_black()
                };
                let more_fg = if is_menu_open {
                    colors.foreground
                } else {
                    colors.text_muted
                };

                Some(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from(format!("more-{row_id}")),
                        ))
                        .relative()
                        .w(px(32.0))
                        .h(px(32.0))
                        .flex_none()
                        .rounded(px(8.0))
                        .bg(more_bg)
                        .text_color(more_fg)
                        .hover(|s| s.bg(colors.surface_muted).text_color(colors.foreground))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            canvas(
                                move |bounds, _, _| {
                                    if let Some(rt) = more_state_probe
                                        .borrow_mut()
                                        .rows
                                        .get_mut(&more_row_id_probe)
                                    {
                                        rt.more_bounds = Some(bounds);
                                    }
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
                                .path(IconName::Ellipsis.path())
                                .size(px(18.0))
                                .text_color(more_fg),
                        )
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            let red = is_reduced_motion(cx);
                            {
                                let mut st = more_state_click.borrow_mut();
                                if st.menu_row_id.as_ref() == Some(&more_row_id_click) {
                                    st.menu_row_id = None;
                                } else {
                                    st.menu_row_id = Some(more_row_id_click.clone());
                                    if let Some(open_id) = st.open_row_id.take()
                                        && let Some(rt) = st.rows.get_mut(&open_id)
                                    {
                                        rt.settle_to(0.0, 0.0, red);
                                    }
                                }
                            }
                            window.refresh();
                        })
                        .into_any_element(),
                )
            } else {
                None
            };

            // Build floating menu portal if this row's menu is open
            if is_menu_open {
                let anchor = more_bounds.unwrap_or_else(|| {
                    Bounds::new(point(px(280.0), px(120.0)), size(px(32.0), px(32.0)))
                });
                let menu_w = px(184.0);
                let menu_left = (anchor.origin.x + anchor.size.width - menu_w).max(px(12.0));
                let menu_top = anchor.origin.y + anchor.size.height + px(6.0);

                let backdrop_state = state_cell.clone();
                let mut menu_items_list: Vec<AnyElement> = Vec::new();
                let all_actions: Vec<(SwipeSide, usize, SwipeAction)> = leading
                    .iter()
                    .enumerate()
                    .map(|(i, a)| (SwipeSide::Leading, i, a.clone()))
                    .chain(
                        trailing
                            .iter()
                            .enumerate()
                            .map(|(i, a)| (SwipeSide::Trailing, i, a.clone())),
                    )
                    .collect();

                for (order, (_side, _idx, action)) in all_actions.into_iter().enumerate() {
                    let is_danger = action.tone == SwipeActionTone::Danger;
                    let item_fg = if is_danger {
                        colors.danger
                    } else {
                        colors.foreground
                    };
                    let icon_fg = if is_danger {
                        colors.danger
                    } else {
                        colors.text_secondary
                    };
                    let hover_bg = if is_danger {
                        oklab_mix(colors.danger, colors.surface_raised, 0.08)
                    } else {
                        colors.surface_muted
                    };
                    let item_state = state_cell.clone();
                    let item_cb = action.on_select.clone();
                    let item_row_id = row_id.clone();

                    menu_items_list.push(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from(format!("menu-item-{item_row_id}-{order}")),
                            ))
                            .min_h(px(30.0))
                            .px(px(10.0))
                            .rounded(px(6.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .cursor_pointer()
                            .text_size(Typography::TEXT_SM)
                            .text_color(item_fg)
                            .hover(move |s| s.bg(hover_bg))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                item_state.borrow_mut().menu_row_id = None;
                                if let Some(cb) = &item_cb {
                                    cb(&(), window, cx);
                                }
                                window.refresh();
                            })
                            .child(
                                svg()
                                    .path(action.icon.path())
                                    .size(px(16.0))
                                    .text_color(icon_fg),
                            )
                            .child(action.label)
                            .into_any_element(),
                    );
                }

                open_menu_portal = Some(
                    deferred(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from(format!("menu-backdrop-{row_id}")),
                            ))
                            .occlude()
                            .absolute()
                            .inset_0()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                backdrop_state.borrow_mut().menu_row_id = None;
                                window.refresh();
                            })
                            .child(
                                div()
                                    .absolute()
                                    .left(menu_left)
                                    .top(menu_top)
                                    .min_w(menu_w)
                                    .p(px(5.0))
                                    .rounded(Radii::PANEL)
                                    .bg(colors.surface_raised)
                                    .border_1()
                                    .border_color(colors.border)
                                    .shadow(Shadows::floating(theme.mode))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .children(menu_items_list),
                            ),
                    )
                    .with_priority(120)
                    .into_any_element(),
                );
            }

            // Pointer gesture handlers on the row content surface
            let down_state = state_cell.clone();
            let down_row_id = row_id.clone();

            let move_state = state_cell.clone();
            let move_row_id = row_id.clone();
            let move_leading = leading.clone();
            let move_trailing = trailing.clone();

            let up_state = state_cell.clone();
            let up_row_id = row_id.clone();
            let up_leading = leading.clone();
            let up_trailing = trailing.clone();

            let key_state = state_cell.clone();
            let key_row_id = row_id.clone();
            let _ = &row.label;

            let content = div()
                .id(ElementId::NamedChild(
                    self.id.clone().into(),
                    SharedString::from(format!("content-{row_id}")),
                ))
                .relative()
                .left(px(x_current as f32))
                .w_full()
                .min_h(px(64.0))
                .pl(Spacing::S4)
                .pr(Spacing::S2)
                .py(Spacing::S3)
                .bg(colors.surface)
                .flex()
                .flex_row()
                .items_center()
                .gap(Spacing::S2)
                .cursor_grab()
                .when(!is_last, |this| {
                    this.border_b_1().border_color(colors.border)
                })
                .child(div().flex_1().min_w_0().children(row.body.take()))
                .children(more_button);

            let row_el = div()
                .id(ElementId::NamedChild(
                    self.id.clone().into(),
                    SharedString::from(format!("row-{row_id}")),
                ))
                .track_focus(&focus_handle)
                .relative()
                .w_full()
                .overflow_hidden()
                .child(bounds_probe)
                .children(action_layers)
                .child(content)
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        let red = is_reduced_motion(cx);
                        let mut st = key_state.borrow_mut();
                        st.menu_row_id = None;
                        if let Some(rt) = st.rows.get_mut(&key_row_id) {
                            rt.settle_to(0.0, 0.0, red);
                        }
                        if st.open_row_id.as_ref() == Some(&key_row_id) {
                            st.open_row_id = None;
                        }
                        window.refresh();
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, cx| {
                        let now = motion_now(cx);
                        let red = is_reduced_motion(cx);
                        let mut st = down_state.borrow_mut();
                        st.menu_row_id = None;
                        // Close any other open row when touching this row
                        if let Some(prev_open) = st.open_row_id.clone()
                            && prev_open != down_row_id
                        {
                            if let Some(other_rt) = st.rows.get_mut(&prev_open) {
                                other_rt.settle_to(0.0, 0.0, red);
                            }
                            st.open_row_id = None;
                        }
                        if let Some(rt) = st.rows.get_mut(&down_row_id) {
                            rt.swallow_click = false;
                            rt.drag = Some(DragSession::new(
                                f64::from(event.position.x),
                                f64::from(event.position.y),
                                rt.x_current,
                                now,
                            ));
                        }
                        window.refresh();
                    },
                )
                .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                    if event.pressed_button != Some(MouseButton::Left) {
                        return;
                    }
                    let now = motion_now(cx);
                    let red = is_reduced_motion(cx);
                    let client_x = f64::from(event.position.x);
                    let client_y = f64::from(event.position.y);

                    let mut st = move_state.borrow_mut();
                    let mut became_open = false;
                    if let Some(rt) = st.rows.get_mut(&move_row_id) {
                        let row_w = rt.row_width();
                        let Some(mut drag) = rt.drag else {
                            return;
                        };
                        if drag.locked_y {
                            return;
                        }
                        if !drag.locked_x {
                            let dx = client_x - drag.start_x;
                            let dy = client_y - drag.start_y;
                            if dx.hypot(dy) < SWIPE_SLOP_PX {
                                return;
                            }
                            if dy.abs() > dx.abs() {
                                drag.locked_y = true;
                                rt.drag = Some(drag);
                                return;
                            }
                            drag.locked_x = true;
                            drag.start_x = client_x;
                            became_open = true;
                        }

                        let raw = drag.origin_x + (client_x - drag.start_x);
                        let side = SwipeSide::from_offset(raw);
                        let side_count = match side {
                            Some(SwipeSide::Leading) => move_leading.len(),
                            Some(SwipeSide::Trailing) => move_trailing.len(),
                            None => 0,
                        };
                        let value = swipe_constrain_x(raw, side_count, full_swipe, row_w);
                        rt.x_current = value;
                        rt.x_target = value;
                        drag.push_sample(now, client_x);
                        rt.drag = Some(drag);

                        // Full-swipe arm check with 20px hysteresis
                        if let Some(s) = SwipeSide::from_offset(value) {
                            let count = match s {
                                SwipeSide::Leading => move_leading.len(),
                                SwipeSide::Trailing => move_trailing.len(),
                            };
                            let open_w = count as f64 * SWIPE_ACTION_WIDTH_PX;
                            let limit = swipe_full_threshold(open_w, row_w);
                            let can_commit = full_swipe && count > 0;
                            let trigger = if rt.armed { limit - 20.0 } else { limit };
                            let next_armed = can_commit && value.abs() > trigger;
                            if next_armed != rt.armed {
                                rt.armed = next_armed;
                                if next_armed {
                                    let outermost = match s {
                                        SwipeSide::Leading => 0,
                                        SwipeSide::Trailing => count.saturating_sub(1),
                                    };
                                    rt.covering = Some((s, outermost));
                                }
                                rt.stretch_to(if next_armed { 1.0 } else { 0.0 }, red);
                            }
                        } else if rt.armed {
                            rt.armed = false;
                            rt.stretch_to(0.0, red);
                        }
                    }
                    if became_open {
                        st.open_row_id = Some(move_row_id.clone());
                    }
                    window.refresh();
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |event: &MouseUpEvent, window, cx| {
                        let now = motion_now(cx);
                        let red = is_reduced_motion(cx);
                        let client_x = f64::from(event.position.x);

                        let mut committed_cb: Option<ActionCallback> = None;
                        {
                            let mut st = up_state.borrow_mut();
                            let mut next_open_id = st.open_row_id.clone();

                            if let Some(rt) = st.rows.get_mut(&up_row_id) {
                                let row_w = rt.row_width();
                                if let Some(mut drag) = rt.drag.take() {
                                    if drag.locked_x {
                                        rt.swallow_click = true;
                                        drag.push_sample(now, client_x);
                                        let velocity = drag.velocity_px_per_sec();
                                        let value = rt.x_current;

                                        if let Some(side) = SwipeSide::from_offset(value) {
                                            let actions = match side {
                                                SwipeSide::Leading => up_leading.as_slice(),
                                                SwipeSide::Trailing => up_trailing.as_slice(),
                                            };
                                            let count = actions.len();
                                            if count == 0 {
                                                rt.settle_to(0.0, velocity, red);
                                                if next_open_id.as_ref() == Some(&up_row_id) {
                                                    next_open_id = None;
                                                }
                                            } else {
                                                let direction = side.direction();
                                                let distance = value.abs();
                                                let outward = velocity * direction;
                                                let open_w = count as f64 * SWIPE_ACTION_WIDTH_PX;
                                                let projected =
                                                    distance + outward * SWIPE_PROJECTION_SECS;
                                                let limit = swipe_full_threshold(open_w, row_w);
                                                let flung = distance > open_w
                                                    && outward > SWIPE_FLICK_VELOCITY
                                                    && projected > limit;
                                                let can_commit = full_swipe && count > 0;

                                                if can_commit
                                                    && ((rt.armed
                                                        && outward > -SWIPE_FLICK_VELOCITY)
                                                        || flung)
                                                {
                                                    let outermost = match side {
                                                        SwipeSide::Leading => 0,
                                                        SwipeSide::Trailing => count - 1,
                                                    };
                                                    rt.covering = Some((side, outermost));
                                                    committed_cb =
                                                        actions[outermost].on_select.clone();
                                                    rt.settle_to(0.0, velocity, red);
                                                    if next_open_id.as_ref() == Some(&up_row_id) {
                                                        next_open_id = None;
                                                    }
                                                } else if projected > open_w * 0.5 {
                                                    rt.settle_to(direction * open_w, velocity, red);
                                                    next_open_id = Some(up_row_id.clone());
                                                } else {
                                                    rt.settle_to(0.0, velocity, red);
                                                    if next_open_id.as_ref() == Some(&up_row_id) {
                                                        next_open_id = None;
                                                    }
                                                }
                                            }
                                        } else {
                                            rt.settle_to(0.0, velocity, red);
                                            if next_open_id.as_ref() == Some(&up_row_id) {
                                                next_open_id = None;
                                            }
                                        }
                                    } else if !drag.locked_y && rt.x_current.abs() > 0.5 {
                                        // A tap on an open row closes it
                                        rt.swallow_click = true;
                                        rt.settle_to(0.0, 0.0, red);
                                        if next_open_id.as_ref() == Some(&up_row_id) {
                                            next_open_id = None;
                                        }
                                    }
                                }
                            }
                            st.open_row_id = next_open_id;
                        }

                        if let Some(cb) = committed_cb {
                            cb(&(), window, cx);
                        }
                        window.refresh();
                    },
                );

            rendered_rows.push(row_el.into_any_element());
        }

        let border_color = colors.border;
        let surface_bg = colors.surface;
        let radius = Radii::PANEL;

        div()
            .id(self.id)
            .role(Role::List)
            .relative()
            .w_full()
            .rounded(radius)
            .bg(surface_bg)
            .border_1()
            .border_color(border_color)
            .overflow_hidden()
            .flex()
            .flex_col()
            .children(rendered_rows)
            .children(open_menu_portal)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swipe_rubber_band_and_constrain_resist_past_open_width() {
        // Without full_swipe, dragging past 2 * 76 = 152px applies rubber-band resistance
        let open_w = 2.0 * SWIPE_ACTION_WIDTH_PX;
        let at_limit = swipe_constrain_x(-open_w, 2, false, 400.0);
        assert!((at_limit - (-open_w)).abs() < 1e-6);

        let beyond = swipe_constrain_x(-(open_w + 100.0), 2, false, 400.0);
        assert!(beyond < -open_w);
        assert!(beyond > -(open_w + 55.0));

        // When a side has 0 actions, displacement is resisted immediately from 0
        let empty_side = swipe_constrain_x(80.0, 0, true, 400.0);
        assert!(empty_side > 0.0 && empty_side < 44.0);
    }

    #[test]
    fn swipe_action_layer_metrics_divide_evenly_and_stretch_when_armed() {
        // 2 actions revealed by 152px -> each gets 76px share
        let (inset0, w0, icon0, label0) = swipe_action_layer_metrics(152.0, 0, 2, None, 0.0);
        let (inset1, w1, icon1, label1) = swipe_action_layer_metrics(152.0, 1, 2, None, 0.0);
        assert!((inset0 - 152.0).abs() < 1e-6);
        assert!((w0 - 76.0).abs() < 1e-6);
        assert!((inset1 - 76.0).abs() < 1e-6);
        assert!((w1 - 76.0).abs() < 1e-6);
        assert!(icon0 > 0.99 && icon1 > 0.99);
        assert!(label0 > 0.99 && label1 > 0.99);

        // When outermost action (rank 1) covers the row (cover_progress = 1.0), rank 1 stretches to full 240px
        let (_, w0_covered, icon0_cov, _) = swipe_action_layer_metrics(240.0, 0, 2, Some(1), 1.0);
        let (inset1_cov, w1_covered, icon1_cov, label1_cov) =
            swipe_action_layer_metrics(240.0, 1, 2, Some(1), 1.0);
        assert!(w0_covered.abs() < 1e-6);
        assert!(icon0_cov.abs() < 1e-6);
        assert!((inset1_cov - 240.0).abs() < 1e-6);
        assert!((w1_covered - 240.0).abs() < 1e-6);
        assert!((icon1_cov - 1.0).abs() < 1e-6);
        assert!((label1_cov - 1.0).abs() < 1e-6);
    }
}
