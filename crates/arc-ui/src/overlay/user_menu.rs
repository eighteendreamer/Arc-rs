//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/user-menu/user-menu.tsx` & `.module.css`
//!
//! P3 Component #6: `user-menu`
//!
//! - Account menu behind a user's avatar pill (`40px` tall, `32px` face with shape+colour
//!   [`PresenceDot`], optional name + rotating chevron).
//! - Presence dot morphs both colour and geometry so status never relies on colour alone:
//!   - `Available`: solid `success` circle
//!   - `Busy`: `danger` circle with a spring-animated horizontal bar (`58% × 22%`)
//!   - `Away`: `warning` circle with a spring-animated inner cutout (`46% × 46%`)
//! - Panel (`15.5rem = 248px` wide, `10px` radius, `4px` inset, `surface_raised`, `floating`
//!   shadow): identity header (`34px` face, name + optional plan badge, email), account
//!   destinations with shortcut hints, inline 3-way Status & Theme segmented switches (`28px`
//!   cells with a spring-gliding thumb; choosing inside keeps the menu open), and Sign out with
//!   rising text morph (`"Sign out"` -> `"Signing out"`) and rotating loader arc when `signing_out`
//!   is active.
//! - Keyboard: `ArrowDown` / `ArrowUp` / `Home` / `End` across stops, `ArrowLeft` / `ArrowRight`
//!   inside Status or Theme segmented rows, `Enter` / `Space` to activate, `Esc` to close.

use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

use arc_motion::{
    ArcPresence, ArcPresenceConfig, BlurFallback, CubicBezier, arc_spring, arc_spring_with_options,
    arc_transition, is_reduced_motion, motion_now, spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Spacing, Typography, oklab_mix};
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, ElementId, FocusHandle, Hsla, IntoElement,
    KeyDownEvent, MouseButton, MouseDownEvent, ObjectFit, ParentElement, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, Styled, TestSupportExt as _, Window,
    assets::IconName,
    base::{Button as BaseButton, StyledExt as _},
    bounds, canvas, deferred, div, img, point,
    prelude::*,
    px, quad, size,
};

use crate::data::avatar::initials_for;

/// Presence status with distinct colour AND shape (solid, barred, or hollow).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UserStatus {
    #[default]
    Available,
    Busy,
    Away,
}

impl UserStatus {
    pub const ALL: [UserStatus; 3] = [Self::Available, Self::Busy, Self::Away];

    pub const fn index(self) -> usize {
        match self {
            Self::Available => 0,
            Self::Busy => 1,
            Self::Away => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index % 3 {
            0 => Self::Available,
            1 => Self::Busy,
            _ => Self::Away,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Available => "Available",
            Self::Busy => "Busy",
            Self::Away => "Away",
        }
    }
}

/// Inline theme choice inside [`UserMenu`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThemePreference {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemePreference {
    pub const ALL: [ThemePreference; 3] = [Self::Light, Self::Dark, Self::System];

    pub const fn index(self) -> usize {
        match self {
            Self::Light => 0,
            Self::Dark => 1,
            Self::System => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index % 3 {
            0 => Self::Light,
            1 => Self::Dark,
            _ => Self::System,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }
}

/// Horizontal alignment of the menu panel relative to the trigger.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UserMenuAlign {
    Start,
    Center,
    #[default]
    End,
}

/// User profile shown in [`UserMenu`]'s trigger and header.
#[derive(Clone, Debug)]
pub struct UserMenuUser {
    pub name: SharedString,
    pub email: SharedString,
    pub plan: Option<SharedString>,
    pub avatar_src: Option<SharedString>,
}

impl UserMenuUser {
    pub fn new(name: impl Into<SharedString>, email: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            email: email.into(),
            plan: None,
            avatar_src: None,
        }
    }

    pub fn plan(mut self, plan: impl Into<SharedString>) -> Self {
        self.plan = Some(plan.into());
        self
    }

    pub fn avatar_src(mut self, src: impl Into<SharedString>) -> Self {
        self.avatar_src = Some(src.into());
        self
    }
}

type ActionCallback = Rc<dyn Fn(&(), &mut Window, &mut App)>;
type StatusCallback = Rc<dyn Fn(&UserStatus, &mut Window, &mut App)>;
type ThemeCallback = Rc<dyn Fn(&ThemePreference, &mut Window, &mut App)>;
type OpenCallback = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// One account destination row inside [`UserMenu`].
#[derive(Clone)]
pub struct UserMenuItem {
    pub label: SharedString,
    pub icon: Option<IconName>,
    pub keys: Vec<SharedString>,
    pub on_select: Option<ActionCallback>,
}

