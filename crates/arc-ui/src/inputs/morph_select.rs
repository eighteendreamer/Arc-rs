//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/morph-select/morph-select.tsx` & `.module.css`
//!
//! P4 Component #4: `morph-select`
//!
//! - A select whose trigger IS the list surface:
//!   - Closed: `.shape` rests at `(trigger_w, 44px, radius = 22px)` with `surface` fill and
//!     `resting` shadow, anchored inside an in-flow `.anchor` of width `anchor_w` (`physical(0.42, 0)`).
//!   - Open: the same `.shape` surface morphs its width and height to
//!     `(max(trigger_w, panel_width), 44px + list_h, radius = 22px)` on critically damped physical
//!     springs (`GROW = physical(0.40, 0)` when area grows, `SHRINK = physical(0.34, 0)` when area
//!     shrinks) while elevating to `surface_raised` and `floating` shadow.
//!   - Lid (`44px` top row): holds the trigger button in normal mode, or crossfades into an inline
//!     search field (`searchable = Auto` activates above `8` options) with a `24×24px` clear pill
//!     and a `36×36px` chevron close hit target.
//!   - Travelling highlight pill (`16px` radius, `6.5% foreground` tint): jumps on first appearance
//!     and glides across options and group headers on `GLIDE = physical(0.28, 0)`.
//!   - Lifted label flight (`FLY = physical(0.30, 0)`): picking an option from the open list lifts
//!     its label from the clicked row's vertical offset `(fly_x, fly_y)` into the lid faster than
//!     the outer surface folds (`0.30s` vs `0.34s`), so the closing edge never clips it.

use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

use arc_motion::{
    BlurFallback, CubicBezier, arc_spring, arc_spring_with_options, arc_transition,
    is_reduced_motion, motion_now, spring::SpringOptions,
};
use arc_tokens::{
    ActiveArcTheme as _, ControlHeights, Radii, Shadows, Spacing, SpringSpec, Typography, oklab_mix,
};
use gpui_kit::{
    App, Bounds, ElementId, Entity, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseDownEvent,
    ParentElement, PathBuilder, Pixels, RenderOnce, Role, SharedString, Styled,
    TestSupportExt as _, Window,
    assets::IconName,
    base::StyledExt as _,
    canvas,
    component::{
        Icon,
        input::{Input as KitInput, InputState},
    },
    deferred, div, point,
    prelude::*,
    px,
};

type MorphSelectChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Default open panel width (`248px`).
pub const MORPH_SELECT_DEFAULT_PANEL_W: f32 = 248.0;
/// Default maximum scrollable list height (`260px`).
pub const MORPH_SELECT_DEFAULT_MAX_LIST_H: f32 = 260.0;
/// Lid height (`36px`, `ControlHeights::MD`).
pub const MORPH_SELECT_LID_H: f32 = 36.0;
/// Option row height (`32px`).
pub const MORPH_SELECT_OPTION_H: f32 = 32.0;
/// Group header height (`24px`).
pub const MORPH_SELECT_GROUP_HEADER_H: f32 = 24.0;

/// Spring preset matching upstream `GROW = physical(0.40, 0)`.
pub const fn morph_select_grow_spring() -> SpringSpec {
    SpringSpec::visual(0.40, 0.0)
}

/// Spring preset matching upstream `SHRINK = physical(0.34, 0)`.
pub const fn morph_select_shrink_spring() -> SpringSpec {
    SpringSpec::visual(0.34, 0.0)
}

/// Spring preset matching upstream `GLIDE = physical(0.28, 0)`.
pub const fn morph_select_glide_spring() -> SpringSpec {
    SpringSpec::visual(0.28, 0.0)
}

/// Spring preset matching upstream `WIDTH / NARROW = physical(0.42, 0)`.
pub const fn morph_select_width_spring() -> SpringSpec {
    SpringSpec::visual(0.42, 0.0)
}

/// Spring preset matching upstream `FLY = physical(0.30, 0)`.
pub const fn morph_select_fly_spring() -> SpringSpec {
    SpringSpec::visual(0.30, 0.0)
}

/// Estimates the closed trigger width for `label` (plus optional `20px` icon + `8px` gap) with
/// `14px` leading and `36px` trailing padding, clamped to `[88px, 320px]`.
pub fn estimate_morph_trigger_width(label: &str, has_icon: bool) -> f32 {
    let text_w: f32 = label
        .chars()
        .map(|ch| if ch.is_ascii() { 7.6 } else { 14.0 })
        .sum();
    let icon_w = if has_icon { 28.0 } else { 0.0 };
    (14.0 + icon_w + text_w + 38.0).ceil().clamp(88.0, 320.0)
}

/// Sampled `(opacity, y_offset_px)` for `.listFace` entrance (`200ms` with `40ms` delay,
/// `ease.enter`, `blur.subtle 2px -> 0`) or exit (`100ms` `ease.standard`).
pub fn morph_select_list_face_sample(elapsed: f64, opening: bool, reduced: bool) -> (f32, f32) {
    if reduced {
        return (if opening { 1.0 } else { 0.0 }, 0.0);
    }
    if opening {
        if elapsed <= 0.04 {
            return (0.0, -6.0);
        }
        let t = ((elapsed - 0.04) / 0.20).clamp(0.0, 1.0) as f32;
        let e = CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t);
        let blur = BlurFallback::evaluate(px(2.0 * (1.0 - e)), false);
        let op = (e * blur.opacity_multiplier).clamp(0.0, 1.0);
        let y = -6.0 * (1.0 - e);
        (op, y)
    } else {
        let t = (elapsed / 0.10).clamp(0.0, 1.0) as f32;
        let e = CubicBezier::new(0.22, 1.0, 0.36, 1.0).sample(t);
        let blur = BlurFallback::evaluate(px(2.0 * e), false);
        let op = ((1.0 - e) * blur.opacity_multiplier).clamp(0.0, 1.0);
        let y = -6.0 * e;
        (op, y)
    }
}

/// Alignment edge that stays fixed while [`MorphSelect`] expands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MorphSelectAlign {
    #[default]
    Start,
    End,
}

/// Search field activation mode in [`MorphSelect`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MorphSearchable {
    /// Automatically enables search when the total option count exceeds `8`.
    #[default]
    Auto,
    Enabled,
    Disabled,
}

/// One selectable option in [`MorphSelect`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MorphSelectOption {
    pub value: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub meta: Option<SharedString>,
    pub keywords: Option<SharedString>,
    pub disabled: bool,
}

