//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/filter-toolbar/filter-toolbar.tsx` & `.module.css`
//!
//! P6 Component #7: `filter-toolbar`
//!
//! - Active filter chips strip with animated chip entrance, clear-all button, and an inline
//!   two-step `Add filter` menu (`Field -> Value`) that opens in a floating surface with roving
//!   keyboard selection, back navigation (`ArrowLeft` / `Escape`), and active-option checkmarks.
//! - Selecting a second value for an existing field replaces that field's chip in place.

use std::{cell::RefCell, rc::Rc};

use arc_motion::{ArcPresence, ArcPresenceConfig, CubicBezier, is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Spacing, Typography, oklab_mix};
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, PathBuilder, Pixels, RenderOnce, Role, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, canvas, deferred, div, point, prelude::*,
    px,
};
use std::time::Duration;

/// An applied filter chip shown in [`FilterToolbar`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilterChip {
    pub id: SharedString,
    pub label: SharedString,
    pub value: Option<SharedString>,
}

impl FilterChip {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }
}

/// One selectable value option under a [`FilterField`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilterOption {
    pub value: SharedString,
    pub label: Option<SharedString>,
    pub hint: Option<SharedString>,
}

impl FilterOption {
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            hint: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn display_label(&self) -> SharedString {
        self.label.clone().unwrap_or_else(|| self.value.clone())
    }
}

impl From<&str> for FilterOption {
    fn from(s: &str) -> Self {
        Self::new(s.to_string())
    }
}

/// Filterable field exposed by the two-step "Add filter" menu.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilterField {
    pub id: SharedString,
    pub label: SharedString,
    pub options: Vec<FilterOption>,
}

impl FilterField {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<FilterOption>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
        }
    }
}

/// Upserts a chip by `id`: replaces an existing chip's value in place, or appends a new chip.
pub fn upsert_filter_chip(filters: &[FilterChip], chip: FilterChip) -> Vec<FilterChip> {
    let mut next = filters.to_vec();
    if let Some(existing) = next.iter_mut().find(|c| c.id == chip.id) {
        *existing = chip;
    } else {
        next.push(chip);
    }
    next
}

fn paint_plus(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let r = 4.2;
    for (x1, y1, x2, y2) in [(cx - r, cy, cx + r, cy), (cx, cy - r, cx, cy + r)] {
        let mut pb = PathBuilder::stroke(px(1.6));
        pb.move_to(point(px(x1), px(y1)));
        pb.line_to(point(px(x2), px(y2)));
        if let Ok(p) = pb.build() {
            window.paint_path(p, color);
        }
    }
}

fn paint_close_x(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let r = 3.2;
    for (x1, y1, x2, y2) in [
        (cx - r, cy - r, cx + r, cy + r),
        (cx + r, cy - r, cx - r, cy + r),
    ] {
        let mut pb = PathBuilder::stroke(px(1.5));
        pb.move_to(point(px(x1), px(y1)));
        pb.line_to(point(px(x2), px(y2)));
        if let Ok(p) = pb.build() {
            window.paint_path(p, color);
        }
    }
}

fn paint_chevron_right(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let mut pb = PathBuilder::stroke(px(1.5));
    pb.move_to(point(px(cx - 2.0), px(cy - 3.5)));
    pb.line_to(point(px(cx + 2.0), px(cy)));
    pb.line_to(point(px(cx - 2.0), px(cy + 3.5)));
    if let Ok(p) = pb.build() {
        window.paint_path(p, color);
    }
}

fn paint_chevron_left(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let mut pb = PathBuilder::stroke(px(1.5));
    pb.move_to(point(px(cx + 2.0), px(cy - 3.5)));
    pb.line_to(point(px(cx - 2.0), px(cy)));
    pb.line_to(point(px(cx + 2.0), px(cy + 3.5)));
    if let Ok(p) = pb.build() {
        window.paint_path(p, color);
    }
}

fn paint_check(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let mut pb = PathBuilder::stroke(px(1.7));
    pb.move_to(point(px(cx - 4.0), px(cy + 0.4)));
    pb.line_to(point(px(cx - 1.2), px(cy + 3.2)));
    pb.line_to(point(px(cx + 4.4), px(cy - 3.0)));
    if let Ok(p) = pb.build() {
        window.paint_path(p, color);
    }
}

