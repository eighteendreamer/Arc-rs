//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/button-group/button-group.tsx` & `.module.css`
//!
//! P2 Component #5: `button-group`
//!
//! - Joins related actions into one bordered surface with hairline dividers and zero gaps.
//! - One travelling highlight pill (`inset = 3px`, `motion.spring.snappy`) glides between segments
//!   under pointer hover, press, or open menu chevron; adjacent dividers fade away (`quiet`).
//! - Variants: `Outline` | `Solid`; sizes: `Sm` (36px) | `Md` (44px); orientations: `Horizontal` | `Vertical`.
//! - Optional trailing chevron menu anchored to the group edge (`deferred` overlay, `ArcPresence`,
//!   35ms staggered items, Escape & outside-click dismiss).

use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

use arc_motion::{
    ArcPresence, ArcPresenceConfig, CubicBezier, LayoutSnapshot, arc_spring, arc_transition,
    is_reduced_motion, layout::layout_scope_key, motion_now, sample_shared_layout,
};
use arc_tokens::{
    ActiveArcTheme as _, ControlHeights, Radii, Shadows, Spacing, Typography, oklab_mix,
};
use gpui_kit::{
    App, BorderStyle, Bounds, Edges, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement, PathBuilder, Pixels, RenderOnce, Role,
    SharedString, Styled, TestSupportExt as _, Window, assets::IconName,
    base::Button as BaseButton, bounds, canvas, deferred, div, point, prelude::*, px, quad, size,
};

type SelectHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

const MENU_KEY: &str = "__button-group-menu";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ButtonGroupVariant {
    #[default]
    Outline,
    Solid,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ButtonGroupSize {
    Sm,
    #[default]
    Md,
}

impl ButtonGroupSize {
    pub const fn height(self) -> Pixels {
        match self {
            Self::Sm => ControlHeights::SM,
            Self::Md => ControlHeights::MD,
        }
    }

    pub const fn pad_x(self) -> Pixels {
        match self {
            Self::Sm => px(12.0),
            Self::Md => px(14.0),
        }
    }

    pub const fn divider_inset(self) -> Pixels {
        match self {
            Self::Sm => px(9.0),
            Self::Md => px(11.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone)]
pub struct ButtonGroupItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub icon_only: bool,
    pub disabled: bool,
    pub on_select: Option<SelectHandler>,
}

impl ButtonGroupItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
            disabled: false,
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone)]
pub struct ButtonGroupMenuItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub disabled: bool,
    pub destructive: bool,
    pub on_select: Option<SelectHandler>,
}

impl ButtonGroupMenuItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
            destructive: false,
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone)]
pub struct ButtonGroupMenu {
    pub label: SharedString,
    pub items: Vec<ButtonGroupMenuItem>,
}

impl ButtonGroupMenu {
    pub fn new(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = ButtonGroupMenuItem>,
    ) -> Self {
        Self {
            label: label.into(),
            items: items.into_iter().collect(),
        }
    }
}

#[derive(Clone)]
struct ButtonGroupInternal {
    hovered_key: Option<SharedString>,
    pressed_key: Option<SharedString>,
    menu_open: bool,
    opened_at_secs: f64,
    highlighted_menu_idx: Option<usize>,
    segment_bounds: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    group_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    menu_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    menu_focus: FocusHandle,
}

impl ButtonGroupInternal {
    fn new(now: f64, menu_focus: FocusHandle) -> Self {
        Self {
            hovered_key: None,
            pressed_key: None,
            menu_open: false,
            opened_at_secs: now - 10.0,
            highlighted_menu_idx: None,
            segment_bounds: Rc::new(RefCell::new(HashMap::new())),
            group_bounds: Rc::new(RefCell::new(None)),
            menu_bounds: Rc::new(RefCell::new(None)),
            menu_focus,
        }
    }
}

/// Arc `ButtonGroup` joining segments into one surface with a travelling highlight pill,
/// quiet hairline dividers, and optional trailing dropdown menu.
#[derive(IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    label: SharedString,
    items: Vec<ButtonGroupItem>,
    menu: Option<ButtonGroupMenu>,
    variant: ButtonGroupVariant,
    size: ButtonGroupSize,
    orientation: ButtonGroupOrientation,
    disabled: bool,
}

impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            menu: None,
            variant: ButtonGroupVariant::Outline,
            size: ButtonGroupSize::Md,
            orientation: ButtonGroupOrientation::Horizontal,
            disabled: false,
        }
    }

    pub fn item(mut self, item: ButtonGroupItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ButtonGroupItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn menu(mut self, menu: ButtonGroupMenu) -> Self {
        self.menu = Some(menu);
        self
    }

    pub fn variant(mut self, variant: ButtonGroupVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonGroupSize) -> Self {
        self.size = size;
        self
    }

    pub fn orientation(mut self, orientation: ButtonGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn paint_chevron(cx: f32, cy: f32, deg: f32, color: Hsla, window: &mut Window) {
    let rad = deg.to_radians();
    let (c, s) = (rad.cos(), rad.sin());
    let pts = [(-4.0_f32, -2.0_f32), (0.0, 2.0), (4.0, -2.0)];
    let mut b = PathBuilder::stroke(px(1.75));
    for (i, (lx, ly)) in pts.iter().enumerate() {
        let p = point(px(cx + lx * c - ly * s), px(cy + lx * s + ly * c));
        if i == 0 {
            b.move_to(p);
        } else {
            b.line_to(p);
        }
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

impl RenderOnce for ButtonGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-button-group-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            ButtonGroupInternal::new(now, cx.focus_handle())
        });

        let snap = internal.read(cx).clone();
        let is_open = snap.menu_open && !self.disabled;
        let vertical = self.orientation == ButtonGroupOrientation::Vertical;
        let solid = self.variant == ButtonGroupVariant::Solid;

        let active_key: Option<SharedString> = if self.disabled {
            None
        } else {
            snap.hovered_key
                .clone()
                .or_else(|| snap.pressed_key.clone())
                .or_else(|| is_open.then(|| SharedString::from(MENU_KEY)))
        };

        let all_keys: Vec<SharedString> = self
            .items
            .iter()
            .map(|i| i.id.clone())
            .chain(self.menu.as_ref().map(|_| SharedString::from(MENU_KEY)))
            .collect();
        let active_index = active_key
            .as_ref()
            .and_then(|k| all_keys.iter().position(|x| x == k));

        let highlight_opacity = arc_transition(
            (self.id.clone(), "highlight-op"),
            if active_key.is_some() { 1.0 } else { 0.0 },
            if reduced {
                motion.duration.instant
            } else {
                motion.duration.fast
            },
            motion.ease.standard,
            window,
            cx,
        );

        let chevron_deg = if reduced {
            if is_open { 180.0 } else { 0.0 }
        } else {
            arc_spring(
                (self.id.clone(), "chevron-deg"),
                if is_open { 180.0 } else { 0.0 },
                motion.spring.snappy,
                window,
                cx,
            )
        };

        let (group_bg, group_border, group_fg, divider_color, hi_bg, hi_pressed_bg, muted_ink) =
            if solid {
                (
                    colors.foreground,
                    colors.foreground,
                    colors.background,
                    oklab_mix(colors.background, colors.foreground, 0.20),
                    oklab_mix(colors.background, colors.foreground, 0.13),
                    oklab_mix(colors.background, colors.foreground, 0.22),
                    oklab_mix(colors.background, colors.foreground, 0.72),
                )
            } else {
                (
                    colors.surface,
                    colors.border,
                    colors.foreground,
                    colors.border,
                    colors.surface_muted,
                    oklab_mix(colors.surface_muted, colors.border_strong, 0.30),
                    colors.text_secondary,
                )
            };

        let is_active_pressed =
            active_key.is_some() && active_key == snap.pressed_key && !self.disabled;
        let active_hi_color = {
            let base_c = if is_active_pressed {
                hi_pressed_bg
            } else {
                hi_bg
            };
            Hsla {
                a: base_c.a * highlight_opacity,
                ..base_c
            }
        };

        // Travelling highlight pill rendered in backdrop canvas (group-local FLIP coordinates).
        let scope = layout_scope_key(&self.id);
        let seg_bounds_ref = snap.segment_bounds.clone();
        let group_bounds_ref = snap.group_bounds.clone();
        let group_bounds_out = snap.group_bounds.clone();
        let menu_bounds_out = snap.menu_bounds.clone();
        let internal_out = internal.clone();
        let active_for_hi = active_key.clone();
        let snappy = motion.spring.snappy;

        let highlight_canvas = canvas(
            move |rect, _, _| {
                *group_bounds_ref.borrow_mut() = Some(rect);
            },
            move |group_rect, _, window, cx| {
                if let Some(key) = &active_for_hi
                    && highlight_opacity > 0.01
                    && let Some(seg_rect) = seg_bounds_ref.borrow().get(key).copied()
                {
                    let inset = px(3.0);
                    let local_rect = bounds(
                        point(
                            seg_rect.origin.x - group_rect.origin.x + inset,
                            seg_rect.origin.y - group_rect.origin.y + inset,
                        ),
                        size(
                            (seg_rect.size.width - inset * 2.0).max(px(0.0)),
                            (seg_rect.size.height - inset * 2.0).max(px(0.0)),
                        ),
                    );
                    let target = LayoutSnapshot::uniform_radius(local_rect, px(14.0));
                    let flip = sample_shared_layout(
                        scope.clone(),
                        "highlight",
                        target,
                        Some(snappy),
                        window,
                        cx,
                    );
                    let paint_rect =
                        bounds(group_rect.origin + flip.bounds.origin, flip.bounds.size);
                    window.paint_quad(quad(
                        paint_rect,
                        flip.corner_radii,
                        active_hi_color,
                        Edges::default(),
                        Hsla::transparent_black(),
                        BorderStyle::Solid,
                    ));
                }

                if is_open {
                    let g_ref = group_bounds_out.clone();
                    let m_ref = menu_bounds_out.clone();
                    let st = internal_out.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        let in_g = g_ref.borrow().is_some_and(|b| b.contains(&event.position));
                        let in_m = m_ref.borrow().is_some_and(|b| b.contains(&event.position));
                        if !in_g && !in_m {
                            st.update(cx, |s, _| {
                                s.menu_open = false;
                                s.highlighted_menu_idx = None;
                            });
                            window.refresh();
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0();

        let seg_h = self.size.height() - px(2.0);
        let pad_x = self.size.pad_x();
        let div_inset = if vertical {
            px(10.0)
        } else {
            self.size.divider_inset()
        };

        let quiet_divider =
            |idx: usize| -> bool { active_index.is_some_and(|ai| idx == ai || idx == ai + 1) };

        let mut segment_elements = Vec::with_capacity(self.items.len() + 1);
        for (idx, item) in self.items.iter().enumerate() {
            let item_disabled = self.disabled || item.disabled;
            let key = item.id.clone();
            let seg_id = ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("seg-{}", item.id)),
            );
            let seg_bounds = snap.segment_bounds.clone();
            let key_measure = key.clone();
            let probe = canvas(
                move |rect, _, _| {
                    seg_bounds.borrow_mut().insert(key_measure.clone(), rect);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0();

            let int_hover = internal.clone();
            let int_down = internal.clone();
            let int_up = internal.clone();
            let int_out = internal.clone();
            let key_hover = key.clone();
            let key_down = key.clone();
            let on_select = item.on_select.clone();

            let show_divider = idx > 0 && !quiet_divider(idx);
            let divider_el = if show_divider {
                Some(if vertical {
                    div()
                        .absolute()
                        .top_0()
                        .left(div_inset)
                        .right(div_inset)
                        .h(px(1.0))
                        .bg(divider_color)
                } else {
                    div()
                        .absolute()
                        .left_0()
                        .top(div_inset)
                        .bottom(div_inset)
                        .w(px(1.0))
                        .bg(divider_color)
                })
            } else {
                None
            };

            let seg = BaseButton::new(seg_id)
                .disabled(item_disabled)
                .accessibility_label(item.label.clone())
                .on_click(move |_, window, cx| {
                    if item_disabled {
                        return;
                    }
                    if let Some(cb) = &on_select {
                        cb(&(), window, cx);
                    }
                    window.refresh();
                })
                .relative()
                .flex_none()
                .flex()
                .flex_row()
                .items_center()
                .when(vertical && !item.icon_only, |this| {
                    this.w_full().justify_start()
                })
                .when(!vertical || item.icon_only, |this| this.justify_center())
                .h(seg_h)
                .when(item.icon_only, |this| this.w(seg_h))
                .when(!item.icon_only, |this| this.min_w(seg_h).px(pad_x))
                .gap(if self.size == ButtonGroupSize::Sm {
                    px(6.0)
                } else {
                    Spacing::S2
                })
                .text_size(Typography::TEXT_SM)
                .text_color(group_fg)
                .when(!item_disabled, |this| this.cursor_pointer())
                .on_hover(move |hovered, window, cx| {
                    if item_disabled {
                        return;
                    }
                    int_hover.update(cx, |s, _| {
                        if *hovered {
                            s.hovered_key = Some(key_hover.clone());
                        } else if s.hovered_key.as_ref() == Some(&key_hover) {
                            s.hovered_key = None;
                            s.pressed_key = None;
                        }
                    });
                    window.refresh();
                })
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if item_disabled {
                        return;
                    }
                    int_down.update(cx, |s, _| s.pressed_key = Some(key_down.clone()));
                    window.refresh();
                })
                .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    int_up.update(cx, |s, _| s.pressed_key = None);
                    window.refresh();
                })
                .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    int_out.update(cx, |s, _| s.pressed_key = None);
                    window.refresh();
                })
                .child(probe)
                .when_some(divider_el, |this, d| this.child(d))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(if self.size == ButtonGroupSize::Sm {
                            px(6.0)
                        } else {
                            Spacing::S2
                        })
                        .when(item.disabled && !self.disabled, |this| this.opacity(0.4))
                        .when_some(item.icon, |this, icon| this.child(icon))
                        .when(!item.icon_only, |this| this.child(item.label.clone())),
                );

            segment_elements.push(seg.into_any_element());
        }

        // Optional trailing chevron trigger segment + floating menu.
        let mut menu_overlay = None;
        if let Some(menu) = self.menu {
            let trigger_idx = self.items.len();
            let trigger_id = ElementId::NamedChild(self.id.clone().into(), "menu-trigger".into());
            let seg_bounds = snap.segment_bounds.clone();
            let probe = canvas(
                move |rect, _, _| {
                    seg_bounds
                        .borrow_mut()
                        .insert(SharedString::from(MENU_KEY), rect);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0();

            let int_hover = internal.clone();
            let int_click = internal.clone();
            let is_disabled = self.disabled;
            let focus_open = snap.menu_focus.clone();
            let show_divider = trigger_idx > 0 && !quiet_divider(trigger_idx);
            let divider_el = if show_divider {
                Some(if vertical {
                    div()
                        .absolute()
                        .top_0()
                        .left(div_inset)
                        .right(div_inset)
                        .h(px(1.0))
                        .bg(divider_color)
                } else {
                    div()
                        .absolute()
                        .left_0()
                        .top(div_inset)
                        .bottom(div_inset)
                        .w(px(1.0))
                        .bg(divider_color)
                })
            } else {
                None
            };

            let chevron_color = if is_open { group_fg } else { muted_ink };
            let trigger_w = self.size.height() - px(6.0);
            let trigger = BaseButton::new(trigger_id)
                .disabled(self.disabled)
                .selected(is_open)
                .accessibility_label(menu.label.clone())
                .on_click(move |_, window, cx| {
                    if is_disabled {
                        return;
                    }
                    let t_now = motion_now(cx);
                    let mut opened = false;
                    int_click.update(cx, |s, _| {
                        s.menu_open = !s.menu_open;
                        opened = s.menu_open;
                        if s.menu_open {
                            s.opened_at_secs = t_now;
                            s.highlighted_menu_idx = Some(0);
                        } else {
                            s.highlighted_menu_idx = None;
                        }
                    });
                    if opened {
                        window.focus(&focus_open, cx);
                    }
                    window.refresh();
                })
                .relative()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .h(seg_h)
                .when(vertical, |this| this.w_full())
                .when(!vertical, |this| this.w(trigger_w))
                .when(!self.disabled, |this| this.cursor_pointer())
                .on_hover(move |hovered, window, cx| {
                    if is_disabled {
                        return;
                    }
                    int_hover.update(cx, |s, _| {
                        if *hovered {
                            s.hovered_key = Some(SharedString::from(MENU_KEY));
                        } else if s.hovered_key.as_deref() == Some(MENU_KEY) {
                            s.hovered_key = None;
                        }
                    });
                    window.refresh();
                })
                .child(probe)
                .when_some(divider_el, |this, d| this.child(d))
                .child(
                    canvas(
                        |_, _, _| {},
                        move |rect, _, window, _| {
                            let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                            let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                            paint_chevron(cx, cy, chevron_deg, chevron_color, window);
                        },
                    )
                    .size(px(16.0)),
                );
            segment_elements.push(trigger.into_any_element());

            let menu_presence = ArcPresence::new((self.id.clone(), "menu-presence"), is_open)
                .animate_initial(false)
                .config(ArcPresenceConfig {
                    enter_duration: motion.duration.fast,
                    exit_duration: Duration::from_millis(130),
                    enter_ease: motion.ease.enter,
                    exit_ease: motion.ease.standard,
                    fade_on_reduced_motion: true,
                })
                .sample(window, cx);

            if menu_presence.should_render() && !menu.items.is_empty() {
                let p = menu_presence.progress.clamp(0.0, 1.0);
                let menu_y = if reduced { 0.0 } else { -5.0 * (1.0 - p) };
                let menu_elapsed = (now - snap.opened_at_secs).max(0.0);
                let menu_bounds_ref = snap.menu_bounds.clone();
                let menu_probe = canvas(
                    move |rect, _, _| {
                        *menu_bounds_ref.borrow_mut() = Some(rect);
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0();
                let int_key = internal.clone();
                let items_key = menu.items.clone();
                let menu_focus = snap.menu_focus.clone();
                let hi_idx = snap.highlighted_menu_idx;

                let rows = menu.items.into_iter().enumerate().map(|(i, act)| {
                    let item_id = ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from(format!("bg-menu-{}", act.id)),
                    );
                    let delay = if reduced {
                        0.0
                    } else {
                        (i.min(4) as f64) * 0.035
                    };
                    let op = if reduced || !is_open {
                        1.0
                    } else {
                        let t = ((menu_elapsed - delay) / motion.duration.standard.as_secs_f64())
                            .clamp(0.0, 1.0) as f32;
                        if t < 1.0 {
                            window.request_animation_frame();
                        }
                        CubicBezier::from_spec(motion.ease.enter).sample(t)
                    };
                    let item_fg = if act.destructive {
                        colors.danger
                    } else {
                        colors.foreground
                    };
                    let hi_row_bg = if act.destructive {
                        oklab_mix(colors.danger, colors.surface, 0.08)
                    } else {
                        colors.surface_muted
                    };
                    let int_hi = internal.clone();
                    let int_sel = internal.clone();
                    let on_select = act.on_select.clone();
                    let act_disabled = act.disabled;

                    div()
                        .id(item_id)
                        .test_support()
                        .role(Role::MenuItem)
                        .aria_label(act.label.clone())
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .min_h(ControlHeights::SM)
                        .px(px(11.0))
                        .rounded(px(20.0))
                        .text_size(Typography::TEXT_SM)
                        .text_color(item_fg)
                        .bg(if hi_idx == Some(i) && !act_disabled {
                            hi_row_bg
                        } else {
                            Hsla::transparent_black()
                        })
                        .opacity(if act_disabled { 0.45 } else { op })
                        .when(!act_disabled, |this| this.cursor_pointer())
                        .on_hover(move |hovered, window, cx| {
                            if act_disabled {
                                return;
                            }
                            int_hi.update(cx, |s, _| {
                                if *hovered {
                                    s.highlighted_menu_idx = Some(i);
                                } else if s.highlighted_menu_idx == Some(i) {
                                    s.highlighted_menu_idx = None;
                                }
                            });
                            window.refresh();
                        })
                        .on_click(move |_, window, cx| {
                            if act_disabled {
                                return;
                            }
                            int_sel.update(cx, |s, _| {
                                s.menu_open = false;
                                s.highlighted_menu_idx = None;
                            });
                            if let Some(cb) = &on_select {
                                cb(&(), window, cx);
                            }
                            window.refresh();
                        })
                        .when_some(act.icon, |this, icon| this.child(icon))
                        .child(act.label)
                });

                let menu_top = if vertical {
                    seg_h * (self.items.len() + 1) as f32 + px(8.0 + menu_y)
                } else {
                    self.size.height() + px(6.0 + menu_y)
                };

                menu_overlay = Some(
                    deferred(
                        div()
                            .id(ElementId::NamedChild(self.id.clone().into(), "menu".into()))
                            .test_support()
                            .track_focus(&menu_focus)
                            .role(Role::Menu)
                            .absolute()
                            .top(menu_top)
                            .when(vertical, |this| this.left_0())
                            .when(!vertical, |this| this.right_0())
                            .min_w(px(208.0))
                            .p(px(5.0))
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_raised)
                            .shadow(Shadows::floating(theme.mode))
                            .opacity(p)
                            .flex()
                            .flex_col()
                            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                match event.keystroke.key.as_str() {
                                    "escape" => {
                                        int_key.update(cx, |s, _| {
                                            s.menu_open = false;
                                            s.highlighted_menu_idx = None;
                                        });
                                        window.refresh();
                                    }
                                    "down" => {
                                        int_key.update(cx, |s, _| {
                                            let next = s
                                                .highlighted_menu_idx
                                                .map_or(0, |v| (v + 1) % items_key.len());
                                            s.highlighted_menu_idx = Some(next);
                                        });
                                        window.refresh();
                                    }
                                    "up" => {
                                        int_key.update(cx, |s, _| {
                                            let next = s
                                                .highlighted_menu_idx
                                                .map_or(items_key.len().saturating_sub(1), |v| {
                                                    (v + items_key.len() - 1) % items_key.len()
                                                });
                                            s.highlighted_menu_idx = Some(next);
                                        });
                                        window.refresh();
                                    }
                                    "enter" | "space" => {
                                        if let Some(idx) = int_key.read(cx).highlighted_menu_idx
                                            && let Some(act) = items_key.get(idx)
                                            && !act.disabled
                                        {
                                            int_key.update(cx, |s, _| {
                                                s.menu_open = false;
                                                s.highlighted_menu_idx = None;
                                            });
                                            if let Some(cb) = &act.on_select {
                                                cb(&(), window, cx);
                                            }
                                            window.refresh();
                                        }
                                    }
                                    _ => {}
                                }
                            })
                            .child(menu_probe)
                            .children(rows),
                    )
                    .with_priority(1),
                );
            }
        }

        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .relative()
            .self_start()
            .flex()
            .when(vertical, |this| this.flex_col())
            .when(!vertical, |this| this.flex_row())
            .items_stretch()
            .border_1()
            .border_color(group_border)
            .rounded(Radii::CONTROL)
            .bg(group_bg)
            .when(self.disabled, |this| this.opacity(0.52))
            .child(highlight_canvas)
            .children(segment_elements)
            .when_some(menu_overlay, |this, m| this.child(m))
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        Context, MouseButton, Render, Role, TestAppContext, div,
        test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    };

    use super::*;

    struct GroupHost {
        selected: Rc<Cell<usize>>,
        menu_selected: Rc<Cell<usize>>,
    }

    impl Render for GroupHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let selected = self.selected.clone();
            let menu_selected = self.menu_selected.clone();
            div().p(Spacing::S6).child(
                ButtonGroup::new("doc-actions", "Document actions")
                    .items([
                        ButtonGroupItem::new("edit", "Edit").on_select(cx.listener(
                            move |_, _, _, _| {
                                selected.set(selected.get() + 1);
                            },
                        )),
                        ButtonGroupItem::new("share", "Share"),
                    ])
                    .menu(ButtonGroupMenu::new(
                        "More actions",
                        [ButtonGroupMenuItem::new("delete", "Delete")
                            .destructive(true)
                            .on_select(cx.listener(move |_, _, _, _| {
                                menu_selected.set(menu_selected.get() + 1);
                            }))],
                    )),
            )
        }
    }

    #[gpui_kit::test]
    fn button_group_segments_and_menu_trigger_work(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let selected = Rc::new(Cell::new(0usize));
        let menu_selected = Rc::new(Cell::new(0usize));
        let (_view, cx) = cx.add_window_view(|_, _| GroupHost {
            selected: selected.clone(),
            menu_selected: menu_selected.clone(),
        });

        cx.update(|window, cx| {
            window.render_frame(cx);
            let edit = window.find_by_label("Edit");
            assert_eq!(edit.role(), Some(Role::Button));
            let pos = edit.bounds().center();
            window.pointer_down(pos, MouseButton::Left, cx);
            window.pointer_up(pos, MouseButton::Left, cx);
            assert_eq!(selected.get(), 1);

            let more = window.find_by_label("More actions");
            let mpos = more.bounds().center();
            window.pointer_down(mpos, MouseButton::Left, cx);
            window.pointer_up(mpos, MouseButton::Left, cx);
            window.render_frame(cx);

            let del = window.find_by_label("Delete");
            let dpos = del.bounds().center();
            window.pointer_down(dpos, MouseButton::Left, cx);
            window.pointer_up(dpos, MouseButton::Left, cx);
            assert_eq!(menu_selected.get(), 1);
        });
    }
}