impl MorphSelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            meta: None,
            keywords: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn keywords(mut self, keywords: impl Into<SharedString>) -> Self {
        self.keywords = Some(keywords.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn matches_query(&self, needle_lower: &str) -> bool {
        if needle_lower.is_empty() {
            return true;
        }
        if self.label.to_lowercase().contains(needle_lower) {
            return true;
        }
        if self
            .meta
            .as_ref()
            .is_some_and(|m| m.to_lowercase().contains(needle_lower))
        {
            return true;
        }
        self.keywords
            .as_ref()
            .is_some_and(|k| k.to_lowercase().contains(needle_lower))
    }
}

/// A labelled group of options inside [`MorphSelect`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MorphSelectGroup {
    pub label: SharedString,
    pub options: Vec<MorphSelectOption>,
}

impl MorphSelectGroup {
    pub fn new(
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = MorphSelectOption>,
    ) -> Self {
        Self {
            label: label.into(),
            options: options.into_iter().collect(),
        }
    }
}

/// Item accepted by [`MorphSelect`] — either a loose option or a labelled group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MorphSelectItem {
    Option(MorphSelectOption),
    Group(MorphSelectGroup),
}

impl From<MorphSelectOption> for MorphSelectItem {
    fn from(opt: MorphSelectOption) -> Self {
        Self::Option(opt)
    }
}

impl From<MorphSelectGroup> for MorphSelectItem {
    fn from(group: MorphSelectGroup) -> Self {
        Self::Group(group)
    }
}

/// Normalized section produced from a mix of loose options and groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MorphSelectSection {
    pub key: SharedString,
    pub label: Option<SharedString>,
    pub options: Vec<MorphSelectOption>,
}

/// Gathers loose options between groups into unlabelled sections, preserving input order.
pub fn normalize_morph_select_items(items: &[MorphSelectItem]) -> Vec<MorphSelectSection> {
    let mut out: Vec<MorphSelectSection> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        match item {
            MorphSelectItem::Group(g) => {
                out.push(MorphSelectSection {
                    key: SharedString::from(format!("group-{idx}")),
                    label: Some(g.label.clone()),
                    options: g.options.clone(),
                });
            }
            MorphSelectItem::Option(opt) => {
                if let Some(last) = out.last_mut()
                    && last.label.is_none()
                {
                    last.options.push(opt.clone());
                } else {
                    out.push(MorphSelectSection {
                        key: SharedString::from(format!("loose-{idx}")),
                        label: None,
                        options: vec![opt.clone()],
                    });
                }
            }
        }
    }
    out
}

#[derive(Clone)]
struct MorphSelectInternal {
    open: bool,
    toggled_at_secs: f64,
    uncontrolled_value: Option<SharedString>,
    active_value: Option<SharedString>,
    highlight_seeded: bool,
    last_selected: Option<SharedString>,
    fly_epoch: u64,
    fly_from_y: f32,
    fly_from_x: f32,
    fly_started_at_secs: f64,
    fly_used_lift: bool,
    fly_dir: i8,
    previous_label: Option<SharedString>,
    measured_trigger_w: Rc<RefCell<f32>>,
    option_y_offsets: Rc<RefCell<HashMap<SharedString, (f32, f32)>>>,
    shape_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    last_query: SharedString,
    query_input: Entity<InputState>,
    trigger_hovered: bool,
    focus_handle: FocusHandle,
}

impl MorphSelectInternal {
    fn new(
        default_value: Option<SharedString>,
        now: f64,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let query_input = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        Self {
            open: false,
            toggled_at_secs: now - 10.0,
            uncontrolled_value: default_value.clone(),
            active_value: default_value.clone(),
            highlight_seeded: false,
            last_selected: default_value,
            fly_epoch: 0,
            fly_from_y: 0.0,
            fly_from_x: 0.0,
            fly_started_at_secs: now - 10.0,
            fly_used_lift: false,
            fly_dir: 1,
            previous_label: None,
            measured_trigger_w: Rc::new(RefCell::new(0.0)),
            option_y_offsets: Rc::new(RefCell::new(HashMap::new())),
            shape_bounds: Rc::new(RefCell::new(None)),
            last_query: "".into(),
            query_input,
            trigger_hovered: false,
            focus_handle: cx.focus_handle(),
        }
    }
}

