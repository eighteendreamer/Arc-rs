//! FolderFloat：依据用户提供的 React Bits 参考实现原生重写。
//! 上游 © David Haz，MIT + Commons Clause；参见 THIRD_PARTY_NOTICES.md。
//! 透视面板与文字按顶点投影；碰撞复用 arc-physics3d 的平面约束。

use std::{cell::RefCell, rc::Rc, sync::Arc};

use arc_motion::{SpringSolver, is_reduced_motion, motion_now};
use arc_physics3d::{PhysicsWorld, Quat, RigidBody, Shape, Vec3};
use arc_tokens::{ActiveArcTheme as _, SpringSpec};
use gpui_kit::{
    App, Bounds, ClickEvent, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels, RenderOnce, Role,
    SharedString, Styled, TestSupportExt as _, Window, base::Button as BaseButton, canvas, div,
    point, prelude::*, px,
};

use crate::text::glyph_outline::{Outline, with_face};

const PILL_H: f32 = 34.0;
const GAP: f32 = 12.0;
const ROW: f32 = 52.0;
const DRAG_MIN: f32 = 4.0;

type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type SelectHandler = Rc<dyn Fn(&FolderFloatSelection, &mut Window, &mut App)>;
type SharedState = Rc<RefCell<State>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderFloatTrigger {
    #[default]
    Hover,
    Click,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFloatItem {
    pub label: SharedString,
    pub value: SharedString,
}

impl FolderFloatItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            value: label.clone(),
            label,
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }
}