type RemoveCallback = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type ClearAllCallback = Rc<dyn Fn(&mut Window, &mut App)>;
type AddFilterCallback = Rc<dyn Fn(&FilterChip, &FilterField, &mut Window, &mut App)>;
type TrailingSlot = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
struct FilterToolbarInternal {
    menu_open: bool,
    active_field_id: Option<SharedString>,
    highlighted_idx: usize,
    step_changed_at: f64,
    focus_handle: FocusHandle,
    trigger_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

#[cfg(test)]
type FilterToolbarProbe = Rc<RefCell<Option<Rc<RefCell<FilterToolbarInternal>>>>>;

/// Active filter chips strip with two-step Field -> Value `Add filter` menu (`filter-toolbar`).
#[derive(IntoElement)]
pub struct FilterToolbar {
    id: ElementId,
    label: SharedString,
    filters: Vec<FilterChip>,
    fields: Vec<FilterField>,
    add_label: SharedString,
    clear_label: SharedString,
    trailing: Option<TrailingSlot>,
    on_remove: Option<RemoveCallback>,
    on_clear_all: Option<ClearAllCallback>,
    on_add: Option<AddFilterCallback>,
    #[cfg(test)]
    probe: Option<FilterToolbarProbe>,
}

impl FilterToolbar {
    pub fn new(id: impl Into<ElementId>, filters: impl IntoIterator<Item = FilterChip>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::from("Active filters"),
            filters: filters.into_iter().collect(),
            fields: Vec::new(),
            add_label: SharedString::from("Add filter"),
            clear_label: SharedString::from("Clear all"),
            trailing: None,
            on_remove: None,
            on_clear_all: None,
            on_add: None,
            #[cfg(test)]
            probe: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn fields(mut self, fields: impl IntoIterator<Item = FilterField>) -> Self {
        self.fields = fields.into_iter().collect();
        self
    }

    pub fn add_label(mut self, label: impl Into<SharedString>) -> Self {
        self.add_label = label.into();
        self
    }

    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_label = label.into();
        self
    }

    pub fn trailing(
        mut self,
        builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.trailing = Some(Rc::new(builder));
        self
    }

    pub fn on_remove(
        mut self,
        cb: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_remove = Some(Rc::new(cb));
        self
    }

    pub fn on_clear_all(mut self, cb: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear_all = Some(Rc::new(cb));
        self
    }

    pub fn on_add(
        mut self,
        cb: impl Fn(&FilterChip, &FilterField, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_add = Some(Rc::new(cb));
        self
    }
}

impl RenderOnce for FilterToolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let state_cell = window
            .use_keyed_state(
                ElementId::NamedChild(self.id.clone().into(), SharedString::from("ft-state")),
                cx,
                |_, cx| {
                    Rc::new(RefCell::new(FilterToolbarInternal {
                        menu_open: false,
                        active_field_id: None,
                        highlighted_idx: 0,
                        step_changed_at: now - 1.0,
                        focus_handle: cx.focus_handle(),
                        trigger_bounds: Rc::new(RefCell::new(None)),
                    }))
                },
            )
            .read(cx)
            .clone();

        #[cfg(test)]
        if let Some(probe) = self.probe.as_ref() {
            *probe.borrow_mut() = Some(state_cell.clone());
        }

        let (menu_open, active_field_id, highlighted_idx, step_elapsed, focus_handle) = {
            let st = state_cell.borrow();
            let dt = (now - st.step_changed_at).max(0.0);
            if !reduced && st.menu_open && dt < 0.24 {
                window.request_animation_frame();
            }
            (
                st.menu_open,
                st.active_field_id.clone(),
                st.highlighted_idx,
                dt,
                st.focus_handle.clone(),
            )
        };

        let presence = ArcPresence::new((self.id.clone(), "ft-menu-presence"), menu_open)
            .config(ArcPresenceConfig {
                enter_duration: Duration::from_millis(180),
                exit_duration: Duration::from_millis(140),
                ..ArcPresenceConfig::default()
            })
            .animate_initial(false)
            .sample(window, cx);

        let chip_bg = colors.surface_muted;
        let chip_hover_bg = oklab_mix(colors.foreground, colors.surface_muted, 0.06);
        let row_hi_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.06);