fn paint_rotated_chevron(cx: f32, cy: f32, angle_deg: f32, color: Hsla, window: &mut Window) {
    let rad = angle_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let pts = [(-4.0_f32, -2.0_f32), (0.0, 2.0), (4.0, -2.0)];
    let mut builder = PathBuilder::stroke(px(1.75));
    for (i, (lx, ly)) in pts.iter().enumerate() {
        let rx = cx + lx * cos_a - ly * sin_a;
        let ry = cy + lx * sin_a + ly * cos_a;
        let p = point(px(rx), px(ry));
        if i == 0 {
            builder.move_to(p);
        } else {
            builder.line_to(p);
        }
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_scaled_check(
    cx: f32,
    cy: f32,
    scale: f32,
    opacity: f32,
    color: Hsla,
    window: &mut Window,
) {
    if opacity <= 0.01 {
        return;
    }
    let pts = [(-4.5_f32, 0.2_f32), (-1.4, 3.3), (4.8, -3.2)];
    let mut builder = PathBuilder::stroke(px(1.75));
    for (i, (lx, ly)) in pts.iter().enumerate() {
        let p = point(px(cx + lx * scale), px(cy + ly * scale));
        if i == 0 {
            builder.move_to(p);
        } else {
            builder.line_to(p);
        }
    }
    let c = Hsla {
        a: color.a * opacity.clamp(0.0, 1.0),
        ..color
    };
    if let Ok(path) = builder.build() {
        window.paint_path(path, c);
    }
}

/// Arc `MorphSelect` — a select whose trigger grows into the options surface, with a gliding
/// highlight pill, optional inline search lid, and a lifted label that flies from the chosen row
/// into the trigger.
#[derive(IntoElement)]
pub struct MorphSelect {
    id: ElementId,
    label: SharedString,
    hide_label: bool,
    items: Vec<MorphSelectItem>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    placeholder: SharedString,
    searchable: MorphSearchable,
    search_placeholder: Option<SharedString>,
    panel_width: f32,
    max_list_height: f32,
    align: MorphSelectAlign,
    disabled: bool,
    on_value_change: Option<MorphSelectChangeHandler>,
}

impl MorphSelect {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            hide_label: false,
            items: Vec::new(),
            value: None,
            default_value: None,
            placeholder: "Select".into(),
            searchable: MorphSearchable::Auto,
            search_placeholder: None,
            panel_width: MORPH_SELECT_DEFAULT_PANEL_W,
            max_list_height: MORPH_SELECT_DEFAULT_MAX_LIST_H,
            align: MorphSelectAlign::Start,
            disabled: false,
            on_value_change: None,
        }
    }

    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    pub fn option(mut self, option: MorphSelectOption) -> Self {
        self.items.push(MorphSelectItem::Option(option));
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = MorphSelectOption>) -> Self {
        self.items
            .extend(options.into_iter().map(MorphSelectItem::Option));
        self
    }

    pub fn group(mut self, group: MorphSelectGroup) -> Self {
        self.items.push(MorphSelectItem::Group(group));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<MorphSelectItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn searchable(mut self, searchable: MorphSearchable) -> Self {
        self.searchable = searchable;
        self
    }

    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = Some(placeholder.into());
        self
    }

    pub fn panel_width(mut self, width: f32) -> Self {
        self.panel_width = width.max(140.0);
        self
    }

    pub fn max_list_height(mut self, height: f32) -> Self {
        self.max_list_height = height.max(120.0);
        self
    }

    pub fn align(mut self, align: MorphSelectAlign) -> Self {
        self.align = align;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MorphSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let sections = normalize_morph_select_items(&self.items);
        let all_options: Vec<MorphSelectOption> = sections
            .iter()
            .flat_map(|sec| sec.options.iter().cloned())
            .collect();
        let can_search = match self.searchable {
            MorphSearchable::Auto => all_options.len() > 8,
            MorphSearchable::Enabled => true,
            MorphSearchable::Disabled => false,
        };

        let initial_val = self.value.clone().or_else(|| self.default_value.clone());
        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-morph-select-state".into());
        let internal = window.use_keyed_state(state_id, cx, |window, cx| {
            MorphSelectInternal::new(initial_val.clone(), now, window, cx)
        });

        let selected_val: Option<SharedString> = self
            .value
            .clone()
            .or_else(|| internal.read(cx).uncontrolled_value.clone())
            .filter(|v| !v.is_empty());
        let selected_index = selected_val
            .as_ref()
            .and_then(|v| all_options.iter().position(|opt| &opt.value == v));
        let selected_option = selected_index.and_then(|idx| all_options.get(idx)).cloned();

        // Sync search placeholder to `search_placeholder ?? selectedOption?.label ?? "Search"`.
        let effective_search_ph = self
            .search_placeholder
            .clone()
            .or_else(|| selected_option.as_ref().map(|opt| opt.label.clone()))
            .unwrap_or_else(|| "Search".into());
        {
            let q_in = internal.read(cx).query_input.clone();
            q_in.update(cx, |s, cx| {
                s.set_placeholder(effective_search_ph.clone(), window, cx);
            });
        }

        // Detect external selection change (when not triggered by an in-list click flight).
        {
            let prev_sel = internal.read(cx).last_selected.clone();
            if prev_sel != selected_val {
                let prev_idx = prev_sel
                    .as_ref()
                    .and_then(|v| all_options.iter().position(|opt| &opt.value == v));
                let dir = match (selected_index, prev_idx) {
                    (Some(to), Some(from)) if to < from => -1,
                    _ => 1,
                };
                let prev_lbl = prev_idx
                    .and_then(|i| all_options.get(i))
                    .map(|opt| opt.label.clone());
                internal.update(cx, |s, _| {
                    s.last_selected = selected_val.clone();
                    s.previous_label = prev_lbl;
                    s.fly_dir = dir;
                    s.fly_used_lift = false;
                    s.fly_from_x = 0.0;
                    s.fly_from_y = (dir as f32) * 7.0;
                    s.fly_epoch = s.fly_epoch.wrapping_add(1);
                    s.fly_started_at_secs = now;
                });
            }
        }

        // Reset active highlight when search query changes.
        {
            let q_in = internal.read(cx).query_input.clone();
            let q_val: SharedString = q_in.read(cx).value().clone();
            let last_q = internal.read(cx).last_query.clone();
            if q_val != last_q {
                internal.update(cx, |s, _| {
                    s.last_query = q_val;
                    s.active_value = None;
                });
            }
        }

        let snap = internal.read(cx).clone();
        let is_open = snap.open && !self.disabled;
        let show_search = is_open && can_search;

        let needle = if is_open && can_search {
            snap.query_input.read(cx).value().trim().to_lowercase()
        } else {
            String::new()
        };

        let visible_sections: Vec<MorphSelectSection> = if needle.is_empty() {
            sections
        } else {
            sections
                .into_iter()
                .filter_map(|mut sec| {
                    sec.options.retain(|opt| opt.matches_query(&needle));
                    (!sec.options.is_empty()).then_some(sec)
                })
                .collect()
        };
        let enabled_options: Vec<MorphSelectOption> = visible_sections
            .iter()
            .flat_map(|sec| sec.options.iter())
            .filter(|opt| !opt.disabled)
            .cloned()
            .collect();
        let current_active: Option<SharedString> = snap
            .active_value
            .clone()
            .filter(|act| enabled_options.iter().any(|opt| &opt.value == act))
            .or_else(|| enabled_options.first().map(|opt| opt.value.clone()));

        // Closed trigger width (`trigger_w`) and open list geometry (`list_w`, `list_h`).
        let display_label = selected_option
            .as_ref()
            .map(|opt| opt.label.clone())
            .unwrap_or_else(|| self.placeholder.clone());
        let has_icon = selected_option
            .as_ref()
            .is_some_and(|opt| opt.icon.is_some());
        let measured_w = *snap.measured_trigger_w.borrow();
        let trigger_w = if measured_w > 40.0 {
            measured_w
        } else {
            estimate_morph_trigger_width(&display_label, has_icon)
        };

        // Compute deterministic list face height from visible sections + rows.
        let raw_list_content_h: f32 = if visible_sections.is_empty() {
            46.0
        } else {
            let mut h = 0.0_f32;
            for (sec_idx, sec) in visible_sections.iter().enumerate() {
                if sec_idx > 0 {
                    h += 4.0;
                }
                if sec.label.is_some() {
                    h += MORPH_SELECT_GROUP_HEADER_H + 2.0;
                }
                let n = sec.options.len();
                h += n as f32 * MORPH_SELECT_OPTION_H + n.saturating_sub(1) as f32 * 2.0;
            }
            h
        };
        let list_scroll_h = (raw_list_content_h + 6.0).min(self.max_list_height);
        // `listFace` has `1px` divider and `6px` bottom padding on `.listFace`.
        let list_face_h = list_scroll_h + 7.0;
        let open_w = trigger_w.max(self.panel_width);
        let open_h = MORPH_SELECT_LID_H + list_face_h;

        let target_shape_w = if is_open { open_w } else { trigger_w };
        let target_shape_h = if is_open { open_h } else { MORPH_SELECT_LID_H };
        let shape_spec = if is_open {
            morph_select_grow_spring()
        } else {
            morph_select_shrink_spring()
        };
        let width_spec = morph_select_width_spring();

        let anchor_w = if reduced {
            trigger_w
        } else {
            arc_motion::arc_measured_spring(
                (self.id.clone(), "anchor-w"),
                (measured_w > 40.0).then_some(trigger_w),
                trigger_w,
                width_spec,
                window,
                cx,
            )
        };
        let shape_w = if reduced {
            target_shape_w
        } else {
            arc_motion::arc_measured_spring(
                (self.id.clone(), "shape-w"),
                (measured_w > 40.0 || is_open).then_some(target_shape_w),
                target_shape_w,
                if is_open { shape_spec } else { width_spec },
                window,
                cx,
            )
        };
        let shape_h = if reduced {
            target_shape_h
        } else {
            arc_spring(
                (self.id.clone(), "shape-h"),
                target_shape_h,
                shape_spec,
                window,
                cx,
            )
        };

        // Lifted label flight (`FLY = physical(0.30, 0)`) or directional roll (`GLIDE`).
        let fly_spec = if snap.fly_used_lift {
            morph_select_fly_spring()
        } else {
            morph_select_glide_spring()
        };
        let lid_val_x = if reduced {
            0.0
        } else {
            arc_spring_with_options(
                (self.id.clone(), format!("fly-x-{}", snap.fly_epoch)),
                0.0,
                SpringOptions::new(fly_spec).with_initial_value(snap.fly_from_x),
                window,
                cx,
            )
            .value
        };
        let lid_val_y = if reduced {
            0.0
        } else {
            arc_spring_with_options(
                (self.id.clone(), format!("fly-y-{}", snap.fly_epoch)),
                0.0,
                SpringOptions::new(fly_spec).with_initial_value(snap.fly_from_y),
                window,
                cx,
            )
            .value
        };
        let fly_elapsed = (now - snap.fly_started_at_secs).max(0.0);
        let lid_val_op = if snap.fly_used_lift {
            1.0
        } else if fly_elapsed < 0.22 {
            window.request_animation_frame();
            let t = (fly_elapsed / 0.20).clamp(0.0, 1.0) as f32;
            let e = if reduced {
                t
            } else {
                CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t)
            };
            let blur = BlurFallback::evaluate(px(4.0 * (1.0 - e)), reduced);
            (e * blur.opacity_multiplier).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let exit_op = if !snap.fly_used_lift && fly_elapsed < 0.12 {
            window.request_animation_frame();
            let t = (fly_elapsed / 0.12).clamp(0.0, 1.0) as f32;
            1.0 - t
        } else {
            0.0
        };

        // Chevron rotation `0 -> 180` on `GLIDE = physical(0.28, 0)`.
        let glide_spec = morph_select_glide_spring();
        let chevron_deg = if reduced {
            if is_open { 180.0 } else { 0.0 }
        } else {
            arc_spring(
                (self.id.clone(), "chevron-deg"),
                if is_open { 180.0 } else { 0.0 },
                glide_spec,
                window,
                cx,
            )
        };

        // `.listFace` entrance / exit sample.
        let toggle_elapsed = (now - snap.toggled_at_secs).max(0.0);
        let (list_face_op, list_face_y) =
            morph_select_list_face_sample(toggle_elapsed, is_open, reduced);
        if (is_open && toggle_elapsed < 0.26) || (!is_open && toggle_elapsed < 0.12) {
            window.request_animation_frame();
        }
        let render_list_face = is_open || shape_h > MORPH_SELECT_LID_H + 1.0 || list_face_op > 0.01;

        // Compute deterministic y-offset of every option inside `.options` so the highlight pill
        // and lifted-label flight always have exact coordinates on the very first frame.
        let mut computed_offsets: HashMap<SharedString, (f32, f32)> = HashMap::new();
        {
            let mut cur_y = 0.0_f32;
            for (sec_idx, sec) in visible_sections.iter().enumerate() {
                if sec_idx > 0 {
                    cur_y += 4.0;
                }
                if sec.label.is_some() {
                    cur_y += MORPH_SELECT_GROUP_HEADER_H + 2.0;
                }
                for (opt_idx, opt) in sec.options.iter().enumerate() {
                    if opt_idx > 0 {
                        cur_y += 2.0;
                    }
                    computed_offsets.insert(opt.value.clone(), (cur_y, MORPH_SELECT_OPTION_H));
                    cur_y += MORPH_SELECT_OPTION_H;
                }
            }
            *snap.option_y_offsets.borrow_mut() = computed_offsets.clone();
        }

        // Gliding highlight pill (`hy`, `hh`, `ho`).
        let active_geom = current_active
            .as_ref()
            .and_then(|val| computed_offsets.get(val).copied());
        let hi_op = arc_transition(
            (self.id.clone(), "hi-op"),
            if is_open && active_geom.is_some() {
                1.0
            } else {
                0.0
            },
            if reduced || !is_open {
                Duration::ZERO
            } else {
                Duration::from_millis(120)
            },
            if is_open {
                motion.ease.enter
            } else {
                motion.ease.standard
            },
            window,
            cx,
        );
        let (target_hy, target_hh) = active_geom.unwrap_or((0.0, MORPH_SELECT_OPTION_H));
        let (pill_y, pill_h) = if reduced || !snap.highlight_seeded || hi_op < 0.05 {
            let _ = arc_spring_with_options(
                (self.id.clone(), "hi-y"),
                target_hy,
                SpringOptions::new(glide_spec).with_initial_value(target_hy),
                window,
                cx,
            );
            let _ = arc_spring_with_options(
                (self.id.clone(), "hi-h"),
                target_hh,
                SpringOptions::new(glide_spec).with_initial_value(target_hh),
                window,
                cx,
            );
            if is_open && active_geom.is_some() && !snap.highlight_seeded {
                internal.update(cx, |s, _| s.highlight_seeded = true);
            }
            (target_hy, target_hh)
        } else {
            (
                arc_spring((self.id.clone(), "hi-y"), target_hy, glide_spec, window, cx),
                arc_spring((self.id.clone(), "hi-h"), target_hh, glide_spec, window, cx),
            )
        };

        // Surface colours & border transitions.
        let hover_p = arc_transition(
            (self.id.clone(), "shape-hover"),
            if !self.disabled && !is_open && snap.trigger_hovered {
                1.0
            } else {
                0.0
            },
            if reduced {
                Duration::ZERO
            } else {
                motion.duration.fast
            },
            motion.ease.standard,
            window,
            cx,
        );
        let open_p = arc_transition(
            (self.id.clone(), "shape-open-bg"),
            if is_open { 1.0 } else { 0.0 },
            if reduced {
                Duration::ZERO
            } else {
                motion.duration.fast
            },
            motion.ease.standard,
            window,
            cx,
        );
        let closed_bg = oklab_mix(colors.surface_muted, colors.surface, hover_p);
        let shape_bg = oklab_mix(colors.surface_raised, closed_bg, open_p);
        let shape_border = oklab_mix(
            colors.border_strong,
            colors.border,
            hover_p * (1.0 - open_p),
        );
        let shape_shadow = if is_open || shape_h > MORPH_SELECT_LID_H + 4.0 {
            Shadows::floating(theme.mode)
        } else {
            Shadows::resting(theme.mode)
        };

        // Invisible natural width measurement probe for the closed trigger.
        let measure_w_ref = snap.measured_trigger_w.clone();
        let measure_probe = canvas(
            move |rect, window, _| {
                let w = (f32::from(rect.size.width) + 1.0).ceil();
                if w > 40.0 {
                    let prev = *measure_w_ref.borrow();
                    *measure_w_ref.borrow_mut() = w;
                    if (prev - w).abs() > 0.5 {
                        window.request_animation_frame();
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let measure_el = div()
            .absolute()
            .top_0()
            .left_0()
            .h(ControlHeights::MD)
            .pl(px(14.0))
            .pr(px(36.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(Spacing::S2)
            .opacity(0.0)
            .child(measure_probe)
            .when_some(selected_option.as_ref().and_then(|o| o.icon), |this, ic| {
                this.child(Icon::new(ic).text_size(px(16.0)))
            })
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_medium()
                    .child(display_label.clone()),
            );

        // Outside pointer-down dismissal probe on `.shape`.
        let shape_bounds_ref = snap.shape_bounds.clone();
        let shape_bounds_outside = snap.shape_bounds.clone();
        let internal_outside = internal.clone();
        let shape_probe = canvas(
            move |rect, _, _| {
                *shape_bounds_ref.borrow_mut() = Some(rect);
            },
            move |_, _, window, _| {
                if is_open {
                    let s_ref = shape_bounds_outside.clone();
                    let st = internal_outside.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        let in_shape = s_ref.borrow().is_some_and(|b| b.contains(&event.position));
                        if !in_shape {
                            let t_now = motion_now(cx);
                            let q_in = st.read(cx).query_input.clone();
                            q_in.update(cx, |s, cx| s.set_value("", window, cx));
                            st.update(cx, |s, _| {
                                s.open = false;
                                s.toggled_at_secs = t_now;
                                s.highlight_seeded = false;
                                s.last_query = "".into();
                            });
                            window.refresh();
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0();

        // Lid value slot (visible when `!show_search`).
        let slot_op = arc_transition(
            (self.id.clone(), "slot-hidden-op"),
            if show_search { 0.0 } else { 1.0 },
            motion.duration.instant,
            motion.ease.standard,
            window,
            cx,
        );
        let value_fg = if selected_option.is_some() {
            colors.foreground
        } else {
            colors.text_muted
        };

        let mut lid_slot = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_hidden()
            .opacity(slot_op)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .ml(px(lid_val_x))
                    .mt(px(lid_val_y))
                    .opacity(lid_val_op)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S2)
                    .when_some(selected_option.as_ref().and_then(|o| o.icon), |this, ic| {
                        this.child(
                            div()
                                .size(px(20.0))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(colors.text_secondary)
                                .child(Icon::new(ic).text_size(px(16.0))),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(Typography::TEXT_SM)
                            .when(selected_option.is_some(), |this| this.font_medium())
                            .text_color(value_fg)
                            .truncate()
                            .child(display_label),
                    ),
            );

        if exit_op > 0.01
            && let Some(prev_lbl) = snap.previous_label.clone()
        {
            lid_slot = lid_slot.child(
                div()
                    .absolute()
                    .inset_0()
                    .mt(px(-(snap.fly_dir as f32) * 5.0 * (1.0 - exit_op)))
                    .opacity(exit_op)
                    .flex()
                    .items_center()
                    .text_size(Typography::TEXT_SM)
                    .font_medium()
                    .text_color(colors.text_secondary)
                    .truncate()
                    .child(prev_lbl),
            );
        }

        let trigger_id = ElementId::NamedChild(self.id.clone().into(), "trigger".into());
        let int_hover = internal.clone();
        let int_click = internal.clone();
        let focus_for_open = snap.focus_handle.clone();
        let selected_for_open = selected_val.clone();
        let disabled = self.disabled;

        let chevron_color = colors.text_muted;
        let lid_trigger = div()
            .id(trigger_id)
            .test_support()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .on_click(move |_, window, cx| {
                if disabled {
                    return;
                }
                let t_now = motion_now(cx);
                let mut became_open = false;
                let q_in = int_click.read(cx).query_input.clone();
                int_click.update(cx, |s, _| {
                    s.open = !s.open;
                    s.toggled_at_secs = t_now;
                    became_open = s.open;
                    if s.open {
                        s.active_value = selected_for_open.clone();
                        s.highlight_seeded = false;
                        s.last_query = "".into();
                    } else {
                        s.highlight_seeded = false;
                    }
                });
                if became_open {
                    q_in.update(cx, |s, cx| {
                        s.set_value("", window, cx);
                        if can_search {
                            s.focus(window, cx);
                        }
                    });
                    if !can_search {
                        window.focus(&focus_for_open, cx);
                    }
                }
                window.refresh();
            })
            .absolute()
            .inset_0()
            .w_full()
            .h(ControlHeights::MD)
            .pl(px(14.0))
            .pr(px(36.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(Spacing::S2)
            .when(!disabled, |this| this.cursor_pointer())
            .on_hover(move |hovered, window, cx| {
                int_hover.update(cx, |s, _| {
                    s.trigger_hovered = *hovered;
                });
                window.refresh();
            })
            .child(lid_slot)
            .child(
                div()
                    .absolute()
                    .top(px(14.0))
                    .right(px(12.0))
                    .size(px(16.0))
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |rect, _, window, _| {
                                let cx_pt = f32::from(rect.origin.x + rect.size.width * 0.5);
                                let cy_pt = f32::from(rect.origin.y + rect.size.height * 0.5);
                                paint_rotated_chevron(
                                    cx_pt,
                                    cy_pt,
                                    chevron_deg,
                                    chevron_color,
                                    window,
                                );
                            },
                        )
                        .size_full(),
                    ),
            );

        // Optional inline search row inside the lid when `can_search` and `is_open`.
        let search_row_el = if show_search {
            let has_query = !needle.is_empty();
            let int_clear_q = internal.clone();
            let int_close_hit = internal.clone();
            let int_close_icon = internal.clone();
            let hover_tint = oklab_mix(colors.foreground, colors.surface_raised, 0.08);
            Some(
                div()
                    .absolute()
                    .inset_0()
                    .pl(px(10.0))
                    .pr(px(4.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                "search-icon-close".into(),
                            ))
                            .test_support()
                            .role(Role::Button)
                            .aria_label("Close")
                            .on_click(move |_, window, cx| {
                                let t_now = motion_now(cx);
                                let q_in = int_close_icon.read(cx).query_input.clone();
                                q_in.update(cx, |s, cx| s.set_value("", window, cx));
                                int_close_icon.update(cx, |s, _| {
                                    s.open = false;
                                    s.toggled_at_secs = t_now;
                                    s.highlight_seeded = false;
                                    s.last_query = "".into();
                                });
                                window.refresh();
                            })
                            .size(px(24.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(Radii::PILL)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_tint))
                            .child(
                                Icon::new(IconName::Search)
                                    .text_size(px(16.0))
                                    .text_color(colors.text_muted),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.foreground)
                            .child(KitInput::new(&snap.query_input).appearance(false).w_full()),
                    )
                    .when(has_query, |this| {
                        this.child(
                            div()
                                .id(ElementId::NamedChild(
                                    self.id.clone().into(),
                                    "clear-search".into(),
                                ))
                                .test_support()
                                .role(Role::Button)
                                .aria_label("Clear search")
                                .on_click(move |_, window, cx| {
                                    let q_in = int_clear_q.read(cx).query_input.clone();
                                    q_in.update(cx, |s, cx| {
                                        s.set_value("", window, cx);
                                        s.focus(window, cx);
                                    });
                                    int_clear_q.update(cx, |s, _| {
                                        s.last_query = "".into();
                                        s.active_value = None;
                                    });
                                    window.refresh();
                                })
                                .size(px(24.0))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(Radii::PILL)
                                .bg(hover_tint)
                                .text_color(colors.text_secondary)
                                .cursor_pointer()
                                .child(Icon::new(IconName::X).text_size(px(13.0))),
                        )
                    })
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                "close-hit".into(),
                            ))
                            .test_support()
                            .role(Role::Button)
                            .aria_label("Close")
                            .on_click(move |_, window, cx| {
                                let t_now = motion_now(cx);
                                let q_in = int_close_hit.read(cx).query_input.clone();
                                q_in.update(cx, |s, cx| s.set_value("", window, cx));
                                int_close_hit.update(cx, |s, _| {
                                    s.open = false;
                                    s.toggled_at_secs = t_now;
                                    s.highlight_seeded = false;
                                    s.last_query = "".into();
                                });
                                window.refresh();
                            })
                            .size(px(36.0))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(Radii::PILL)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_tint))
                            .child(
                                div().size(px(16.0)).child(
                                    canvas(
                                        |_, _, _| {},
                                        move |rect, _, window, _| {
                                            let cx_pt =
                                                f32::from(rect.origin.x + rect.size.width * 0.5);
                                            let cy_pt =
                                                f32::from(rect.origin.y + rect.size.height * 0.5);
                                            paint_rotated_chevron(
                                                cx_pt,
                                                cy_pt,
                                                chevron_deg,
                                                chevron_color,
                                                window,
                                            );
                                        },
                                    )
                                    .size_full(),
                                ),
                            ),
                    ),
            )
        } else {
            None
        };

        let lid_el = div()
            .relative()
            .w_full()
            .h(ControlHeights::MD)
            .flex_none()
            .when(!show_search, |this| this.child(lid_trigger))
            .when_some(search_row_el, |this, sr| this.child(sr));

        // `.listFace` hanging below the lid at `top: 44px`, width `open_w`.
        let list_face_el = if render_list_face {
            let hi_bg = oklab_mix(colors.foreground, colors.surface_raised, 0.065);
            let mut section_els = Vec::with_capacity(visible_sections.len());

            for (sec_idx, sec) in visible_sections.iter().enumerate() {
                let mut group_div = div()
                    .w_full()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .when(sec_idx > 0, |this| this.mt(px(4.0)));

                if let Some(sec_label) = &sec.label {
                    group_div = group_div.child(
                        div()
                            .flex_none()
                            .h(px(MORPH_SELECT_GROUP_HEADER_H))
                            .px(px(10.0))
                            .pt(px(8.0))
                            .pb(px(4.0))
                            .flex()
                            .items_center()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(sec_label.clone()),
                    );
                }

                for opt in &sec.options {
                    let is_selected = selected_val.as_ref() == Some(&opt.value);
                    let is_active = current_active.as_ref() == Some(&opt.value) && !opt.disabled;
                    let check_op = arc_transition(
                        (self.id.clone(), format!("check-op-{}", opt.value)),
                        if is_selected { 1.0 } else { 0.0 },
                        if reduced {
                            Duration::ZERO
                        } else {
                            motion.duration.fast
                        },
                        motion.ease.standard,
                        window,
                        cx,
                    );
                    let check_scale = if reduced {
                        if is_selected { 1.0 } else { 0.6 }
                    } else {
                        arc_spring(
                            (self.id.clone(), format!("check-sc-{}", opt.value)),
                            if is_selected { 1.0 } else { 0.6 },
                            glide_spec,
                            window,
                            cx,
                        )
                    };

                    let row_fg = if opt.disabled {
                        colors.text_muted
                    } else if is_active || is_selected {
                        colors.foreground
                    } else {
                        colors.text_secondary
                    };
                    let check_color = colors.foreground;
                    let int_hi = internal.clone();
                    let int_commit = internal.clone();
                    let on_change = self.on_value_change.clone();
                    let opt_val = opt.value.clone();
                    let opt_val_for_hi = opt.value.clone();
                    let opt_label = opt.label.clone();
                    let opt_icon = opt.icon;
                    let opt_meta = opt.meta.clone();
                    let opt_disabled = opt.disabled;
                    let row_y = computed_offsets
                        .get(&opt.value)
                        .map(|(y, _)| *y)
                        .unwrap_or(0.0);

                    group_div = group_div.child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                SharedString::from(format!("option-{}", opt.value)),
                            ))
                            .test_support()
                            .role(Role::ListBoxOption)
                            .aria_label(opt_label.clone())
                            .relative()
                            .flex_none()
                            .w_full()
                            .h(px(MORPH_SELECT_OPTION_H))
                            .min_h(px(MORPH_SELECT_OPTION_H))
                            .pl(px(8.0))
                            .pr(px(10.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .rounded(px(6.0))
                            .text_size(Typography::TEXT_SM)
                            .text_color(row_fg)
                            .opacity(if opt_disabled { 0.6 } else { 1.0 })
                            .when(!opt_disabled, |this| this.cursor_pointer())
                            .on_hover(move |hovered, window, cx| {
                                if opt_disabled || !*hovered {
                                    return;
                                }
                                int_hi.update(cx, |s, _| {
                                    s.active_value = Some(opt_val_for_hi.clone());
                                });
                                window.refresh();
                            })
                            .on_click(move |_, window, cx| {
                                if opt_disabled {
                                    return;
                                }
                                let t_now = motion_now(cx);
                                // Distance from this option row inside `.listFace` (`top: 44 + 6 + row_y`)
                                // up to the lid centre (`y = 0`).
                                let lift_y = MORPH_SELECT_LID_H + 6.0 + row_y;
                                let q_in = int_commit.read(cx).query_input.clone();
                                q_in.update(cx, |s, cx| s.set_value("", window, cx));
                                int_commit.update(cx, |s, _| {
                                    let changed = s.last_selected.as_ref() != Some(&opt_val);
                                    s.uncontrolled_value = Some(opt_val.clone());
                                    s.last_selected = Some(opt_val.clone());
                                    s.open = false;
                                    s.toggled_at_secs = t_now;
                                    s.highlight_seeded = false;
                                    s.last_query = "".into();
                                    if changed {
                                        s.fly_used_lift = true;
                                        s.fly_from_x = 0.0;
                                        s.fly_from_y = lift_y;
                                        s.fly_epoch = s.fly_epoch.wrapping_add(1);
                                        s.fly_started_at_secs = t_now;
                                    }
                                });
                                if let Some(cb) = &on_change {
                                    cb(&opt_val, window, cx);
                                }
                                window.refresh();
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(Spacing::S2)
                                    .font_medium()
                                    .when_some(opt_icon, |this, ic| {
                                        this.child(
                                            div()
                                                .size(px(20.0))
                                                .flex_none()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_color(colors.text_secondary)
                                                .child(Icon::new(ic).text_size(px(16.0))),
                                        )
                                    })
                                    .child(div().flex_1().min_w_0().truncate().child(opt_label)),
                            )
                            .when_some(opt_meta, |this, m| {
                                this.child(
                                    div()
                                        .flex_none()
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_muted)
                                        .child(m),
                                )
                            })
                            .child(
                                div().size(px(16.0)).flex_none().child(
                                    canvas(
                                        |_, _, _| {},
                                        move |rect, _, window, _| {
                                            let cx_pt =
                                                f32::from(rect.origin.x + rect.size.width * 0.5);
                                            let cy_pt =
                                                f32::from(rect.origin.y + rect.size.height * 0.5);
                                            paint_scaled_check(
                                                cx_pt,
                                                cy_pt,
                                                check_scale,
                                                check_op,
                                                check_color,
                                                window,
                                            );
                                        },
                                    )
                                    .size_full(),
                                ),
                            ),
                    );
                }

                section_els.push(group_div.into_any_element());
            }

            let options_box = if visible_sections.is_empty() {
                div()
                    .w_full()
                    .px(px(10.0))
                    .pt(px(12.0))
                    .pb(px(14.0))
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_muted)
                    .child(SharedString::from(format!("No matches for “{needle}”")))
                    .into_any_element()
            } else {
                div()
                    .id(ElementId::NamedChild(
                        self.id.clone().into(),
                        "listbox".into(),
                    ))
                    .role(Role::ListBox)
                    .relative()
                    .w_full()
                    .flex()
                    .flex_col()
                    .when(hi_op > 0.01, |this| {
                        this.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(px(pill_y))
                                .h(px(pill_h))
                                .rounded(px(6.0))
                                .bg(hi_bg)
                                .opacity(hi_op),
                        )
                    })
                    .children(section_els)
                    .into_any_element()
            };

            Some(
                div()
                    .w(px(open_w))
                    .px(px(6.0))
                    .pb(px(6.0))
                    .mt(px(list_face_y))
                    .opacity(list_face_op)
                    .flex()
                    .flex_col()
                    .child(
                        // `1px` subtle divider inset by `14px` (`left: 14px; right: 14px`).
                        div()
                            .flex_none()
                            .mx(px(8.0))
                            .h(px(1.0))
                            .bg(colors.border_subtle),
                    )
                    .child(
                        div()
                            .id(ElementId::NamedChild(
                                self.id.clone().into(),
                                "scroll".into(),
                            ))
                            .w_full()
                            .h(px(list_scroll_h))
                            .max_h(px(self.max_list_height))
                            .pt(px(6.0))
                            .overflow_y_scroll()
                            .on_scroll(|_, _, cx| cx.stop_propagation())
                            .child(options_box),
                    ),
            )
        } else {
            None
        };

        let int_key = internal.clone();
        let enabled_for_key = enabled_options.clone();
        let current_for_key = current_active.clone();
        let offsets_for_key = computed_offsets;
        let on_change_key = self.on_value_change.clone();
        let focus_handle = snap.focus_handle.clone();
        let align_end = self.align == MorphSelectAlign::End;

        let shape_el = div()
            .id(ElementId::NamedChild(
                self.id.clone().into(),
                "shape".into(),
            ))
            .test_support()
            .track_focus(&focus_handle)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let currently_open = int_key.read(cx).open;
                if !currently_open {
                    return;
                }
                let cur_pos = current_for_key
                    .as_ref()
                    .and_then(|c| enabled_for_key.iter().position(|o| &o.value == c));
                match event.keystroke.key.as_str() {
                    "escape" => {
                        let t_now = motion_now(cx);
                        let q_in = int_key.read(cx).query_input.clone();
                        q_in.update(cx, |s, cx| s.set_value("", window, cx));
                        int_key.update(cx, |s, _| {
                            s.open = false;
                            s.toggled_at_secs = t_now;
                            s.highlight_seeded = false;
                            s.last_query = "".into();
                        });
                        window.refresh();
                    }
                    "down" | "arrowdown" => {
                        if !enabled_for_key.is_empty() {
                            let next_idx = match cur_pos {
                                Some(i) => (i + 1).min(enabled_for_key.len() - 1),
                                None => 0,
                            };
                            let next_val = enabled_for_key[next_idx].value.clone();
                            int_key.update(cx, |s, _| s.active_value = Some(next_val));
                            window.refresh();
                        }
                    }
                    "up" | "arrowup" => {
                        if !enabled_for_key.is_empty() {
                            let prev_idx = match cur_pos {
                                Some(i) => i.saturating_sub(1),
                                None => 0,
                            };
                            let prev_val = enabled_for_key[prev_idx].value.clone();
                            int_key.update(cx, |s, _| s.active_value = Some(prev_val));
                            window.refresh();
                        }
                    }
                    "home" => {
                        if let Some(first) = enabled_for_key.first() {
                            let v = first.value.clone();
                            int_key.update(cx, |s, _| s.active_value = Some(v));
                            window.refresh();
                        }
                    }
                    "end" => {
                        if let Some(last) = enabled_for_key.last() {
                            let v = last.value.clone();
                            int_key.update(cx, |s, _| s.active_value = Some(v));
                            window.refresh();
                        }
                    }
                    "enter" => {
                        if let Some(idx) = cur_pos
                            && let Some(opt) = enabled_for_key.get(idx)
                        {
                            let chosen = opt.value.clone();
                            let row_y =
                                offsets_for_key.get(&chosen).map(|(y, _)| *y).unwrap_or(0.0);
                            let lift_y = MORPH_SELECT_LID_H + 6.0 + row_y;
                            let t_now = motion_now(cx);
                            let q_in = int_key.read(cx).query_input.clone();
                            q_in.update(cx, |s, cx| s.set_value("", window, cx));
                            int_key.update(cx, |s, _| {
                                let changed = s.last_selected.as_ref() != Some(&chosen);
                                s.uncontrolled_value = Some(chosen.clone());
                                s.last_selected = Some(chosen.clone());
                                s.open = false;
                                s.toggled_at_secs = t_now;
                                s.highlight_seeded = false;
                                s.last_query = "".into();
                                if changed {
                                    s.fly_used_lift = true;
                                    s.fly_from_x = 0.0;
                                    s.fly_from_y = lift_y;
                                    s.fly_epoch = s.fly_epoch.wrapping_add(1);
                                    s.fly_started_at_secs = t_now;
                                }
                            });
                            if let Some(cb) = &on_change_key {
                                cb(&chosen, window, cx);
                            }
                            window.refresh();
                        }
                    }
                    _ => {}
                }
            })
            .absolute()
            .top_0()
            .when(!align_end, |this| this.left_0())
            .when(align_end, |this| this.right_0())
            .w(px(shape_w))
            .h(px(shape_h))
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(shape_border)
            .bg(shape_bg)
            .shadow(shape_shadow)
            .opacity(if disabled { 0.55 } else { 1.0 })
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(shape_probe)
            .child(lid_el)
            .when_some(list_face_el, |this, lf| this.child(lf));

        let elevated = is_open || shape_h > MORPH_SELECT_LID_H + 0.5;
        let anchor = div()
            .relative()
            .w(px(anchor_w))
            .h(ControlHeights::MD)
            .child(measure_el)
            .child(if elevated {
                deferred(shape_el).with_priority(25).into_any_element()
            } else {
                shape_el.into_any_element()
            });

        div()
            .id(self.id)
            .test_support()
            .flex()
            .flex_col()
            .when(!align_end, |this| this.items_start())
            .when(align_end, |this| this.items_end())
            .gap(Spacing::S2)
            .when(!self.hide_label, |this| {
                this.child(
                    div()
                        .text_size(Typography::TEXT_SM)
                        .font_medium()
                        .text_color(colors.text_secondary)
                        .child(self.label),
                )
            })
            .child(anchor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_morph_select_items_gathers_consecutive_loose_options() {
        let items = vec![
            MorphSelectItem::Option(MorphSelectOption::new("a", "Alpha")),
            MorphSelectItem::Option(MorphSelectOption::new("b", "Beta")),
            MorphSelectItem::Group(MorphSelectGroup::new(
                "Group 1",
                [MorphSelectOption::new("c", "Charlie")],
            )),
            MorphSelectItem::Option(MorphSelectOption::new("d", "Delta")),
        ];
        let sections = normalize_morph_select_items(&items);
        assert_eq!(sections.len(), 3);
        assert!(sections[0].label.is_none());
        assert_eq!(sections[0].options.len(), 2);
        assert_eq!(sections[1].label, Some("Group 1".into()));
        assert_eq!(sections[2].options.len(), 1);
    }

    #[test]
    fn morph_select_option_matches_label_meta_and_keywords() {
        let opt = MorphSelectOption::new("tokyo", "Tokyo")
            .meta("UTC+9")
            .keywords("japan asia");
        assert!(opt.matches_query("tokyo"));
        assert!(opt.matches_query("utc+9"));
        assert!(opt.matches_query("japan"));
        assert!(!opt.matches_query("zurich"));
    }

    #[test]
    fn morph_select_list_face_sample_respects_40ms_open_delay() {
        let (op_early, y_early) = morph_select_list_face_sample(0.02, true, false);
        assert!(op_early < 1e-4);
        assert!((y_early - (-6.0)).abs() < 1e-4);

        let (op_settled, y_settled) = morph_select_list_face_sample(0.28, true, false);
        assert!((op_settled - 1.0).abs() < 1e-4);
        assert!(y_settled.abs() < 1e-4);
    }
}