impl UserMenuItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            keys: Vec::new(),
            on_select: None,
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.keys = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_select(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// Panel width (`15.5rem = 248px`).
pub const PANEL_WIDTH: f32 = 248.0;
pub const ROW_STAGGER_DELAY_SECS: f64 = 0.03;
pub const ROW_STAGGER_STEP_SECS: f64 = 0.016;
pub const ROW_ENTER_SECS: f64 = 0.20;

/// `0..=1` entrance progress for row `order` at `elapsed` seconds after menu open.
pub fn row_stagger_progress(elapsed: f64, order: usize, reduced: bool) -> f32 {
    if reduced {
        return 1.0;
    }
    let delay = ROW_STAGGER_DELAY_SECS + (order as f64) * ROW_STAGGER_STEP_SECS;
    let t = ((elapsed - delay) / ROW_ENTER_SECS).clamp(0.0, 1.0) as f32;
    CubicBezier::new(0.16, 1.0, 0.3, 1.0).sample(t)
}

#[allow(clippy::too_many_arguments)]
fn paint_presence_dot(
    cx: f32,
    cy: f32,
    diameter: f32,
    ring_px: f32,
    status: UserStatus,
    hole_scale: f32,
    bar_scale: f32,
    surface_color: Hsla,
    dot_color: Hsla,
    window: &mut Window,
) {
    if ring_px > 0.0 {
        let outer = diameter + ring_px * 2.0;
        window.paint_quad(quad(
            bounds(
                point(px(cx - outer * 0.5), px(cy - outer * 0.5)),
                size(px(outer), px(outer)),
            ),
            Corners::all(px(outer)),
            surface_color,
            Edges::all(px(0.0)),
            Hsla::transparent_black(),
            BorderStyle::Solid,
        ));
    }
    window.paint_quad(quad(
        bounds(
            point(px(cx - diameter * 0.5), px(cy - diameter * 0.5)),
            size(px(diameter), px(diameter)),
        ),
        Corners::all(px(diameter)),
        dot_color,
        Edges::all(px(0.0)),
        Hsla::transparent_black(),
        BorderStyle::Solid,
    ));

    let hole = hole_scale.clamp(0.0, 1.0);
    if hole > 0.02 || status == UserStatus::Away {
        let h_sz = diameter * 0.46 * hole;
        if h_sz > 0.5 {
            window.paint_quad(quad(
                bounds(
                    point(px(cx - h_sz * 0.5), px(cy - h_sz * 0.5)),
                    size(px(h_sz), px(h_sz)),
                ),
                Corners::all(px(h_sz)),
                surface_color,
                Edges::all(px(0.0)),
                Hsla::transparent_black(),
                BorderStyle::Solid,
            ));
        }
    }

    let bar = bar_scale.clamp(0.0, 1.0);
    if bar > 0.02 {
        let bw = diameter * 0.58 * bar;
        let bh = (diameter * 0.22).max(1.5);
        window.paint_quad(quad(
            bounds(
                point(px(cx - bw * 0.5), px(cy - bh * 0.5)),
                size(px(bw), px(bh)),
            ),
            Corners::all(px(1.0)),
            surface_color,
            Edges::all(px(0.0)),
            Hsla::transparent_black(),
            BorderStyle::Solid,
        ));
    }
}

fn paint_rotated_chevron(cx: f32, cy: f32, angle_deg: f32, color: Hsla, window: &mut Window) {
    let rad = angle_deg.to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let pts = [(-3.8_f32, -1.9_f32), (0.0, 1.9), (3.8, -1.9)];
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

fn paint_theme_glyph(pref: ThemePreference, cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    match pref {
        ThemePreference::Light => {
            // Sun: inner disk + 4 rays.
            window.paint_quad(quad(
                bounds(point(px(cx - 2.6), px(cy - 2.6)), size(px(5.2), px(5.2))),
                Corners::all(px(5.2)),
                color,
                Edges::all(px(0.0)),
                Hsla::transparent_black(),
                BorderStyle::Solid,
            ));
            for (dx, dy) in [(0.0_f32, -5.0_f32), (0.0, 5.0), (-5.0, 0.0), (5.0, 0.0)] {
                let mut b = PathBuilder::stroke(px(1.4));
                b.move_to(point(px(cx + dx * 0.72), px(cy + dy * 0.72)));
                b.line_to(point(px(cx + dx), px(cy + dy)));
                if let Ok(path) = b.build() {
                    window.paint_path(path, color);
                }
            }
        }
        ThemePreference::Dark => {
            // Crescent arc.
            let mut b = PathBuilder::stroke(px(1.6));
            let pts = [
                (cx + 2.2, cy - 4.2),
                (cx - 1.8, cy - 3.2),
                (cx - 3.8, cy),
                (cx - 1.8, cy + 3.2),
                (cx + 2.2, cy + 4.2),
            ];
            for (i, (x, y)) in pts.iter().enumerate() {
                if i == 0 {
                    b.move_to(point(px(*x), px(*y)));
                } else {
                    b.line_to(point(px(*x), px(*y)));
                }
            }
            if let Ok(path) = b.build() {
                window.paint_path(path, color);
            }
        }
        ThemePreference::System => {
            // Monitor rectangle + stand.
            window.paint_quad(quad(
                bounds(point(px(cx - 5.0), px(cy - 4.2)), size(px(10.0), px(6.8))),
                Corners::all(px(1.6)),
                Hsla::transparent_black(),
                Edges::all(px(1.4)),
                color,
                BorderStyle::Solid,
            ));
            let mut b = PathBuilder::stroke(px(1.4));
            b.move_to(point(px(cx - 2.6), px(cy + 4.4)));
            b.line_to(point(px(cx + 2.6), px(cy + 4.4)));
            if let Ok(path) = b.build() {
                window.paint_path(path, color);
            }
        }
    }
}

fn paint_sign_out_icon(
    signing_out: bool,
    phase_rad: f32,
    cx: f32,
    cy: f32,
    color: Hsla,
    window: &mut Window,
) {
    if signing_out {
        let mut b = PathBuilder::stroke(px(1.75));
        let steps = 14;
        let span = std::f32::consts::PI * 1.45;
        let r = 5.2_f32;
        for i in 0..=steps {
            let a = phase_rad + (i as f32 / steps as f32) * span;
            let p = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
            if i == 0 {
                b.move_to(p);
            } else {
                b.line_to(p);
            }
        }
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    } else {
        // Door bracket + right arrow.
        let mut bracket = PathBuilder::stroke(px(1.6));
        bracket.move_to(point(px(cx - 1.0), px(cy - 4.8)));
        bracket.line_to(point(px(cx - 5.0), px(cy - 4.8)));
        bracket.line_to(point(px(cx - 5.0), px(cy + 4.8)));
        bracket.line_to(point(px(cx - 1.0), px(cy + 4.8)));
        if let Ok(path) = bracket.build() {
            window.paint_path(path, color);
        }
        let mut arrow = PathBuilder::stroke(px(1.6));
        arrow.move_to(point(px(cx - 2.0), px(cy)));
        arrow.line_to(point(px(cx + 5.0), px(cy)));
        arrow.move_to(point(px(cx + 2.4), px(cy - 2.6)));
        arrow.line_to(point(px(cx + 5.0), px(cy)));
        arrow.line_to(point(px(cx + 2.4), px(cy + 2.6)));
        if let Ok(path) = arrow.build() {
            window.paint_path(path, color);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MenuStop {
    Item(usize),
    StatusGroup,
    ThemeGroup,
    SignOut,
}

#[derive(Clone)]
struct UserMenuInternal {
    open: bool,
    opened_at_secs: f64,
    status: UserStatus,
    theme: ThemePreference,
    active_stop: Option<MenuStop>,
    pointer_mode: bool,
    last_highlight_rect: Option<(f32, f32)>,
    trigger_hovered: bool,
    trigger_pressed: bool,
    last_signing_out: bool,
    sign_out_changed_at: f64,
    trigger_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    panel_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    item_offsets: Rc<RefCell<HashMap<usize, (f32, f32)>>>,
    sign_out_offset: Rc<RefCell<Option<(f32, f32)>>>,
    focus_handle: FocusHandle,
}

impl UserMenuInternal {
    fn new(
        default_open: bool,
        default_status: UserStatus,
        default_theme: ThemePreference,
        now: f64,
        focus_handle: FocusHandle,
    ) -> Self {
        Self {
            open: default_open,
            opened_at_secs: now - 10.0,
            status: default_status,
            theme: default_theme,
            active_stop: None,
            pointer_mode: false,
            last_highlight_rect: None,
            trigger_hovered: false,
            trigger_pressed: false,
            last_signing_out: false,
            sign_out_changed_at: now - 10.0,
            trigger_bounds: Rc::new(RefCell::new(None)),
            panel_bounds: Rc::new(RefCell::new(None)),
            item_offsets: Rc::new(RefCell::new(HashMap::new())),
            sign_out_offset: Rc::new(RefCell::new(None)),
            focus_handle,
        }
    }
}

/// Arc `UserMenu` — top-bar avatar trigger with morphing presence dot, identity header, account
/// items, inline status/theme segmented switches, and sign-out progress state.
#[derive(IntoElement)]
pub struct UserMenu {
    id: ElementId,
    user: UserMenuUser,
    status: Option<UserStatus>,
    default_status: UserStatus,
    show_status: bool,
    on_status_change: Option<StatusCallback>,
    theme_pref: Option<ThemePreference>,
    default_theme: ThemePreference,
    show_theme: bool,
    on_theme_change: Option<ThemeCallback>,
    items: Vec<UserMenuItem>,
    sign_out_keys: Vec<SharedString>,
    signing_out: bool,
    on_sign_out: Option<ActionCallback>,
    align: UserMenuAlign,
    show_name: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenCallback>,
}

impl UserMenu {
    pub fn new(id: impl Into<ElementId>, user: UserMenuUser) -> Self {
        Self {
            id: id.into(),
            user,
            status: None,
            default_status: UserStatus::Available,
            show_status: false,
            on_status_change: None,
            theme_pref: None,
            default_theme: ThemePreference::System,
            show_theme: true,
            on_theme_change: None,
            items: Vec::new(),
            sign_out_keys: Vec::new(),
            signing_out: false,
            on_sign_out: None,
            align: UserMenuAlign::End,
            show_name: false,
            open: None,
            default_open: false,
            on_open_change: None,
        }
    }

    pub fn status(mut self, status: UserStatus) -> Self {
        self.status = Some(status);
        self.show_status = true;
        self
    }

    pub fn default_status(mut self, status: UserStatus) -> Self {
        self.default_status = status;
        self.show_status = true;
        self
    }

    pub fn on_status_change(
        mut self,
        handler: impl Fn(&UserStatus, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_status_change = Some(Rc::new(handler));
        self.show_status = true;
        self
    }

    pub fn theme_preference(mut self, pref: ThemePreference) -> Self {
        self.theme_pref = Some(pref);
        self
    }

    pub fn default_theme(mut self, pref: ThemePreference) -> Self {
        self.default_theme = pref;
        self
    }

    pub fn show_theme(mut self, show: bool) -> Self {
        self.show_theme = show;
        self
    }

    pub fn on_theme_change(
        mut self,
        handler: impl Fn(&ThemePreference, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_theme_change = Some(Rc::new(handler));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = UserMenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn sign_out_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.sign_out_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Keeps the menu open with a spinner and `"Signing out"` rising label while `true`.
    pub fn signing_out(mut self, signing_out: bool) -> Self {
        self.signing_out = signing_out;
        self
    }

    pub fn on_sign_out(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_sign_out = Some(Rc::new(handler));
        self
    }

    pub fn align(mut self, align: UserMenuAlign) -> Self {
        self.align = align;
        self
    }

    pub fn show_name(mut self, show_name: bool) -> Self {
        self.show_name = show_name;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

fn build_stops(item_count: usize, show_status: bool, show_theme: bool) -> Vec<MenuStop> {
    let mut stops = Vec::with_capacity(item_count + 3);
    for i in 0..item_count {
        stops.push(MenuStop::Item(i));
    }
    if show_status {
        stops.push(MenuStop::StatusGroup);
    }
    if show_theme {
        stops.push(MenuStop::ThemeGroup);
    }
    stops.push(MenuStop::SignOut);
    stops
}

impl RenderOnce for UserMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-user-menu-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            UserMenuInternal::new(
                self.default_open,
                self.default_status,
                self.default_theme,
                now,
                cx.focus_handle(),
            )
        });

        {
            let prev_so = internal.read(cx).last_signing_out;
            if prev_so != self.signing_out {
                internal.update(cx, |s, _| {
                    s.last_signing_out = self.signing_out;
                    s.sign_out_changed_at = now;
                });
            }
        }

        let snap = internal.read(cx).clone();
        let is_open = self.open.unwrap_or(snap.open);
        let current_status = self.status.unwrap_or(snap.status);
        let current_theme = self.theme_pref.unwrap_or(snap.theme);

        // Presence dot geometry springs (`hole` for Away, `bar` for Busy).
        let hole_target = if current_status == UserStatus::Away {
            1.0
        } else {
            0.0
        };
        let bar_target = if current_status == UserStatus::Busy {
            1.0
        } else {
            0.0
        };
        let (hole_scale, bar_scale) = if reduced {
            (hole_target, bar_target)
        } else {
            (
                arc_spring(
                    (self.id.clone(), "dot-hole"),
                    hole_target,
                    motion.spring.snappy,
                    window,
                    cx,
                ),
                arc_spring(
                    (self.id.clone(), "dot-bar"),
                    bar_target,
                    motion.spring.snappy,
                    window,
                    cx,
                ),
            )
        };
        let status_color = match current_status {
            UserStatus::Available => colors.success,
            UserStatus::Busy => colors.danger,
            UserStatus::Away => colors.warning,
        };

        // Chevron rotation `0 -> 180`.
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

        let menu_presence = ArcPresence::new((self.id.clone(), "panel-presence"), is_open)
            .animate_initial(false)
            .config(ArcPresenceConfig {
                enter_duration: motion.duration.fast,
                exit_duration: motion.duration.instant,
                enter_ease: motion.ease.enter,
                exit_ease: motion.ease.standard,
                fade_on_reduced_motion: true,
            })
            .sample(window, cx);

        let trigger_bg = if snap.trigger_pressed {
            oklab_mix(colors.surface_muted, colors.foreground, 0.08)
        } else if is_open || snap.trigger_hovered {
            colors.surface_muted
        } else {
            Hsla::transparent_black()
        };
        let trigger_ring_surface = if snap.trigger_pressed {
            oklab_mix(colors.surface_muted, colors.foreground, 0.08)
        } else if is_open || snap.trigger_hovered {
            colors.surface_muted
        } else {
            colors.surface
        };

        let trigger_bounds_ref = snap.trigger_bounds.clone();
        let trigger_bounds_out = snap.trigger_bounds.clone();
        let panel_bounds_out = snap.panel_bounds.clone();
        let internal_outside = internal.clone();
        let on_open_outside = self.on_open_change.clone();
        let trigger_probe = canvas(
            move |rect, _, _| {
                *trigger_bounds_ref.borrow_mut() = Some(rect);
            },
            move |_, _, window, _| {
                if is_open {
                    let t_ref = trigger_bounds_out.clone();
                    let p_ref = panel_bounds_out.clone();
                    let st = internal_outside.clone();
                    let cb = on_open_outside.clone();
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        let in_trigger =
                            t_ref.borrow().is_some_and(|b| b.contains(&event.position));
                        let in_panel = p_ref.borrow().is_some_and(|b| b.contains(&event.position));
                        if !in_trigger && !in_panel {
                            st.update(cx, |s, _| {
                                s.open = false;
                                s.active_stop = None;
                                s.last_highlight_rect = None;
                            });
                            if let Some(h) = &cb {
                                h(&false, window, cx);
                            }
                            window.refresh();
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0();

        let initials = initials_for(&self.user.name);
        let show_status = self.show_status;

        // Build 32px trigger avatar face.
        let trigger_face = div()
            .relative()
            .flex_none()
            .w(px(32.0))
            .h(px(32.0))
            .rounded(Radii::PILL)
            .border_1()
            .border_color(oklab_mix(
                Hsla::transparent_black(),
                colors.foreground,
                0.09,
            ))
            .bg(colors.surface_muted)
            .text_color(colors.text_secondary)
            .text_size(px(11.5))
            .font_medium()
            .flex()
            .items_center()
            .justify_center()
            .child(if let Some(src) = self.user.avatar_src.clone() {
                div()
                    .size_full()
                    .rounded(Radii::PILL)
                    .overflow_hidden()
                    .child(
                        img(src)
                            .size_full()
                            .rounded(Radii::PILL)
                            .object_fit(ObjectFit::Cover),
                    )
                    .into_any_element()
            } else {
                div().child(initials.clone()).into_any_element()
            })
            .when(show_status, |this| {
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |rect, _, window, _| {
                            let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                            let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                            paint_presence_dot(
                                cx,
                                cy,
                                11.0,
                                2.0,
                                current_status,
                                hole_scale,
                                bar_scale,
                                trigger_ring_surface,
                                status_color,
                                window,
                            );
                        },
                    )
                    .absolute()
                    .right(px(-1.0))
                    .bottom(px(-1.0))
                    .size(px(13.0)),
                )
            });

        let a11y_label = if show_status {
            SharedString::from(format!(
                "Account menu, {}, {}",
                self.user.name,
                current_status.label()
            ))
        } else {
            SharedString::from(format!("Account menu, {}", self.user.name))
        };

        let trigger_id = ElementId::NamedChild(self.id.clone().into(), "trigger".into());
        let int_hover = internal.clone();
        let int_down = internal.clone();
        let int_up = internal.clone();
        let int_out = internal.clone();
        let int_click = internal.clone();
        let on_open_click = self.on_open_change.clone();
        let focus_for_open = snap.focus_handle.clone();
        let chevron_fg = if snap.trigger_hovered || is_open {
            colors.foreground
        } else {
            colors.text_muted
        };

        let trigger_btn = BaseButton::new(trigger_id)
            .selected(is_open)
            .accessibility_label(a11y_label)
            .on_click(move |_, window, cx| {
                let t_now = motion_now(cx);
                let next = !is_open;
                int_click.update(cx, |s, _| {
                    s.open = next;
                    if next {
                        s.opened_at_secs = t_now;
                        s.active_stop = None;
                        s.last_highlight_rect = None;
                    }
                });
                if next {
                    window.focus(&focus_for_open, cx);
                }
                if let Some(cb) = &on_open_click {
                    cb(&next, window, cx);
                }
                window.refresh();
            })
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap(Spacing::S2)
            .h(px(40.0))
            .pl(px(4.0))
            .pr(if self.show_name { px(10.0) } else { px(4.0) })
            .rounded(Radii::PILL)
            .bg(trigger_bg)
            .text_color(colors.foreground)
            .text_size(Typography::TEXT_SM)
            .cursor_pointer()
            .on_hover(move |hovered, window, cx| {
                int_hover.update(cx, |s, _| {
                    s.trigger_hovered = *hovered;
                    if !*hovered {
                        s.trigger_pressed = false;
                    }
                });
                window.refresh();
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                int_down.update(cx, |s, _| s.trigger_pressed = true);
                window.refresh();
            })
            .on_mouse_up(MouseButton::Left, move |_, window, cx| {
                int_up.update(cx, |s, _| s.trigger_pressed = false);
                window.refresh();
            })
            .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                int_out.update(cx, |s, _| s.trigger_pressed = false);
                window.refresh();
            })
            .child(trigger_probe)
            .child(trigger_face)
            .when(self.show_name, |this| {
                this.child(
                    div()
                        .max_w(px(176.0))
                        .font_medium()
                        .truncate()
                        .child(self.user.name.clone()),
                )
                .child(
                    canvas(
                        |_, _, _| {},
                        move |rect, _, window, _| {
                            let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                            let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                            paint_rotated_chevron(cx, cy, chevron_deg, chevron_fg, window);
                        },
                    )
                    .size(px(16.0)),
                )
            });

        // Floating panel.
        let panel_el = if menu_presence.should_render() {
            let p = menu_presence.progress.clamp(0.0, 1.0);
            let panel_y = if reduced { 0.0 } else { -4.0 * (1.0 - p) };
            let elapsed = (now - snap.opened_at_secs).max(0.0);
            let menu_line = oklab_mix(Hsla::transparent_black(), colors.foreground, 0.09);

            // Header row (order 0): 34px face + name + plan badge + email.
            let h_p = row_stagger_progress(elapsed, 0, reduced);
            if h_p < 0.999 && is_open {
                window.request_animation_frame();
            }
            let panel_surface = colors.surface_raised;
            let header_face = div()
                .relative()
                .flex_none()
                .w(px(34.0))
                .h(px(34.0))
                .rounded(Radii::PILL)
                .border_1()
                .border_color(menu_line)
                .bg(colors.surface_muted)
                .text_color(colors.text_secondary)
                .text_size(px(12.2))
                .font_medium()
                .flex()
                .items_center()
                .justify_center()
                .child(if let Some(src) = self.user.avatar_src.clone() {
                    div()
                        .size_full()
                        .rounded(Radii::PILL)
                        .overflow_hidden()
                        .child(
                            img(src)
                                .size_full()
                                .rounded(Radii::PILL)
                                .object_fit(ObjectFit::Cover),
                        )
                        .into_any_element()
                } else {
                    div().child(initials).into_any_element()
                })
                .when(show_status, |this| {
                    this.child(
                        canvas(
                            |_, _, _| {},
                            move |rect, _, window, _| {
                                let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                                let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                                paint_presence_dot(
                                    cx,
                                    cy,
                                    10.0,
                                    2.0,
                                    current_status,
                                    hole_scale,
                                    bar_scale,
                                    panel_surface,
                                    status_color,
                                    window,
                                );
                            },
                        )
                        .absolute()
                        .right(px(-1.0))
                        .bottom(px(-1.0))
                        .size(px(12.0)),
                    )
                });

            let header = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .p(px(8.0))
                .opacity(if is_open { h_p } else { 1.0 })
                .mt(px(if is_open && !reduced {
                    3.0 * (1.0 - h_p)
                } else {
                    0.0
                }))
                .child(header_face)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .flex_1()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .min_w_0()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_medium()
                                        .text_color(colors.foreground)
                                        .truncate()
                                        .child(self.user.name.clone()),
                                )
                                .when_some(self.user.plan.clone(), |this, plan| {
                                    this.child(
                                        div()
                                            .h(px(17.0))
                                            .px(px(5.0))
                                            .rounded(px(4.0))
                                            .border_1()
                                            .border_color(menu_line)
                                            .bg(oklab_mix(
                                                Hsla::transparent_black(),
                                                colors.foreground,
                                                0.04,
                                            ))
                                            .text_size(px(11.0))
                                            .font_medium()
                                            .text_color(colors.text_secondary)
                                            .flex()
                                            .items_center()
                                            .child(plan),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(colors.text_muted)
                                .truncate()
                                .child(self.user.email.clone()),
                        ),
                );

            // Resolve highlight geometry (only for Item(i) or SignOut; segmented groups release highlight).
            let active_geom = match snap.active_stop {
                Some(MenuStop::Item(idx)) => snap.item_offsets.borrow().get(&idx).copied(),
                Some(MenuStop::SignOut) => *snap.sign_out_offset.borrow(),
                _ => None,
            }
            .or(snap.last_highlight_rect);

            let show_hi = matches!(
                snap.active_stop,
                Some(MenuStop::Item(_) | MenuStop::SignOut)
            ) && active_geom.is_some();
            let hi_op = arc_transition(
                (self.id.clone(), "hi-op"),
                if show_hi { 1.0 } else { 0.0 },
                if reduced {
                    Duration::ZERO
                } else {
                    motion.duration.instant
                },
                motion.ease.standard,
                window,
                cx,
            );
            let (target_top, target_h) = active_geom.unwrap_or((0.0, 32.0));
            let (pill_top, pill_h) = if reduced || !snap.pointer_mode {
                let _ = arc_spring_with_options(
                    (self.id.clone(), "hi-top"),
                    target_top,
                    SpringOptions::new(motion.spring.snappy),
                    window,
                    cx,
                );
                let _ = arc_spring_with_options(
                    (self.id.clone(), "hi-h"),
                    target_h,
                    SpringOptions::new(motion.spring.snappy),
                    window,
                    cx,
                );
                (target_top, target_h)
            } else {
                (
                    arc_spring(
                        (self.id.clone(), "hi-top"),
                        target_top,
                        motion.spring.snappy,
                        window,
                        cx,
                    ),
                    arc_spring(
                        (self.id.clone(), "hi-h"),
                        target_h,
                        motion.spring.snappy,
                        window,
                        cx,
                    ),
                )
            };

            let highlight_pill = div()
                .absolute()
                .left(px(4.0))
                .right(px(4.0))
                .top(px(pill_top))
                .h(px(pill_h))
                .rounded(px(6.0))
                .bg(oklab_mix(
                    Hsla::transparent_black(),
                    colors.foreground,
                    0.06,
                ))
                .opacity(hi_op.clamp(0.0, 1.0));

            let make_separator = || {
                div()
                    .h(px(1.0))
                    .my(px(4.0))
                    .mx(px(-4.0))
                    .bg(menu_line)
                    .into_any_element()
            };

            let mut list_children = Vec::new();
            let mut order_counter = 1usize;

            // Destination items.
            let item_count = self.items.len();
            let items_for_key = self.items.clone();
            if !self.items.is_empty() {
                list_children.push(make_separator());
                for (idx, item) in self.items.into_iter().enumerate() {
                    let row_order = order_counter;
                    order_counter += 1;
                    let rp = row_stagger_progress(elapsed, row_order, reduced);
                    if rp < 0.999 && is_open {
                        window.request_animation_frame();
                    }

                    let offsets_ref = snap.item_offsets.clone();
                    let panel_b_ref = snap.panel_bounds.clone();
                    let int_rect = internal.clone();
                    let is_curr = snap.active_stop == Some(MenuStop::Item(idx));
                    let item_probe = canvas(
                        move |rect, _, cx| {
                            if let Some(pb) = *panel_b_ref.borrow() {
                                let rtop = f32::from(rect.origin.y - pb.origin.y);
                                let h = f32::from(rect.size.height);
                                offsets_ref.borrow_mut().insert(idx, (rtop, h));
                                if is_curr {
                                    int_rect.update(cx, |s, _| {
                                        s.last_highlight_rect = Some((rtop, h));
                                    });
                                }
                            }
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0();

                    let int_hi = internal.clone();
                    let int_sel = internal.clone();
                    let offsets_hover = snap.item_offsets.clone();
                    let on_select = item.on_select.clone();
                    let on_open_sel = self.on_open_change.clone();
                    let item_id = ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from(format!("dest-{idx}")),
                    );
                    let icon_fg = if is_curr {
                        colors.foreground
                    } else {
                        colors.text_secondary
                    };

                    list_children.push(
                        div()
                            .id(item_id)
                            .test_support()
                            .role(Role::MenuItem)
                            .aria_label(item.label.clone())
                            .relative()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .h(px(32.0))
                            .px(px(8.0))
                            .rounded(px(6.0))
                            .text_size(px(13.0))
                            .text_color(colors.foreground)
                            .opacity(if is_open { rp } else { 1.0 })
                            .mt(px(if is_open && !reduced {
                                3.0 * (1.0 - rp)
                            } else {
                                0.0
                            }))
                            .cursor_pointer()
                            .on_hover(move |hovered, window, cx| {
                                let geom = offsets_hover.borrow().get(&idx).copied();
                                int_hi.update(cx, |s, _| {
                                    s.pointer_mode = true;
                                    if *hovered {
                                        s.active_stop = Some(MenuStop::Item(idx));
                                        if let Some(g) = geom {
                                            s.last_highlight_rect = Some(g);
                                        }
                                    } else if s.active_stop == Some(MenuStop::Item(idx)) {
                                        s.active_stop = None;
                                    }
                                });
                                window.refresh();
                            })
                            .on_click(move |_, window, cx| {
                                int_sel.update(cx, |s, _| {
                                    s.open = false;
                                    s.active_stop = None;
                                });
                                if let Some(cb) = &on_open_sel {
                                    cb(&false, window, cx);
                                }
                                if let Some(cb) = &on_select {
                                    cb(&(), window, cx);
                                }
                                window.refresh();
                            })
                            .child(item_probe)
                            .when_some(item.icon, |this, icon| {
                                this.child(
                                    div()
                                        .w(px(16.0))
                                        .flex_none()
                                        .text_color(icon_fg)
                                        .child(icon),
                                )
                            })
                            .child(div().flex_1().min_w_0().truncate().child(item.label))
                            .when(!item.keys.is_empty(), |this| {
                                this.child(
                                    div()
                                        .flex_none()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(2.0))
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_muted)
                                        .opacity(0.8)
                                        .children(item.keys.into_iter().map(|k| div().child(k))),
                                )
                            })
                            .into_any_element(),
                    );
                }
            }

            // Inline Status and Theme segmented switches.
            let thumb_bg = if theme.mode.is_dark() {
                oklab_mix(colors.surface_raised, colors.foreground, 0.20)
            } else {
                colors.surface_raised
            };
            let track_bg = oklab_mix(Hsla::transparent_black(), colors.foreground, 0.05);

            if show_status || self.show_theme {
                list_children.push(make_separator());
            }

            if show_status {
                let row_order = order_counter;
                order_counter += 1;
                let rp = row_stagger_progress(elapsed, row_order, reduced);
                if rp < 0.999 && is_open {
                    window.request_animation_frame();
                }

                let status_thumb_x = if reduced {
                    current_status.index() as f32 * 28.0
                } else {
                    arc_spring(
                        (self.id.clone(), "status-thumb-x"),
                        current_status.index() as f32 * 28.0,
                        motion.spring.snappy,
                        window,
                        cx,
                    )
                };

                let int_group_hover = internal.clone();
                let status_buttons = UserStatus::ALL.into_iter().map(|opt| {
                    let checked = opt == current_status;
                    let int_choose = internal.clone();
                    let on_sc = self.on_status_change.clone();
                    let seg_id = ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from(format!("status-{}", opt.label())),
                    );
                    let opt_color = match opt {
                        UserStatus::Available => colors.success,
                        UserStatus::Busy => colors.danger,
                        UserStatus::Away => colors.warning,
                    };
                    let (opt_hole, opt_bar) = match opt {
                        UserStatus::Available => (0.0, 0.0),
                        UserStatus::Busy => (0.0, 1.0),
                        UserStatus::Away => (1.0, 0.0),
                    };

                    div()
                        .id(seg_id)
                        .test_support()
                        .role(Role::MenuItemRadio)
                        .aria_label(opt.label())
                        .w(px(28.0))
                        .h(px(22.0))
                        .rounded(px(5.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(move |_, window, cx| {
                            // Status choices keep the menu open!
                            int_choose.update(cx, |s, _| {
                                s.status = opt;
                                s.active_stop = Some(MenuStop::StatusGroup);
                            });
                            if let Some(cb) = &on_sc {
                                cb(&opt, window, cx);
                            }
                            window.refresh();
                        })
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |rect, _, window, _| {
                                    let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                                    let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                                    paint_presence_dot(
                                        cx,
                                        cy,
                                        9.0,
                                        0.0,
                                        opt,
                                        opt_hole,
                                        opt_bar,
                                        if checked { thumb_bg } else { panel_surface },
                                        opt_color,
                                        window,
                                    );
                                },
                            )
                            .size(px(10.0)),
                        )
                });

                list_children.push(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            "row-status".into(),
                        ))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .h(px(36.0))
                        .pl(px(8.0))
                        .pr(px(4.0))
                        .opacity(if is_open { rp } else { 1.0 })
                        .mt(px(if is_open && !reduced {
                            3.0 * (1.0 - rp)
                        } else {
                            0.0
                        }))
                        .on_hover(move |hovered, window, cx| {
                            if *hovered {
                                // Hovering an inline switch releases the row highlight pill.
                                int_group_hover.update(cx, |s, _| {
                                    s.active_stop = Some(MenuStop::StatusGroup);
                                    s.last_highlight_rect = None;
                                });
                                window.refresh();
                            }
                        })
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |rect, _, window, _| {
                                    let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                                    let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                                    paint_presence_dot(
                                        cx,
                                        cy,
                                        10.0,
                                        0.0,
                                        current_status,
                                        hole_scale,
                                        bar_scale,
                                        panel_surface,
                                        status_color,
                                        window,
                                    );
                                },
                            )
                            .size(px(16.0)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(13.0))
                                .text_color(colors.foreground)
                                .child("Status"),
                        )
                        .child(
                            div()
                                .relative()
                                .h(px(26.0))
                                .p(px(2.0))
                                .rounded(px(7.0))
                                .bg(track_bg)
                                .flex()
                                .flex_row()
                                .items_center()
                                .child(
                                    div()
                                        .absolute()
                                        .top(px(2.0))
                                        .bottom(px(2.0))
                                        .left(px(2.0 + status_thumb_x))
                                        .w(px(28.0))
                                        .rounded(px(5.0))
                                        .border_1()
                                        .border_color(menu_line)
                                        .bg(thumb_bg),
                                )
                                .children(status_buttons),
                        )
                        .into_any_element(),
                );
            }

            if self.show_theme {
                let row_order = order_counter;
                order_counter += 1;
                let rp = row_stagger_progress(elapsed, row_order, reduced);
                if rp < 0.999 && is_open {
                    window.request_animation_frame();
                }

                let theme_thumb_x = if reduced {
                    current_theme.index() as f32 * 28.0
                } else {
                    arc_spring(
                        (self.id.clone(), "theme-thumb-x"),
                        current_theme.index() as f32 * 28.0,
                        motion.spring.snappy,
                        window,
                        cx,
                    )
                };

                let int_group_hover = internal.clone();
                let theme_buttons = ThemePreference::ALL.into_iter().map(|opt| {
                    let checked = opt == current_theme;
                    let int_choose = internal.clone();
                    let on_tc = self.on_theme_change.clone();
                    let seg_id = ElementId::NamedChild(
                        self.id.clone().into(),
                        SharedString::from(format!("theme-{}", opt.label())),
                    );
                    let glyph_fg = if checked {
                        colors.foreground
                    } else {
                        colors.text_muted
                    };

                    div()
                        .id(seg_id)
                        .test_support()
                        .role(Role::MenuItemRadio)
                        .aria_label(opt.label())
                        .w(px(28.0))
                        .h(px(22.0))
                        .rounded(px(5.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_click(move |_, window, cx| {
                            // Theme choices also keep the menu open!
                            int_choose.update(cx, |s, _| {
                                s.theme = opt;
                                s.active_stop = Some(MenuStop::ThemeGroup);
                            });
                            if let Some(cb) = &on_tc {
                                cb(&opt, window, cx);
                            }
                            window.refresh();
                        })
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |rect, _, window, _| {
                                    let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                                    let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                                    paint_theme_glyph(opt, cx, cy, glyph_fg, window);
                                },
                            )
                            .size(px(14.0)),
                        )
                });

                let lead_color = colors.text_secondary;
                list_children.push(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            "row-theme".into(),
                        ))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .h(px(36.0))
                        .pl(px(8.0))
                        .pr(px(4.0))
                        .opacity(if is_open { rp } else { 1.0 })
                        .mt(px(if is_open && !reduced {
                            3.0 * (1.0 - rp)
                        } else {
                            0.0
                        }))
                        .on_hover(move |hovered, window, cx| {
                            if *hovered {
                                int_group_hover.update(cx, |s, _| {
                                    s.active_stop = Some(MenuStop::ThemeGroup);
                                    s.last_highlight_rect = None;
                                });
                                window.refresh();
                            }
                        })
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |rect, _, window, _| {
                                    let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                                    let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                                    paint_theme_glyph(
                                        ThemePreference::Light,
                                        cx,
                                        cy,
                                        lead_color,
                                        window,
                                    );
                                },
                            )
                            .size(px(16.0)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(13.0))
                                .text_color(colors.foreground)
                                .child("Theme"),
                        )
                        .child(
                            div()
                                .relative()
                                .h(px(26.0))
                                .p(px(2.0))
                                .rounded(px(7.0))
                                .bg(track_bg)
                                .flex()
                                .flex_row()
                                .items_center()
                                .child(
                                    div()
                                        .absolute()
                                        .top(px(2.0))
                                        .bottom(px(2.0))
                                        .left(px(2.0 + theme_thumb_x))
                                        .w(px(28.0))
                                        .rounded(px(5.0))
                                        .border_1()
                                        .border_color(menu_line)
                                        .bg(thumb_bg),
                                )
                                .children(theme_buttons),
                        )
                        .into_any_element(),
                );
            }

            // Sign out row (with Rise text morph & rotating loader arc when signing_out).
            list_children.push(make_separator());
            {
                let row_order = order_counter;
                let rp = row_stagger_progress(elapsed, row_order, reduced);
                if (rp < 0.999 && is_open) || self.signing_out {
                    window.request_animation_frame();
                }

                // Rise animation when switching between "Sign out" and "Signing out".
                let so_elapsed = (now - snap.sign_out_changed_at).max(0.0);
                let so_dur = motion.duration.standard.as_secs_f64();
                let (so_op, so_dy) = if !reduced && so_elapsed < so_dur {
                    window.request_animation_frame();
                    let t = (so_elapsed / so_dur).clamp(0.0, 1.0) as f32;
                    let e = CubicBezier::from_spec(motion.ease.enter).sample(t);
                    let blur = BlurFallback::evaluate(
                        px((1.0 - e) * f32::from(motion.blur.subtle)),
                        reduced,
                    );
                    (
                        (e * blur.opacity_multiplier).clamp(0.0, 1.0),
                        4.0 * (1.0 - e),
                    )
                } else {
                    (1.0, 0.0)
                };

                let so_ref = snap.sign_out_offset.clone();
                let panel_b_ref = snap.panel_bounds.clone();
                let int_rect = internal.clone();
                let is_curr_so = snap.active_stop == Some(MenuStop::SignOut);
                let so_probe = canvas(
                    move |rect, _, cx| {
                        if let Some(pb) = *panel_b_ref.borrow() {
                            let rtop = f32::from(rect.origin.y - pb.origin.y);
                            let h = f32::from(rect.size.height);
                            *so_ref.borrow_mut() = Some((rtop, h));
                            if is_curr_so {
                                int_rect.update(cx, |s, _| {
                                    s.last_highlight_rect = Some((rtop, h));
                                });
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0();

                let int_hi = internal.clone();
                let int_click_so = internal.clone();
                let so_offset_hover = snap.sign_out_offset.clone();
                let on_sign_out = self.on_sign_out.clone();
                let on_open_so = self.on_open_change.clone();
                let signing_out = self.signing_out;
                let spin_period = if reduced { 2.4 } else { 0.8 };
                let phase_rad = ((now % spin_period) / spin_period) as f32 * std::f32::consts::TAU;
                let so_icon_fg = if is_curr_so {
                    colors.foreground
                } else {
                    colors.text_secondary
                };
                let so_label: SharedString = if signing_out {
                    "Signing out".into()
                } else {
                    "Sign out".into()
                };

                list_children.push(
                    div()
                        .id(ElementId::NamedChild(
                            self.id.clone().into(),
                            "sign-out".into(),
                        ))
                        .test_support()
                        .role(Role::MenuItem)
                        .aria_label(so_label.clone())
                        .relative()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .h(px(32.0))
                        .px(px(8.0))
                        .rounded(px(6.0))
                        .text_size(px(13.0))
                        .text_color(colors.foreground)
                        .opacity(if is_open { rp } else { 1.0 })
                        .mt(px(if is_open && !reduced {
                            3.0 * (1.0 - rp)
                        } else {
                            0.0
                        }))
                        .cursor_pointer()
                        .on_hover(move |hovered, window, cx| {
                            let geom = *so_offset_hover.borrow();
                            int_hi.update(cx, |s, _| {
                                s.pointer_mode = true;
                                if *hovered {
                                    s.active_stop = Some(MenuStop::SignOut);
                                    if let Some(g) = geom {
                                        s.last_highlight_rect = Some(g);
                                    }
                                } else if s.active_stop == Some(MenuStop::SignOut) {
                                    s.active_stop = None;
                                }
                            });
                            window.refresh();
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(cb) = &on_sign_out {
                                cb(&(), window, cx);
                            } else {
                                int_click_so.update(cx, |s, _| {
                                    s.open = false;
                                    s.active_stop = None;
                                });
                                if let Some(cb) = &on_open_so {
                                    cb(&false, window, cx);
                                }
                            }
                            window.refresh();
                        })
                        .child(so_probe)
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |rect, _, window, _| {
                                    let cx = f32::from(rect.origin.x + rect.size.width * 0.5);
                                    let cy = f32::from(rect.origin.y + rect.size.height * 0.5);
                                    paint_sign_out_icon(
                                        signing_out,
                                        phase_rad,
                                        cx,
                                        cy,
                                        so_icon_fg,
                                        window,
                                    );
                                },
                            )
                            .size(px(16.0)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().mt(px(so_dy)).opacity(so_op).child(so_label)),
                        )
                        .when(!self.sign_out_keys.is_empty(), |this| {
                            this.child(
                                div()
                                    .flex_none()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(2.0))
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .opacity(0.8)
                                    .children(
                                        self.sign_out_keys.into_iter().map(|k| div().child(k)),
                                    ),
                            )
                        })
                        .into_any_element(),
                );
            }

            let panel_bounds_ref = snap.panel_bounds.clone();
            let panel_probe = canvas(
                move |rect, _, _| {
                    *panel_bounds_ref.borrow_mut() = Some(rect);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0();

            let stops = build_stops(item_count, show_status, self.show_theme);
            let int_key = internal.clone();
            let offsets_key = snap.item_offsets.clone();
            let so_offset_key = snap.sign_out_offset.clone();
            let on_status_key = self.on_status_change.clone();
            let on_theme_key = self.on_theme_change.clone();
            let on_sign_out_key = self.on_sign_out.clone();
            let on_open_key = self.on_open_change.clone();
            let focus_handle = snap.focus_handle.clone();
            let panel_id = ElementId::NamedChild(self.id.clone().into(), "panel".into());
            let align = self.align;

            Some(
                deferred(
                    div()
                        .id(panel_id)
                        .test_support()
                        .track_focus(&focus_handle)
                        .role(Role::Menu)
                        .absolute()
                        .top(px(48.0 + panel_y))
                        .when(align == UserMenuAlign::End, |this| this.right_0())
                        .when(align == UserMenuAlign::Start, |this| this.left_0())
                        .when(align == UserMenuAlign::Center, |this| {
                            this.left(px(-PANEL_WIDTH * 0.5 + 20.0))
                        })
                        .w(px(PANEL_WIDTH))
                        .p(px(4.0))
                        .rounded(px(10.0))
                        .border_1()
                        .border_color(colors.border)
                        .bg(panel_surface)
                        .text_color(colors.foreground)
                        .shadow(Shadows::floating(theme.mode))
                        .opacity(p)
                        .flex()
                        .flex_col()
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            let key = event.keystroke.key.as_str();
                            match key {
                                "escape" | "tab" => {
                                    int_key.update(cx, |s, _| {
                                        s.open = false;
                                        s.active_stop = None;
                                    });
                                    if let Some(cb) = &on_open_key {
                                        cb(&false, window, cx);
                                    }
                                    window.refresh();
                                }
                                "down" | "up" | "home" | "end" => {
                                    if stops.is_empty() {
                                        return;
                                    }
                                    int_key.update(cx, |s, _| {
                                        s.pointer_mode = false;
                                        let pos = s
                                            .active_stop
                                            .and_then(|cur| stops.iter().position(|st| *st == cur));
                                        let next_pos = match key {
                                            "down" => match pos {
                                                Some(p) => (p + 1) % stops.len(),
                                                None => 0,
                                            },
                                            "up" => match pos {
                                                Some(p) => (p + stops.len() - 1) % stops.len(),
                                                None => stops.len() - 1,
                                            },
                                            "home" => 0,
                                            _ => stops.len() - 1,
                                        };
                                        let next_stop = stops[next_pos];
                                        s.active_stop = Some(next_stop);
                                        s.last_highlight_rect = match next_stop {
                                            MenuStop::Item(i) => {
                                                offsets_key.borrow().get(&i).copied()
                                            }
                                            MenuStop::SignOut => *so_offset_key.borrow(),
                                            _ => None,
                                        };
                                    });
                                    window.refresh();
                                }
                                "left" | "right" => {
                                    let delta: usize = if key == "right" { 1 } else { 2 };
                                    let active = int_key.read(cx).active_stop;
                                    match active {
                                        Some(MenuStop::StatusGroup) => {
                                            let next = UserStatus::from_index(
                                                current_status.index() + delta,
                                            );
                                            int_key.update(cx, |s, _| s.status = next);
                                            if let Some(cb) = &on_status_key {
                                                cb(&next, window, cx);
                                            }
                                            window.refresh();
                                        }
                                        Some(MenuStop::ThemeGroup) => {
                                            let next = ThemePreference::from_index(
                                                current_theme.index() + delta,
                                            );
                                            int_key.update(cx, |s, _| s.theme = next);
                                            if let Some(cb) = &on_theme_key {
                                                cb(&next, window, cx);
                                            }
                                            window.refresh();
                                        }
                                        _ => {}
                                    }
                                }
                                "enter" | "space" => {
                                    let active = int_key.read(cx).active_stop;
                                    match active {
                                        Some(MenuStop::Item(i)) => {
                                            int_key.update(cx, |s, _| {
                                                s.open = false;
                                                s.active_stop = None;
                                            });
                                            if let Some(cb) = &on_open_key {
                                                cb(&false, window, cx);
                                            }
                                            if let Some(it) = items_for_key.get(i)
                                                && let Some(cb) = &it.on_select
                                            {
                                                cb(&(), window, cx);
                                            }
                                            window.refresh();
                                        }
                                        Some(MenuStop::SignOut) => {
                                            if let Some(cb) = &on_sign_out_key {
                                                cb(&(), window, cx);
                                            } else {
                                                int_key.update(cx, |s, _| {
                                                    s.open = false;
                                                    s.active_stop = None;
                                                });
                                                if let Some(cb) = &on_open_key {
                                                    cb(&false, window, cx);
                                                }
                                            }
                                            window.refresh();
                                        }
                                        _ => {}
                                    }
                                }
                                _ => {}
                            }
                        })
                        .child(panel_probe)
                        .child(highlight_pill)
                        .child(header)
                        .children(list_children),
                )
                .with_priority(1),
            )
        } else {
            None
        };

        div()
            .id(self.id)
            .relative()
            .self_start()
            .child(trigger_btn)
            .when_some(panel_el, |this, panel| this.child(panel))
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

    #[test]
    fn status_and_theme_indices_roundtrip_and_rows_stagger() {
        for (i, st) in UserStatus::ALL.into_iter().enumerate() {
            assert_eq!(st.index(), i);
            assert_eq!(UserStatus::from_index(i), st);
        }
        for (i, th) in ThemePreference::ALL.into_iter().enumerate() {
            assert_eq!(th.index(), i);
            assert_eq!(ThemePreference::from_index(i), th);
        }
        let r0 = row_stagger_progress(0.05, 0, false);
        let r3 = row_stagger_progress(0.05, 3, false);
        assert!(r0 > r3);
        assert_eq!(row_stagger_progress(0.0, 4, true), 1.0);
    }

    struct Host {
        status: Rc<Cell<UserStatus>>,
        signed_out: Rc<Cell<usize>>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let status = self.status.clone();
            let signed_out = self.signed_out.clone();
            div().p(Spacing::S6).child(
                UserMenu::new(
                    "top-user-menu",
                    UserMenuUser::new("Elia Kuratli", "elia@uiarc.dev").plan("Pro"),
                )
                .show_name(true)
                .default_status(UserStatus::Available)
                .on_status_change(cx.listener(move |_, next: &UserStatus, _, _| {
                    status.set(*next);
                }))
                .items([UserMenuItem::new("Profile").keys(["⌘", "P"])])
                .on_sign_out(cx.listener(move |_, _, _, _| {
                    signed_out.set(signed_out.get() + 1);
                })),
            )
        }
    }

    #[gpui_kit::test]
    fn user_menu_keeps_open_on_status_switch_and_fires_sign_out(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let status = Rc::new(Cell::new(UserStatus::Available));
        let signed_out = Rc::new(Cell::new(0));
        let (_view, cx) = cx.add_window_view(|_, _| Host {
            status: status.clone(),
            signed_out: signed_out.clone(),
        });

        cx.update(|window, cx| {
            window.render_frame(cx);
            let trigger = window.find_by_label("Account menu, Elia Kuratli, Available");
            assert_eq!(trigger.role(), Some(Role::Button));
            let tpos = trigger.bounds().center();
            window.pointer_down(tpos, MouseButton::Left, cx);
            window.pointer_up(tpos, MouseButton::Left, cx);
            window.render_frame(cx);

            // Choosing "Busy" inside the status segmented control updates status and keeps the menu open.
            let busy = window.find_by_label("Busy");
            assert_eq!(busy.role(), Some(Role::MenuItemRadio));
            let bpos = busy.bounds().center();
            window.pointer_down(bpos, MouseButton::Left, cx);
            window.pointer_up(bpos, MouseButton::Left, cx);
            window.render_frame(cx);
            assert_eq!(status.get(), UserStatus::Busy);

            // Menu is still open so we can click "Sign out".
            let sign_out = window.find_by_label("Sign out");
            let spos = sign_out.bounds().center();
            window.pointer_down(spos, MouseButton::Left, cx);
            window.pointer_up(spos, MouseButton::Left, cx);
            assert_eq!(signed_out.get(), 1);
        });
    }
}