        let mut chips_row = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2);

        for chip in &self.filters {
            let chip_id = chip.id.clone();
            let cb_rm = self.on_remove.clone();
            let close_col = colors.text_muted;
            chips_row = chips_row.child(
                div()
                    .h(px(30.0))
                    .pl(Spacing::S3)
                    .pr(Spacing::S2)
                    .rounded(Radii::PILL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(chip_bg)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .text_size(Typography::TEXT_XS)
                    .child(
                        div()
                            .text_color(colors.text_muted)
                            .child(chip.label.clone()),
                    )
                    .when_some(chip.value.clone(), |el, val| {
                        el.child(div().font_medium().text_color(colors.foreground).child(val))
                    })
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from(format!("ft-rm-{chip_id}")),
                            ))
                            .w(px(18.0))
                            .h(px(18.0))
                            .rounded(Radii::PILL)
                            .hover(move |s| s.bg(chip_hover_bg))
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                if let Some(ref cb) = cb_rm {
                                    cb(&chip_id, window, cx);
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
                                        paint_close_x(cx_p, cy_p, close_col, window);
                                    },
                                )
                                .size_full(),
                            ),
                    ),
            );
        }

        // Add filter trigger & two-step floating menu
        if !self.fields.is_empty() {
            let st_trig = state_cell.clone();
            let fh_trig = focus_handle.clone();
            let plus_col = colors.text_secondary;
            let trig_hover_bg = oklab_mix(colors.foreground, colors.surface, 0.05);

            let active_field = active_field_id
                .as_ref()
                .and_then(|fid| self.fields.iter().find(|f| &f.id == fid));

            let step_t = if reduced {
                1.0
            } else {
                CubicBezier::new(0.16, 1.0, 0.3, 1.0)
                    .sample((step_elapsed / 0.20).clamp(0.0, 1.0) as f32)
            };

            let menu_panel: Option<AnyElement> = if presence.should_render() {
                let p = presence.progress.clamp(0.0, 1.0);
                let panel_y = if reduced { 0.0 } else { (1.0 - p) * -6.0 };

                let outside_state = state_cell.clone();
                let mut panel = div()
                    .id(ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from("ft-menu-panel"),
                    ))
                    .test_support()
                    .role(Role::Menu)
                    .on_mouse_down_out(move |event, window, _| {
                        let mut st = outside_state.borrow_mut();
                        // 触发按钮自己负责切换；避免捕获阶段关闭后又被按钮重新打开。
                        if st
                            .trigger_bounds
                            .borrow()
                            .is_some_and(|b| b.contains(&event.position))
                        {
                            return;
                        }
                        if st.menu_open {
                            st.menu_open = false;
                            st.active_field_id = None;
                            st.highlighted_idx = 0;
                            window.refresh();
                        }
                    })
                    .track_focus(&focus_handle)
                    .absolute()
                    .left_0()
                    .top(px(36.0 + panel_y))
                    .w(px(236.0))
                    .p(Spacing::S1)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .shadow(Shadows::floating(theme.mode))
                    .opacity(p)
                    .flex()
                    .flex_col()
                    .gap(px(2.0));

                if let Some(field) = active_field {
                    // Step 2: back header + value options
                    let st_back = state_cell.clone();
                    let back_col = colors.text_muted;
                    panel = panel.child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from("ft-back"),
                            ))
                            .h(px(30.0))
                            .px(Spacing::S2)
                            .rounded(Radii::CONTROL)
                            .border_b_1()
                            .border_color(colors.border_subtle)
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.text_secondary)
                            .cursor_pointer()
                            .hover(move |s| s.bg(row_hi_bg))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                let mut st = st_back.borrow_mut();
                                st.active_field_id = None;
                                st.highlighted_idx = 0;
                                st.step_changed_at = motion_now(cx);
                                window.refresh();
                            })
                            .child(
                                div().w(px(14.0)).h(px(14.0)).child(
                                    canvas(
                                        |_, _, _| {},
                                        move |bounds, _, window, _| {
                                            let cx_p = f32::from(bounds.origin.x)
                                                + f32::from(bounds.size.width) * 0.5;
                                            let cy_p = f32::from(bounds.origin.y)
                                                + f32::from(bounds.size.height) * 0.5;
                                            paint_chevron_left(cx_p, cy_p, back_col, window);
                                        },
                                    )
                                    .size_full(),
                                ),
                            )
                            .child(field.label.clone()),
                    );

                    let current_val = self
                        .filters
                        .iter()
                        .find(|c| c.id == field.id)
                        .and_then(|c| c.value.clone());

                    let mut list_box = div().opacity(step_t).flex().flex_col().gap(px(2.0));

                    for (idx, opt) in field.options.iter().enumerate() {
                        let is_checked = current_val.as_ref() == Some(&opt.value);
                        let is_hi = idx == highlighted_idx;
                        let st_pick = state_cell.clone();
                        let cb_add = self.on_add.clone();
                        let field_cloned = field.clone();
                        let opt_cloned = opt.clone();
                        let chk_col = colors.accent;
                        list_box = list_box.child(
                            div()
                                .id(ElementId::NamedChild(
                                    self.id.clone().into(),
                                    SharedString::from(format!("ft-opt-{}-{idx}", field.id)),
                                ))
                                .test_support()
                                .h(px(32.0))
                                .px(Spacing::S2)
                                .rounded(Radii::CONTROL)
                                .when(is_hi, |el| el.bg(row_hi_bg))
                                .hover(move |s| s.bg(row_hi_bg))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(Spacing::S2)
                                .text_size(Typography::TEXT_SM)
                                .text_color(colors.foreground)
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    let chip = FilterChip::new(
                                        field_cloned.id.clone(),
                                        field_cloned.label.clone(),
                                    )
                                    .value(opt_cloned.display_label());
                                    {
                                        let mut st = st_pick.borrow_mut();
                                        st.menu_open = false;
                                        st.active_field_id = None;
                                    }
                                    if let Some(ref cb) = cb_add {
                                        cb(&chip, &field_cloned, window, cx);
                                    }
                                    window.refresh();
                                })
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(Spacing::S2)
                                        .child(opt.display_label()),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(Spacing::S2)
                                        .when_some(opt.hint.clone(), |el, hint| {
                                            el.child(
                                                div()
                                                    .text_size(Typography::TEXT_XS)
                                                    .text_color(colors.text_muted)
                                                    .child(hint),
                                            )
                                        })
                                        .when(is_checked, |el| {
                                            el.child(
                                                div().w(px(14.0)).h(px(14.0)).child(
                                                    canvas(
                                                        |_, _, _| {},
                                                        move |bounds, _, window, _| {
                                                            let cx_p = f32::from(bounds.origin.x)
                                                                + f32::from(bounds.size.width)
                                                                    * 0.5;
                                                            let cy_p = f32::from(bounds.origin.y)
                                                                + f32::from(bounds.size.height)
                                                                    * 0.5;
                                                            paint_check(
                                                                cx_p, cy_p, chk_col, window,
                                                            );
                                                        },
                                                    )
                                                    .size_full(),
                                                ),
                                            )
                                        }),
                                ),
                        );
                    }
                    panel = panel.child(list_box);
                } else {
                    // Step 1: choose field
                    let mut list_box = div().opacity(step_t).flex().flex_col().gap(px(2.0));
                    for (idx, field) in self.fields.iter().enumerate() {
                        let is_hi = idx == highlighted_idx;
                        let active_val = self
                            .filters
                            .iter()
                            .find(|c| c.id == field.id)
                            .and_then(|c| c.value.clone());
                        let st_field = state_cell.clone();
                        let fid = field.id.clone();
                        let chev_col = colors.text_muted;
                        list_box = list_box.child(
                            div()
                                .id(ElementId::NamedChild(
                                    self.id.clone().into(),
                                    SharedString::from(format!("ft-field-{fid}")),
                                ))
                                .test_support()
                                .h(px(32.0))
                                .px(Spacing::S2)
                                .rounded(Radii::CONTROL)
                                .when(is_hi, |el| el.bg(row_hi_bg))
                                .hover(move |s| s.bg(row_hi_bg))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(Spacing::S2)
                                .text_size(Typography::TEXT_SM)
                                .text_color(colors.foreground)
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    let mut st = st_field.borrow_mut();
                                    st.active_field_id = Some(fid.clone());
                                    st.highlighted_idx = 0;
                                    st.step_changed_at = motion_now(cx);
                                    window.refresh();
                                })
                                .child(field.label.clone())
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(Spacing::S1)
                                        .when_some(active_val, |el, val| {
                                            el.child(
                                                div()
                                                    .text_size(Typography::TEXT_XS)
                                                    .text_color(colors.text_muted)
                                                    .child(val),
                                            )
                                        })
                                        .child(
                                            div().w(px(14.0)).h(px(14.0)).child(
                                                canvas(
                                                    |_, _, _| {},
                                                    move |bounds, _, window, _| {
                                                        let cx_p = f32::from(bounds.origin.x)
                                                            + f32::from(bounds.size.width) * 0.5;
                                                        let cy_p = f32::from(bounds.origin.y)
                                                            + f32::from(bounds.size.height) * 0.5;
                                                        paint_chevron_right(
                                                            cx_p, cy_p, chev_col, window,
                                                        );
                                                    },
                                                )
                                                .size_full(),
                                            ),
                                        ),
                                ),
                        );
                    }
                    panel = panel.child(list_box);
                }

                // Menu keyboard navigation
                let st_k = state_cell.clone();
                let fields_k = self.fields.clone();
                let cb_add_k = self.on_add.clone();
                panel = panel.on_key_down(move |ev: &KeyDownEvent, window, cx| {
                    let key = ev.keystroke.key.as_str();
                    let cur_fid = st_k.borrow().active_field_id.clone();
                    let cur_field = cur_fid
                        .as_ref()
                        .and_then(|id| fields_k.iter().find(|f| &f.id == id));
                    let len = cur_field.map(|f| f.options.len()).unwrap_or(fields_k.len());
                    if len == 0 {
                        return;
                    }
                    match key {
                        "escape" => {
                            let mut st = st_k.borrow_mut();
                            st.menu_open = false;
                            st.active_field_id = None;
                            window.refresh();
                        }
                        "down" => {
                            let mut st = st_k.borrow_mut();
                            st.highlighted_idx = (st.highlighted_idx + 1) % len;
                            window.refresh();
                        }
                        "up" => {
                            let mut st = st_k.borrow_mut();
                            st.highlighted_idx = (st.highlighted_idx + len - 1) % len;
                            window.refresh();
                        }
                        "left" if cur_field.is_some() => {
                            let mut st = st_k.borrow_mut();
                            st.active_field_id = None;
                            st.highlighted_idx = 0;
                            st.step_changed_at = motion_now(cx);
                            window.refresh();
                        }
                        "right" | "enter" => {
                            let idx = st_k.borrow().highlighted_idx.min(len - 1);
                            if let Some(field) = cur_field {
                                if key == "enter" {
                                    let opt = &field.options[idx];
                                    let chip =
                                        FilterChip::new(field.id.clone(), field.label.clone())
                                            .value(opt.display_label());
                                    {
                                        let mut st = st_k.borrow_mut();
                                        st.menu_open = false;
                                        st.active_field_id = None;
                                    }
                                    if let Some(ref cb) = cb_add_k {
                                        cb(&chip, field, window, cx);
                                    }
                                    window.refresh();
                                }
                            } else {
                                let mut st = st_k.borrow_mut();
                                st.active_field_id = Some(fields_k[idx].id.clone());
                                st.highlighted_idx = 0;
                                st.step_changed_at = motion_now(cx);
                                window.refresh();
                            }
                        }
                        _ => {}
                    }
                });

                Some(deferred(panel).with_priority(20).into_any_element())
            } else {
                None
            };

            let trigger_bounds = state_cell.borrow().trigger_bounds.clone();
            chips_row = chips_row.child(
                div()
                    .relative()
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from("ft-add-btn"),
                            ))
                            .test_support()
                            .h(px(30.0))
                            .px(Spacing::S3)
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(if menu_open {
                                colors.border_strong
                            } else {
                                colors.border
                            })
                            .bg(colors.surface)
                            .hover(move |s| s.bg(trig_hover_bg))
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.foreground)
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                let mut st = st_trig.borrow_mut();
                                st.menu_open = !st.menu_open;
                                st.active_field_id = None;
                                st.highlighted_idx = 0;
                                st.step_changed_at = motion_now(cx);
                                if st.menu_open {
                                    fh_trig.focus(window, cx);
                                }
                                window.refresh();
                            })
                            .child(
                                div().w(px(12.0)).h(px(12.0)).child(
                                    canvas(
                                        |_, _, _| {},
                                        move |bounds, _, window, _| {
                                            let cx_p = f32::from(bounds.origin.x)
                                                + f32::from(bounds.size.width) * 0.5;
                                            let cy_p = f32::from(bounds.origin.y)
                                                + f32::from(bounds.size.height) * 0.5;
                                            paint_plus(cx_p, cy_p, plus_col, window);
                                        },
                                    )
                                    .size_full(),
                                ),
                            )
                            .child(self.add_label.clone())
                            .child(
                                canvas(
                                    move |bounds, _, _| *trigger_bounds.borrow_mut() = Some(bounds),
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            ),
                    )
                    .when_some(menu_panel, |el, m| el.child(m)),
            );
        }

        if self.filters.len() >= 2
            && let Some(cb_clear) = self.on_clear_all
        {
            let clear_hover = oklab_mix(colors.foreground, colors.surface, 0.05);
            chips_row = chips_row.child(
                div()
                    .id(ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from("ft-clear-all"),
                    ))
                    .h(px(30.0))
                    .px(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .hover(move |s| s.bg(clear_hover))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cb_clear(window, cx);
                        window.refresh();
                    })
                    .child(self.clear_label),
            );
        }

        let trailing_el = self.trailing.as_ref().map(|t| t(window, cx));

        div()
            .id(self.id)
            .role(Role::Toolbar)
            .aria_label(self.label)
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(Spacing::S3)
            .child(chips_row)
            .when_some(trailing_el, |el, t| el.child(t))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MenuHost {
        probe: Rc<RefCell<Option<Rc<RefCell<FilterToolbarInternal>>>>>,
    }

    impl gpui_kit::Render for MenuHost {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            let mut toolbar = FilterToolbar::new("ft-test", []).fields([FilterField::new(
                "status",
                "Status",
                ["Active", "Paused"],
            )]);
            toolbar.probe = Some(self.probe.clone());
            div().size(px(600.0)).p(px(20.0)).child(toolbar)
        }
    }

    fn menu_id(name: &str) -> ElementId {
        ElementId::NamedChild(ElementId::from("ft-test").into(), name.to_string().into())
    }

    #[gpui_kit::test]
    fn filter_toolbar_outside_click_trigger_and_two_step_selection(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        use gpui_kit::test::{TestEventExt as _, TestWindowExt as _};
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::install_arc_theme(
                arc_tokens::ThemeMode::Light,
                arc_tokens::Accent::Neutral,
                cx,
            );
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let probe = Rc::new(RefCell::new(None));
        let (_, cx) = cx.add_window_view(|_, _| MenuHost {
            probe: probe.clone(),
        });
        cx.update(|w, cx| {
            w.render_frame(cx);
            w.click(menu_id("ft-add-btn"), cx);
            w.render_frame(cx);
            assert!(w.try_find(menu_id("ft-menu-panel")).is_some());
            w.click(menu_id("ft-field-status"), cx);
            w.render_frame(cx);
            assert!(
                w.try_find(menu_id("ft-opt-status-0")).is_some(),
                "内部点击不得被外部关闭误伤"
            );
            w.pointer_down(point(px(580.0), px(580.0)), MouseButton::Left, cx);
            w.pointer_up(point(px(580.0), px(580.0)), MouseButton::Left, cx);
            w.render_frame(cx);
            let state = probe.borrow().as_ref().unwrap().clone();
            assert!(!state.borrow().menu_open);
            w.click(menu_id("ft-add-btn"), cx);
            w.render_frame(cx);
            assert!(
                w.try_find(menu_id("ft-field-status")).is_some(),
                "重开从字段步骤开始"
            );
            w.click(menu_id("ft-add-btn"), cx);
            w.render_frame(cx);
            assert!(!state.borrow().menu_open, "触发按钮不得关闭后再次打开");
            w.click(menu_id("ft-add-btn"), cx);
            w.render_frame(cx);
            w.click(menu_id("ft-field-status"), cx);
            w.render_frame(cx);
            w.click(menu_id("ft-opt-status-0"), cx);
            w.render_frame(cx);
            let state = probe.borrow().as_ref().unwrap().clone();
            assert!(!state.borrow().menu_open);
        });
    }

    #[test]
    fn upsert_filter_chip_replaces_existing_field_in_place() {
        let initial = vec![
            FilterChip::new("status", "Status").value("Active"),
            FilterChip::new("owner", "Owner").value("Elia"),
        ];
        let updated = upsert_filter_chip(
            &initial,
            FilterChip::new("status", "Status").value("Paused"),
        );
        assert_eq!(updated.len(), 2);
        assert_eq!(updated[0].value.as_deref(), Some("Paused"));
        assert_eq!(updated[1].id.as_ref(), "owner");

        let appended = upsert_filter_chip(
            &updated,
            FilterChip::new("tier", "Tier").value("Enterprise"),
        );
        assert_eq!(appended.len(), 3);
        assert_eq!(appended[2].id.as_ref(), "tier");
    }
}