impl From<&str> for FolderFloatItem {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFloatSelection {
    pub value: SharedString,
    pub index: usize,
}

/// 几何与时序采用参考组件默认值；颜色默认跟随 Arc 主题，也可逐项覆盖。
/// 时间单位统一为秒，而不是上游的毫秒。
#[derive(Clone, Debug, PartialEq)]
pub struct FolderFloatConfig {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub spread: f32,
    pub lift: f32,
    pub tilt: f32,
    pub flap_angle: f32,
    pub rest_angle: f32,
    pub open_duration: f32,
    pub stagger: f32,
    pub bounce: f32,
    pub physics: bool,
    pub drift: f32,
    pub trigger: FolderFloatTrigger,
    pub close_on_select: bool,
    pub folder_color: Option<Hsla>,
    pub front_color: Option<Hsla>,
    pub paper_color: Option<Hsla>,
    pub item_color: Option<Hsla>,
    pub item_text_color: Option<Hsla>,
    pub label_color: Option<Hsla>,
}

impl Default for FolderFloatConfig {
    fn default() -> Self {
        Self {
            width: 200.0,
            height: 148.0,
            radius: 14.0,
            spread: 180.0,
            lift: 26.0,
            tilt: 8.0,
            flap_angle: 34.0,
            rest_angle: 16.0,
            open_duration: 0.52,
            stagger: 0.045,
            bounce: 0.3,
            physics: true,
            drift: 0.5,
            trigger: FolderFloatTrigger::Hover,
            close_on_select: true,
            folder_color: None,
            front_color: None,
            paper_color: None,
            item_color: None,
            item_text_color: None,
            label_color: None,
        }
    }
}

impl FolderFloatConfig {
    fn sanitized(&self) -> Self {
        fn safe(v: f32, default: f32, min: f32, max: f32) -> f32 {
            if v.is_finite() {
                v.clamp(min, max)
            } else {
                default
            }
        }
        Self {
            width: safe(self.width, 200.0, 100.0, 480.0),
            height: safe(self.height, 148.0, 80.0, 320.0),
            radius: safe(self.radius, 14.0, 0.0, 40.0),
            spread: safe(self.spread, 180.0, 90.0, 600.0),
            lift: safe(self.lift, 26.0, 0.0, 160.0),
            tilt: safe(self.tilt, 8.0, 0.0, 25.0),
            flap_angle: safe(self.flap_angle, 34.0, 0.0, 75.0),
            rest_angle: safe(self.rest_angle, 16.0, 0.0, 60.0),
            open_duration: safe(self.open_duration, 0.52, 0.1, 3.0),
            stagger: safe(self.stagger, 0.045, 0.0, 0.4),
            bounce: safe(self.bounce, 0.3, 0.0, 0.8),
            drift: safe(self.drift, 0.5, 0.0, 2.0),
            ..self.clone()
        }
    }
}

#[derive(Clone, Default)]
struct TextGeometry {
    contours: Vec<Vec<(f32, f32)>>,
    width: f32,
}

fn text_geometry(text: &str, font_size: f32) -> TextGeometry {
    // 优先选择同时有中西文字形的字体，避免中文标签用 ASCII 字符数估宽。
    let family = if cfg!(target_os = "windows") {
        "Microsoft YaHei"
    } else {
        "Noto Sans CJK SC"
    };
    with_face(family, 500, |face| {
        let scale = font_size / face.units_per_em() as f32;
        let mut geometry = TextGeometry::default();
        for ch in text.chars().take(120) {
            let glyph = face.glyph_index(ch).unwrap_or(ttf_parser::GlyphId(0));
            let outline = Outline::glyph(face, glyph);
            for contour in outline.contours {
                geometry.contours.push(
                    contour
                        .points
                        .iter()
                        .map(|p| (geometry.width + p.x * scale, p.y * scale))
                        .collect(),
                );
            }
            geometry.width += face
                .glyph_hor_advance(glyph)
                .unwrap_or(face.units_per_em() / 2) as f32
                * scale;
        }
        Ok(geometry)
    })
    .unwrap_or_else(|_| TextGeometry {
        width: text.chars().count() as f32 * font_size * 0.6,
        ..Default::default()
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct Pose {
    x: f32,
    y: f32,
    angle: f32,
    alpha: f32,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    pose: Pose,
    width: f32,
}

fn jitter(i: usize) -> f32 {
    ((i as f32 * 127.1 + 311.7).sin() * 43_758.547).fract()
}

fn layout(widths: &[f32], config: &FolderFloatConfig) -> (Vec<Slot>, f32) {
    let mut rows: Vec<Vec<(usize, f32)>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, width) in widths.iter().enumerate() {
        let width = width.clamp(40.0, config.spread * 2.0);
        let extra = if used > 0.0 { GAP } else { 0.0 };
        if used + extra + width > config.spread * 2.0 && used > 0.0 {
            rows.push(Vec::new());
            used = 0.0;
        }
        if used > 0.0 {
            used += GAP;
        }
        rows.last_mut().unwrap().push((i, width));
        used += width;
    }
    let mut slots = vec![
        Slot {
            pose: Pose::default(),
            width: 40.0
        };
        widths.len()
    ];
    for (row, entries) in rows.iter().enumerate() {
        let total = entries.iter().map(|(_, w)| w).sum::<f32>()
            + GAP * entries.len().saturating_sub(1) as f32;
        let mut x = -total * 0.5;
        for &(i, width) in entries {
            slots[i] = Slot {
                width,
                pose: Pose {
                    x: x + width * 0.5,
                    y: -config.lift - PILL_H * 0.5 - row as f32 * ROW,
                    angle: jitter(i) * config.tilt,
                    alpha: 1.0,
                },
            };
            x += width + GAP;
        }
    }
    (slots, config.lift + rows.len() as f32 * ROW + 64.0)
}

struct Drag {
    index: usize,
    start: (f32, f32),
    offset: (f32, f32),
    last: (f32, f32),
    at: f64,
    velocity: (f32, f32),
    moved: bool,
}

struct State {
    open: bool,
    changed: f64,
    last: f64,
    poses: Vec<Pose>,
    from: Vec<Pose>,
    flap: f32,
    from_flap: f32,
    world: Option<PhysicsWorld>,
    physics_started: f64,
    drag: Option<Drag>,
    swallow_click: bool,
    hovered: bool,
    bounds: Option<Bounds<Pixels>>,
    visible: bool,
    focus: FocusHandle,
    geometry_key: Vec<SharedString>,
    geometry: Option<Arc<Vec<TextGeometry>>>,
    generation: u64,
    config: FolderFloatConfig,
}

impl State {
    fn new(open: bool, now: f64, config: FolderFloatConfig, cx: &mut App) -> Self {
        Self {
            open,
            changed: now,
            last: now,
            poses: Vec::new(),
            from: Vec::new(),
            flap: 0.0,
            from_flap: 0.0,
            world: None,
            physics_started: now,
            drag: None,
            swallow_click: false,
            hovered: false,
            bounds: None,
            visible: true,
            focus: cx.focus_handle(),
            geometry_key: Vec::new(),
            geometry: None,
            generation: 0,
            config,
        }
    }

    fn set_open(&mut self, open: bool, now: f64) -> bool {
        if self.open == open {
            return false;
        }
        self.open = open;
        self.changed = now;
        self.from = self.poses.clone();
        self.from_flap = self.flap;
        self.world = None;
        self.drag = None;
        true
    }

    fn tick(&mut self, now: f64, slots: &[Slot], zone_h: f32, reduced: bool) -> bool {
        let n = slots.len();
        if self.poses.len() != n {
            self.poses = vec![
                Pose {
                    y: self.config.height * 0.45,
                    ..Default::default()
                };
                n
            ];
            self.from = self.poses.clone();
            self.world = None;
        }
        let dt = (now - self.last).clamp(0.0, 0.032) as f32;
        self.last = now;
        let duration = self.config.open_duration * if self.open { 1.0 } else { 0.6 };
        let elapsed = (now - self.changed).max(0.0) as f32;
        let span = duration + n.saturating_sub(1) as f32 * self.config.stagger;
        let flap_progress = if reduced {
            1.0
        } else {
            (elapsed / duration).clamp(0.0, 1.0)
        };
        let target_flap = if self.open { 1.0 } else { 0.0 };
        self.flap =
            self.from_flap + (target_flap - self.from_flap) * (1.0 - (1.0 - flap_progress).powi(3));
        if reduced || !self.config.physics || !self.open {
            self.world = None;
        }
        if let Some(world) = &mut self.world {
            let t = (now - self.physics_started) as f32;
            for (i, body) in world.bodies.iter_mut().take(n).enumerate() {
                let phase = i as f32 * 2.4;
                let force = self.config.drift * 65.0 * (t / 2.0).min(1.0);
                body.accelerate(
                    Vec3::new(
                        (t * 0.9 + phase).sin() * force,
                        (t * 1.3 + phase * 1.7).cos() * force,
                        0.0,
                    ),
                    dt,
                );
            }
            world.step(dt);
            for (i, slot) in slots.iter().enumerate() {
                let body = &mut world.bodies[i];
                let (x, y) = constrain(
                    body.position.x,
                    body.position.y,
                    slot.width,
                    zone_h,
                    &self.config,
                );
                body.position = Vec3::new(x, y, 0.0);
                self.poses[i].x = x;
                self.poses[i].y = y;
            }
            return self.config.drift > 0.0
                || self.drag.is_some()
                || world.bodies.iter().take(n).any(|b| b.speed() > 0.1);
        }
        for (i, slot) in slots.iter().enumerate() {
            let rank = if self.open { i } else { n - 1 - i };
            let progress = if reduced {
                1.0
            } else {
                ((elapsed - rank as f32 * self.config.stagger) / duration).clamp(0.0, 1.0)
            };
            let eased = if self.open && !reduced && progress < 1.0 {
                SpringSolver::new(
                    SpringSpec::visual(duration, self.config.bounce),
                    0.0,
                    1.0,
                    0.0,
                )
                .sample((progress * duration) as f64)
                .value
            } else {
                1.0 - (1.0 - progress).powi(3)
            };
            let target = if self.open {
                slot.pose
            } else {
                Pose {
                    y: self.config.height * 0.45,
                    ..Default::default()
                }
            };
            let start = self.from[i];
            self.poses[i] = Pose {
                x: start.x + (target.x - start.x) * eased,
                y: start.y + (target.y - start.y) * eased,
                angle: start.angle + (target.angle - start.angle) * eased,
                alpha: start.alpha + (target.alpha - start.alpha) * progress,
            };
        }
        if self.open && self.config.physics && !reduced && elapsed >= span + 0.08 && n > 0 {
            self.world = Some(make_world(&self.poses, slots, zone_h, &self.config));
            self.physics_started = now;
            return true;
        }
        !reduced && elapsed < span + 0.08
    }
}

fn constrain(x: f32, y: f32, width: f32, zone_h: f32, config: &FolderFloatConfig) -> (f32, f32) {
    let half = (config.spread + 24.0 - width * 0.5).max(0.0);
    (
        x.clamp(-half, half),
        y.clamp(-zone_h + PILL_H * 0.5 + 8.0, -PILL_H * 0.5 - 8.0),
    )
}

fn make_world(
    poses: &[Pose],
    slots: &[Slot],
    zone_h: f32,
    config: &FolderFloatConfig,
) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    world.gravity = Vec3::ZERO;
    world.allow_sleep = false;
    world.penetration_slop = 0.1;
    for (pose, slot) in poses.iter().zip(slots) {
        let mut body = RigidBody::dynamic(
            Shape::cuboid(Vec3::new(slot.width * 0.5, PILL_H * 0.5, 0.5)),
            1.0,
        )
        .at(Vec3::new(pose.x, pose.y, 0.0))
        .with_material(0.0, 0.55)
        .planar(0.0);
        body.rotation = Quat::from_axis_angle(Vec3::Z, pose.angle.to_radians());
        body.linear_damping = 5.0;
        world.add_body(body);
    }
    let half_w = config.spread + 24.0;
    for (x, y, w, h) in [
        (-half_w - 10.0, -zone_h * 0.5, 10.0, zone_h),
        (half_w + 10.0, -zone_h * 0.5, 10.0, zone_h),
        (0.0, -zone_h - 10.0, half_w + 20.0, 10.0),
        (0.0, 2.0, half_w + 20.0, 10.0),
    ] {
        world.add_body(
            RigidBody::fixed(Shape::cuboid(Vec3::new(w, h, 1.0)))
                .at(Vec3::new(x, y, 0.0))
                .with_material(0.0, 0.55)
                .planar(0.0),
        );
    }
    world
}

#[derive(IntoElement)]
pub struct FolderFloat {
    id: ElementId,
    items: Vec<FolderFloatItem>,
    label: SharedString,
    sublabel: SharedString,
    config: FolderFloatConfig,
    default_open: bool,
    open: Option<bool>,
    on_select: Option<SelectHandler>,
    on_open_change: Option<OpenHandler>,
}

impl FolderFloat {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            label: "Design feedback".into(),
            sublabel: "".into(),
            config: FolderFloatConfig::default(),
            default_open: false,
            open: None,
            on_select: None,
            on_open_change: None,
        }
    }
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<FolderFloatItem>>) -> Self {
        self.items = items.into_iter().take(48).map(Into::into).collect();
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn sublabel(mut self, label: impl Into<SharedString>) -> Self {
        self.sublabel = label.into();
        self
    }
    pub fn config(mut self, config: FolderFloatConfig) -> Self {
        self.config = config;
        self
    }
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }
    pub fn on_select(
        mut self,
        handler: impl Fn(&FolderFloatSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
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

fn change_open(
    state: &SharedState,
    open: bool,
    controlled: bool,
    callback: &Option<OpenHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = if controlled {
        state.borrow().open != open
    } else {
        state.borrow_mut().set_open(open, motion_now(cx))
    };
    if changed {
        if let Some(callback) = callback {
            callback(&open, window, cx);
        }
        window.refresh();
    }
}

impl RenderOnce for FolderFloat {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = self.config.sanitized();
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);
        let colors = cx.arc_theme().colors;
        let initial = config.clone();
        let entity = window.use_keyed_state(
            ElementId::NamedChild(self.id.clone().into(), "folder-state".into()),
            cx,
            |_, cx| {
                Rc::new(RefCell::new(State::new(
                    self.open.unwrap_or(self.default_open),
                    now,
                    initial,
                    cx,
                )))
            },
        );
        let state = entity.read(cx).clone();
        let mut key: Vec<SharedString> = self.items.iter().map(|i| i.label.clone()).collect();
        key.extend([self.label.clone(), self.sublabel.clone()]);
        if state.borrow().geometry_key != key {
            let mut s = state.borrow_mut();
            s.geometry_key = key.clone();
            s.geometry = None;
            s.generation += 1;
            s.world = None;
            s.drag = None;
            let generation = s.generation;
            drop(s);
            let target = state.clone();
            let n = self.items.len();
            let task = cx.background_executor().spawn(async move {
                Arc::new(
                    key.iter()
                        .enumerate()
                        .map(|(i, text)| text_geometry(text, if i == n { 15.0 } else { 13.0 }))
                        .collect::<Vec<_>>(),
                )
            });
            window
                .spawn(cx, async move |cx| {
                    let geometry = task.await;
                    let _ = cx.update(|window, _| {
                        let mut s = target.borrow_mut();
                        if s.generation == generation {
                            s.geometry = Some(geometry);
                            s.world = None;
                            s.drag = None;
                            s.changed = s.last;
                            s.from = s.poses.clone();
                            window.refresh();
                        }
                    });
                })
                .detach();
        }
        let geometry = state.borrow().geometry.clone();
        let widths: Vec<f32> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                geometry
                    .as_ref()
                    .map_or(item.label.chars().count() as f32 * 7.0, |g| g[i].width)
                    + 28.0
            })
            .collect();
        let (slots, zone_h) = layout(&widths, &config);
        let total_w = (config.spread * 2.0 + 64.0).max(config.width + 48.0);
        let total_h = zone_h + config.height + 24.0;
        let (poses, flap, open, focus, visible) = {
            let mut s = state.borrow_mut();
            if s.config != config {
                s.from = s.poses.clone();
                s.from_flap = s.flap;
                s.changed = now;
                s.world = None;
                s.drag = None;
                s.config = config.clone();
            }
            if let Some(open) = self.open {
                s.set_open(open, now);
            }
            let active = s.tick(now, &slots, zone_h, reduced);
            if active && s.visible {
                window.request_animation_frame();
            }
            (s.poses.clone(), s.flap, s.open, s.focus.clone(), s.visible)
        };
        let controlled = self.open.is_some();
        let trigger_state = state.clone();
        let trigger_callback = self.on_open_change.clone();
        let trigger = config.trigger;
        let trigger_btn = BaseButton::new(ElementId::NamedChild(
            self.id.clone().into(),
            "trigger".into(),
        ))
        .accessibility_label(self.label.clone())
        .on_click(move |_, window, cx| {
            let next = !trigger_state.borrow().open;
            change_open(
                &trigger_state,
                next,
                controlled,
                &trigger_callback,
                window,
                cx,
            );
        })
        .absolute()
        .left(px((total_w - config.width) * 0.5))
        .top(px(zone_h))
        .w(px(config.width))
        .h(px(config.height))
        .cursor_pointer();
        let mut buttons = Vec::new();
        for (i, slot) in slots.iter().enumerate() {
            if !open {
                continue;
            }
            let pose = poses[i];
            let item = self.items[i].clone();
            let click_state = state.clone();
            let select = self.on_select.clone();
            let callback = self.on_open_change.clone();
            let close_on_select = config.close_on_select;
            let down_state = state.clone();
            let can_drag = config.physics && !reduced;
            buttons.push(
                BaseButton::new(ElementId::NamedChild(
                    self.id.clone().into(),
                    format!("item-{i}").into(),
                ))
                .accessibility_label(item.label.clone())
                .on_click(move |event: &ClickEvent, window, cx| {
                    // 鼠标点击由窗口级释放处理；键盘与触摸走按钮行为，避免重复回调。
                    if matches!(event, ClickEvent::Mouse(_)) && click_state.borrow().swallow_click {
                        return;
                    }
                    if !click_state.borrow().open {
                        return;
                    }
                    if let Some(select) = &select {
                        select(
                            &FolderFloatSelection {
                                value: item.value.clone(),
                                index: i,
                            },
                            window,
                            cx,
                        );
                    }
                    if close_on_select {
                        change_open(&click_state, false, controlled, &callback, window, cx);
                    }
                })
                .absolute()
                .left(px(total_w * 0.5 + pose.x - slot.width * 0.5))
                .top(px(zone_h + pose.y - PILL_H * 0.5))
                .w(px(slot.width))
                .h(px(PILL_H))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    let mut s = down_state.borrow_mut();
                    s.swallow_click = false;
                    if !can_drag || s.world.is_none() {
                        return;
                    }
                    let p = (f32::from(event.position.x), f32::from(event.position.y));
                    let Some(bounds) = s.bounds else {
                        return;
                    };
                    let local = (
                        p.0 - f32::from(bounds.origin.x) - total_w * 0.5,
                        p.1 - f32::from(bounds.origin.y) - zone_h,
                    );
                    s.drag = Some(Drag {
                        index: i,
                        start: p,
                        offset: (local.0 - s.poses[i].x, local.1 - s.poses[i].y),
                        last: (s.poses[i].x, s.poses[i].y),
                        at: motion_now(cx),
                        velocity: (0.0, 0.0),
                        moved: false,
                    });
                    window.refresh();
                }),
            );
        }
        let hover_state = state.clone();
        let hover_callback = self.on_open_change.clone();
        let key_state = state.clone();
        let key_callback = self.on_open_change.clone();
        let paint_state = state.clone();
        let event_items = self.items.clone();
        let event_select = self.on_select.clone();
        let event_callback = self.on_open_change.clone();
        let event_slots = slots.clone();
        let event_config = config.clone();
        let bounds_state = state.clone();
        let palette = Palette {
            folder: config.folder_color.unwrap_or(colors.border_strong),
            front: config.front_color.unwrap_or(colors.text_secondary),
            paper: config.paper_color.unwrap_or(colors.surface_raised),
            item: config.item_color.unwrap_or(colors.foreground),
            item_text: config.item_text_color.unwrap_or(colors.background),
            label: config.label_color.unwrap_or(colors.background),
        };
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .track_focus(&focus)
            .relative()
            .flex_none()
            .w(px(total_w))
            .h(px(total_h))
            .on_hover(move |hovered, window, cx| {
                hover_state.borrow_mut().hovered = *hovered;
                if trigger == FolderFloatTrigger::Hover && hover_state.borrow().drag.is_none() {
                    change_open(
                        &hover_state,
                        *hovered,
                        controlled,
                        &hover_callback,
                        window,
                        cx,
                    );
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    change_open(&key_state, false, controlled, &key_callback, window, cx);
                    key_state.borrow_mut().drag = None;
                    window.focus(&focus, cx);
                    cx.stop_propagation();
                }
            })
            .child(
                canvas(
                    move |bounds, window, _| {
                        let mut s = bounds_state.borrow_mut();
                        s.bounds = Some(bounds);
                        s.visible = !bounds.intersect(&window.content_mask().bounds).is_empty();
                    },
                    move |bounds, _, window, _| {
                        paint_folder(
                            bounds,
                            zone_h,
                            &config,
                            flap,
                            &poses,
                            &slots,
                            geometry.as_deref(),
                            palette,
                            window,
                        );
                        let move_state = paint_state.clone();
                        let move_slots = event_slots.clone();
                        let move_config = event_config.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                            if !phase.bubble() {
                                return;
                            }
                            let mut s = move_state.borrow_mut();
                            let Some(mut drag) = s.drag.take() else {
                                return;
                            };
                            if event.pressed_button != Some(MouseButton::Left) {
                                if let Some(world) = &mut s.world {
                                    world.bodies[drag.index].inv_mass = 1.0;
                                }
                                s.swallow_click = true;
                                window.refresh();
                                return;
                            }
                            let pointer =
                                (f32::from(event.position.x), f32::from(event.position.y));
                            drag.moved |= (pointer.0 - drag.start.0)
                                .hypot(pointer.1 - drag.start.1)
                                >= DRAG_MIN;
                            if drag.moved {
                                let x = pointer.0
                                    - f32::from(bounds.origin.x)
                                    - total_w * 0.5
                                    - drag.offset.0;
                                let y =
                                    pointer.1 - f32::from(bounds.origin.y) - zone_h - drag.offset.1;
                                let (x, y) = constrain(
                                    x,
                                    y,
                                    move_slots[drag.index].width,
                                    zone_h,
                                    &move_config,
                                );
                                let now = motion_now(cx);
                                let dt = (now - drag.at).max(1.0 / 240.0) as f32;
                                drag.velocity = (
                                    ((x - drag.last.0) / dt).clamp(-1200.0, 1200.0),
                                    ((y - drag.last.1) / dt).clamp(-1200.0, 1200.0),
                                );
                                drag.last = (x, y);
                                drag.at = now;
                                s.poses[drag.index].x = x;
                                s.poses[drag.index].y = y;
                                if let Some(world) = &mut s.world {
                                    let body = &mut world.bodies[drag.index];
                                    body.inv_mass = 0.0;
                                    body.position = Vec3::new(x, y, 0.0);
                                    body.linear_velocity = Vec3::ZERO;
                                }
                                s.swallow_click = true;
                                window.refresh();
                                cx.stop_propagation();
                            }
                            s.drag = Some(drag);
                        });
                        let up_state = paint_state.clone();
                        let callback = event_callback.clone();
                        let select = event_select.clone();
                        let items = event_items.clone();
                        let close_on_select = event_config.close_on_select;
                        let trigger = event_config.trigger;
                        let event_slots = event_slots.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                            if !phase.capture() || event.button != MouseButton::Left {
                                return;
                            }
                            let mut s = up_state.borrow_mut();
                            let Some(drag) = s.drag.take() else {
                                return;
                            };
                            let stale = motion_now(cx) - drag.at > 0.12;
                            if let Some(world) = &mut s.world {
                                let body = &mut world.bodies[drag.index];
                                body.inv_mass = 1.0;
                                body.linear_velocity = if stale {
                                    Vec3::ZERO
                                } else {
                                    Vec3::new(drag.velocity.0, drag.velocity.1, 0.0)
                                };
                            }
                            let hovered = s.hovered;
                            s.swallow_click = true;
                            drop(s);
                            let released_inside = {
                                let pose = up_state.borrow().poses[drag.index];
                                let x =
                                    f32::from(event.position.x - bounds.origin.x) - total_w * 0.5;
                                let y = f32::from(event.position.y - bounds.origin.y) - zone_h;
                                (x - pose.x).abs() <= event_slots[drag.index].width * 0.5
                                    && (y - pose.y).abs() <= PILL_H * 0.5
                            };
                            if !drag.moved && released_inside {
                                if let Some(select) = &select {
                                    select(
                                        &FolderFloatSelection {
                                            value: items[drag.index].value.clone(),
                                            index: drag.index,
                                        },
                                        window,
                                        cx,
                                    );
                                }
                                if close_on_select {
                                    change_open(
                                        &up_state, false, controlled, &callback, window, cx,
                                    );
                                }
                            } else if !hovered && trigger == FolderFloatTrigger::Hover {
                                change_open(&up_state, false, controlled, &callback, window, cx);
                            }
                            window.refresh();
                        });
                        let _ = visible;
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(trigger_btn)
            .children(buttons)
    }
}

#[derive(Clone, Copy)]
struct Palette {
    folder: Hsla,
    front: Hsla,
    paper: Hsla,
    item: Hsla,
    item_text: Hsla,
    label: Hsla,
}

fn alpha(mut color: Hsla, opacity: f32) -> Hsla {
    color.a *= opacity.clamp(0.0, 1.0);
    color
}

fn rounded_points(w: f32, h: f32, radius: f32) -> Vec<(f32, f32)> {
    let r = radius.min(w * 0.5).min(h * 0.5);
    let mut points = Vec::with_capacity(36);
    for (cx, cy, start) in [
        (w - r, r, -90.0_f32),
        (w - r, h - r, 0.0),
        (r, h - r, 90.0),
        (r, r, 180.0),
    ] {
        for step in 0..=8 {
            let a = (start + step as f32 * 90.0 / 8.0).to_radians();
            points.push((cx + a.cos() * r, cy + a.sin() * r));
        }
    }
    points
}

fn paint_contours(
    contours: impl IntoIterator<Item = impl AsRef<[(f32, f32)]>>,
    project: impl Fn(f32, f32) -> (f32, f32),
    color: Hsla,
    window: &mut Window,
) {
    let mut path = PathBuilder::fill();
    for contour in contours {
        let points = contour.as_ref();
        if points.len() < 3 {
            continue;
        }
        for (i, &(x, y)) in points.iter().enumerate() {
            let (x, y) = project(x, y);
            if i == 0 {
                path.move_to(point(px(x), px(y)));
            } else {
                path.line_to(point(px(x), px(y)));
            }
        }
        path.close();
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_folder(
    bounds: Bounds<Pixels>,
    zone_h: f32,
    config: &FolderFloatConfig,
    flap: f32,
    poses: &[Pose],
    slots: &[Slot],
    geometry: Option<&Vec<TextGeometry>>,
    palette: Palette,
    window: &mut Window,
) {
    let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
    let top = f32::from(bounds.origin.y) + zone_h;
    let w = config.width;
    let h = config.height;
    let left = cx - w * 0.5;
    let back = |x: f32, y: f32| {
        let dy = y - h;
        let angle = 8.0_f32.to_radians();
        let k = 600.0 / (600.0 + dy * angle.sin());
        (cx + (x - w * 0.5) * k, top + h + dy * angle.cos() * k)
    };
    paint_contours(
        [rounded_points(w * 0.4, 24.0, config.radius * 0.6)],
        |x, y| (left + x + 10.0, top + y - 14.0),
        palette.folder,
        window,
    );
    paint_contours(
        [rounded_points(w, h, config.radius)],
        back,
        palette.folder,
        window,
    );
    for i in 0..3 {
        let inset = 10.0 + i as f32 * 5.0;
        paint_contours(
            [rounded_points(w - inset * 2.0, h * 0.8, 6.0)],
            |x, y| {
                (
                    left + inset + x,
                    top + h * 0.12 + y - flap * (10.0 + i as f32 * 5.0),
                )
            },
            alpha(palette.paper, 0.65 + i as f32 * 0.12),
            window,
        );
    }
    for (i, (pose, slot)) in poses.iter().zip(slots).enumerate() {
        if pose.alpha <= 0.005 {
            continue;
        }
        let theta = pose.angle.to_radians();
        let (sin, cos) = theta.sin_cos();
        let project = |x: f32, y: f32| {
            (
                cx + pose.x + x * cos - y * sin,
                top + pose.y + x * sin + y * cos,
            )
        };
        paint_contours(
            [rounded_points(slot.width, PILL_H, PILL_H * 0.5)],
            |x, y| project(x - slot.width * 0.5, y - PILL_H * 0.5),
            alpha(palette.item, pose.alpha),
            window,
        );
        if let Some(text) = geometry.and_then(|g| g.get(i)) {
            let scale = ((slot.width - 28.0) / text.width.max(1.0)).min(1.0);
            paint_contours(
                &text.contours,
                |x, y| project((x - text.width * 0.5) * scale, y * scale + 4.5),
                alpha(palette.item_text, pose.alpha),
                window,
            );
        }
    }
    let front_h = h * 0.76;
    let angle = -(config.rest_angle + (config.flap_angle - config.rest_angle) * flap).to_radians();
    let project = |x: f32, y: f32| {
        let dy = y - front_h;
        let depth = dy * angle.sin();
        let k = 600.0 / (600.0 + depth);
        (cx + (x - w * 0.5) * k, top + h + dy * angle.cos() * k)
    };
    paint_contours(
        [rounded_points(w, front_h, config.radius)],
        project,
        palette.front,
        window,
    );
    if let Some(geometry) = geometry {
        let n = slots.len();
        for (i, y, opacity) in [
            (n, front_h * 0.52, 1.0),
            (n + 1, front_h * 0.52 + 23.0, 0.65),
        ] {
            if let Some(text) = geometry.get(i) {
                let scale = ((w - 32.0) / text.width.max(1.0)).min(1.0);
                paint_contours(
                    &text.contours,
                    |x, dy| project(w * 0.5 + (x - text.width * 0.5) * scale, y + dy * scale),
                    alpha(palette.label, opacity),
                    window,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_wraps_measured_labels_without_overlap() {
        let config = FolderFloatConfig::default();
        let (slots, height) = layout(&[180.0, 180.0, 120.0, 140.0], &config);
        assert!(height > 150.0);
        assert_eq!(slots.len(), 4);
        assert!(slots[1].pose.y < slots[0].pose.y);
        for slot in slots {
            assert!(slot.pose.x.abs() + slot.width * 0.5 <= config.spread + 0.01);
        }
    }

    #[test]
    fn floating_world_stays_planar_and_bounded() {
        let config = FolderFloatConfig::default();
        let (slots, height) = layout(&[130.0, 180.0, 110.0], &config);
        let poses: Vec<Pose> = slots.iter().map(|s| s.pose).collect();
        let mut world = make_world(&poses, &slots, height, &config);
        world.bodies[0].linear_velocity = Vec3::new(600.0, -300.0, 0.0);
        for _ in 0..600 {
            world.step(1.0 / 120.0);
        }
        for body in world.bodies.iter().take(poses.len()) {
            assert!(body.position.x.abs() < config.spread + 30.0);
            assert!(body.position.y >= -height - 2.0 && body.position.y < 0.0);
            assert_eq!(body.position.z, 0.0);
        }
    }

    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        Context, Render, TestAppContext,
        test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    };
    use std::cell::Cell;

    struct Host {
        selected: Rc<Cell<usize>>,
        changes: Rc<Cell<usize>>,
    }
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let selected = self.selected.clone();
            let changes = self.changes.clone();
            div().child(
                FolderFloat::new("folder-test")
                    .label("Feedback")
                    .items(["Warmer palette", "Spacing"])
                    .config(FolderFloatConfig {
                        trigger: FolderFloatTrigger::Click,
                        physics: false,
                        ..Default::default()
                    })
                    .on_select(move |selection, _, _| {
                        assert_eq!(selection.index, 0);
                        selected.set(selected.get() + 1);
                    })
                    .on_open_change(move |_, _, _| changes.set(changes.get() + 1)),
            )
        }
    }

    #[gpui_kit::test]
    fn folder_float_selection_fires_once_and_closes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let selected = Rc::new(Cell::new(0));
        let changes = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Host {
            selected: selected.clone(),
            changes: changes.clone(),
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            let bounds = window.find("folder-test").bounds();
            let p = point(bounds.center().x, bounds.bottom() - px(70.0));
            window.pointer_down(p, MouseButton::Left, cx);
            window.pointer_up(p, MouseButton::Left, cx);
            window.render_frame(cx);
            let item = window.find_by_label("Warmer palette");
            assert_eq!(item.role(), Some(Role::Button));
            let p = item.bounds().center();
            window.pointer_down(p, MouseButton::Left, cx);
            window.pointer_up(p, MouseButton::Left, cx);
            window.render_frame(cx);
            assert_eq!(selected.get(), 1);
            assert_eq!(changes.get(), 2);
        });
    }

    #[gpui_kit::test]
    fn folder_float_reversal_and_reduced_motion_preserve_lifecycle(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let config = FolderFloatConfig::default();
            let (slots, height) = layout(&[120.0, 130.0], &config);
            let mut state = State::new(false, 0.0, config, cx);
            state.tick(0.0, &slots, height, false);
            state.set_open(true, 0.0);
            state.tick(1.0, &slots, height, false);
            assert!(state.world.is_some());
            state.tick(1.1, &slots, height, false);
            let x = state.poses[0].x;
            let y = state.poses[0].y;
            state.set_open(false, 1.1);
            state.tick(1.1, &slots, height, false);
            assert_eq!(state.poses[0].x, x);
            assert_eq!(state.poses[0].y, y);
            assert!(state.world.is_none());
            state.set_open(true, 1.2);
            assert!(!state.tick(1.2, &slots, height, true));
            assert!(state.world.is_none());
            assert_eq!(state.poses[0].alpha, 1.0);
            assert_eq!(state.poses[0].x, slots[0].pose.x);
        });
    }

    #[test]
    fn invalid_configuration_is_sanitized() {
        let config = FolderFloatConfig {
            spread: f32::NAN,
            open_duration: -2.0,
            ..Default::default()
        }
        .sanitized();
        assert_eq!(config.spread, 180.0);
        assert_eq!(config.open_duration, 0.1);
    }
}
