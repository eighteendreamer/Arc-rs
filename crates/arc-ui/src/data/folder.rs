//! React Bits Folder 原生移植，© David Haz，MIT + Commons Clause。
//! 与 FolderFloat 独立。尺寸、排布与相位常量来自用户提供的源码；弹簧复用
//! arc-motion，封面、纸张和字形均逐顶点透视投影，未用 scale 冒充翻转。
//! 原生差异：glass 为透明色层/边缘高光/磨砂近似，不运行 WebGL 折射 shader；
//! 自定义内容通过 ImageSource 纹理接入，不接受 React children。图片以小块仿射近似投影。
use std::{cell::RefCell, rc::Rc, sync::Arc};

use crate::text::glyph_outline::{Outline, with_face};
use arc_motion::{SpringSolver, is_reduced_motion, motion_now};
use arc_tokens::SpringSpec;
use gpui_kit::{
    App, Bounds, ClickEvent, Corners, ElementId, FocusHandle, Hsla, ImageSource, ImgResourceLoader,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, PathBuilder, Pixels, RenderImage, RenderOnce, Role, SharedString, Styled,
    TestSupportExt as _, Window, base::Button as BaseButton, bounds, canvas, div, point,
    prelude::*, px, size,
};

const MAX_ITEMS: usize = 6;
const SPREAD_TURN: [f32; 6] = [4., -5., 3., -6., 5., -3.];
const SPREAD_DROP: [f32; 6] = [0.03, -0.04, 0.05, -0.02, 0.04, -0.05];
const DROP_TURN: [f32; 6] = [-6., 4., -3., 7., -5., 3.];
const FLAP_REST: [(f32, f32, f32); 6] = [
    (0.16, 0., 3.),
    (-0.17, 0.05, -3.5),
    (0., 0.1, 0.5),
    (0.25, 0.08, 5.),
    (-0.25, 0.09, -5.5),
    (0.08, 0.12, 1.5),
];
type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type ItemHandler = Rc<dyn Fn(&FolderSelection, &mut Window, &mut App)>;
type DropHandler = Rc<dyn Fn(&FolderDrop, &mut Window, &mut App)>;
type SharedState = Rc<RefCell<State>>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderMode {
    #[default]
    Flap,
    Book,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderVariant {
    #[default]
    Solid,
    Glass,
    Matte,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderLayout {
    #[default]
    Spread,
    Stack,
    Row,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderTabPosition {
    Left,
    Center,
    #[default]
    Right,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderOpenOn {
    #[default]
    Click,
    Hover,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderTheme {
    #[default]
    Dark,
    Light,
}

#[derive(Clone)]
pub struct FolderItem {
    pub title: SharedString,
    pub description: SharedString,
    pub image: Option<ImageSource>,
    pub alt: SharedString,
}
impl FolderItem {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: "".into(),
            image: None,
            alt: "".into(),
        }
    }
    pub fn description(mut self, value: impl Into<SharedString>) -> Self {
        self.description = value.into();
        self
    }
    pub fn image(mut self, source: impl Into<ImageSource>) -> Self {
        self.image = Some(source.into());
        self
    }
    pub fn alt(mut self, value: impl Into<SharedString>) -> Self {
        self.alt = value.into();
        self
    }
}
impl From<&str> for FolderItem {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}
impl From<String> for FolderItem {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}
#[derive(Clone)]
pub struct FolderSelection {
    pub item: FolderItem,
    pub index: usize,
}
#[derive(Clone)]
pub struct FolderDrop {
    pub item: FolderItem,
    pub index: usize,
    pub inside: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FolderConfig {
    pub mode: FolderMode,
    pub variant: FolderVariant,
    pub layout: FolderLayout,
    pub color: Hsla,
    pub paper_color: Hsla,
    pub tab_position: FolderTabPosition,
    pub open_on: FolderOpenOn,
    pub draggable: bool,
    pub zoom_on_click: bool,
    pub peek: bool,
    pub intro: bool,
    pub size: f32,
    pub frost: f32,
    pub tilt: f32,
    pub speed: f32,
    pub bounce: f32,
    pub close_on_outside_click: bool,
    pub theme: FolderTheme,
}
impl Default for FolderConfig {
    fn default() -> Self {
        Self {
            mode: FolderMode::Flap,
            variant: FolderVariant::Solid,
            layout: FolderLayout::Spread,
            color: gpui_kit::rgb(0x3d8bff).into(),
            paper_color: gpui_kit::rgb(0xffffff).into(),
            tab_position: FolderTabPosition::Right,
            open_on: FolderOpenOn::Click,
            draggable: true,
            zoom_on_click: true,
            peek: true,
            intro: true,
            size: 1.,
            frost: 0.25,
            tilt: 0.5,
            speed: 1.,
            bounce: 0.4,
            close_on_outside_click: true,
            theme: FolderTheme::Dark,
        }
    }
}
impl FolderConfig {
    fn sanitized(mut self) -> Self {
        fn finite(v: f32, default: f32, lo: f32, hi: f32) -> f32 {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                default
            }
        }
        self.size = finite(self.size, 1., 0.3, 4.);
        self.frost = finite(self.frost, 0.25, 0., 1.);
        self.tilt = finite(self.tilt, 0.5, 0., 1.5);
        self.speed = finite(self.speed, 1., 0.2, 3.);
        self.bounce = finite(self.bounce, 0.4, 0., 1.);
        self
    }
}

#[derive(Clone, Copy, Debug)]
struct Geometry {
    book: bool,
    scale: f32,
    w: f32,
    h: f32,
    tab_h: f32,
    r: f32,
    shoulder: f32,
    tab_w: f32,
    tab_x: f32,
    front_top: f32,
    front_h: f32,
    doc_w: f32,
    doc_h: f32,
}
impl Geometry {
    fn new(c: &FolderConfig, label_width: f32, has_label: bool) -> Self {
        let book = c.mode == FolderMode::Book;
        let scale = c.size;
        let w = if book { 180. } else { 224. } * scale;
        let h = if book { 232. } else { 176. } * scale;
        let tab_h = 20. * scale;
        let r = 12. * scale;
        let shoulder = tab_h * 0.75;
        let tl = if book { 0. } else { r };
        let max_tab = w - tl - r - shoulder * 2. - 10. * scale;
        let tab_w = if has_label {
            label_width + 14. * scale + shoulder
        } else {
            w * 0.34
        }
        .clamp((w * 0.3).min(max_tab), max_tab);
        let tab_x = match c.tab_position {
            FolderTabPosition::Left => tl + 5. * scale + shoulder,
            FolderTabPosition::Center => (w - tab_w) / 2.,
            FolderTabPosition::Right => w - r - 5. * scale - shoulder - tab_w,
        };
        let front_top = if book { tab_h } else { tab_h + h * 0.3 };
        let doc_w = w * if book { 0.8 } else { 0.54 };
        Self {
            book,
            scale,
            w,
            h,
            tab_h,
            r,
            shoulder,
            tab_w,
            tab_x,
            front_top,
            front_h: tab_h + h - front_top,
            doc_w,
            doc_h: doc_w * if book { 1.28 } else { 1.22 },
        }
    }
    fn total(self) -> f32 {
        self.tab_h + self.h
    }
    // 为拖出纸张留工作区；不裁剪宿主窗口，最终仍受最近预览框的 content mask 限制。
    fn workspace(self) -> (f32, f32) {
        (self.w * 2.8, self.total() * 2.2)
    }
    fn offset(self) -> (f32, f32) {
        let (w, h) = self.workspace();
        ((w - self.w) / 2., (h - self.total()) * 0.58)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Rest,
    Peek,
    Receive,
    Open,
}
#[derive(Clone, Copy, Debug)]
struct Pose {
    x: f32,
    y: f32,
    z: f32,
    r: f32,
    s: f32,
}
fn place(
    rank: usize,
    count: usize,
    phase: Phase,
    c: &FolderConfig,
    g: Geometry,
    pointer: Option<f32>,
) -> Pose {
    let rank = rank.min(5);
    let pile_y = g.front_top + g.front_h / 2.;
    if g.book {
        if phase == Phase::Open {
            if c.layout == FolderLayout::Row {
                let gap = 10. * g.scale;
                let fit = ((g.w * 1.86 - gap * count.saturating_sub(1) as f32)
                    / (count.max(1) as f32 * g.doc_w))
                    .min(0.8);
                return Pose {
                    x: g.w / 2.
                        + (rank as f32 - count.saturating_sub(1) as f32 / 2.)
                            * (g.doc_w * fit + gap),
                    y: pile_y,
                    z: 0.,
                    r: 0.,
                    s: fit,
                };
            }
            if c.layout == FolderLayout::Stack {
                let fit = 0.74;
                let strip = (26. * g.scale).min(g.h * 0.36 / count.saturating_sub(1).max(1) as f32);
                return Pose {
                    x: g.w,
                    y: g.front_top
                        + 14. * g.scale
                        + count.saturating_sub(1) as f32 * strip
                        + g.doc_h * fit / 2.
                        - rank as f32 * strip,
                    z: 0.,
                    r: 0.,
                    s: fit,
                };
            }
            let fit = if count > 4 {
                0.58
            } else if count > 3 {
                0.64
            } else {
                0.72
            };
            let span = if count == 2 {
                g.w
            } else {
                (g.w * 1.3).min(g.w * 0.6 * count.saturating_sub(1) as f32)
            };
            let x = if count > 1 {
                span / 2. - rank as f32 * span / (count - 1) as f32
            } else {
                g.w * 0.5
            };
            return Pose {
                x: g.w / 2. + x,
                y: pile_y + SPREAD_DROP[rank] * g.h,
                z: 0.,
                r: SPREAD_TURN[rank],
                s: fit,
            };
        }
        let rest = [(0.14, -0.004, 1.4), (0.115, 0.008, -1.1), (0.09, 0., 0.6)];
        let peek = [(0.27, -0.016, 4.5), (0.2, 0.014, 1.2), (0.14, 0., -1.2)];
        let turns = [0.5, -1.1, 1.5, -0.7, 1.2, -1.6];
        let (x, y, r) = if phase == Phase::Rest {
            rest.get(rank)
        } else {
            peek.get(rank)
        }
        .copied()
        .unwrap_or((0.06, 0., turns[rank]));
        return Pose {
            x: g.w / 2. + x * g.w,
            y: pile_y + y * g.h + rank as f32 * 0.8 * g.scale,
            z: 0.,
            r,
            s: 1.,
        };
    }
    if phase == Phase::Open {
        if c.layout == FolderLayout::Stack {
            let strip = (30. * g.scale).min(g.h * 0.62 / count.saturating_sub(1).max(1) as f32);
            let fit = 1.04 - rank as f32 * 0.05;
            return Pose {
                x: g.w / 2.,
                y: g.tab_h + g.h * 0.1 - rank as f32 * strip - g.doc_h * (1.04 - fit) / 2.,
                z: -(rank as f32) * 18. * g.scale,
                r: 0.,
                s: fit,
            };
        }
        let gap = 12. * g.scale;
        let fit = ((g.w * 2.3 - gap * count.saturating_sub(1) as f32)
            / (count.max(1) as f32 * g.doc_w))
            .min(0.94);
        let tidy = c.layout == FolderLayout::Row;
        return Pose {
            x: g.w / 2.
                + (rank as f32 - count.saturating_sub(1) as f32 / 2.) * (g.doc_w * fit + gap),
            y: g.tab_h - g.h * 0.02
                + if tidy {
                    0.
                } else {
                    SPREAD_DROP[rank] * g.h * 0.7
                },
            z: 0.,
            r: if tidy { 0. } else { SPREAD_TURN[rank] * 0.55 },
            s: fit,
        };
    }
    let (x, rise, r) = FLAP_REST[rank];
    let part = match phase {
        Phase::Receive => 1.7,
        Phase::Peek => 1.3,
        _ => 1.,
    };
    let x = g.w / 2. + x * g.w * part;
    let floor = g.total() - 5. * g.scale - g.doc_h / 2.;
    let near = if phase == Phase::Peek {
        pointer.map_or(0., |p| (1. - (p - x).abs() / (g.w * 0.32)).max(0.))
    } else {
        0.
    };
    Pose {
        x,
        y: floor
            - (rise
                + match phase {
                    Phase::Receive => 0.03,
                    Phase::Peek => 0.1,
                    _ => 0.,
                })
                * g.h
            - near * near * g.h * 0.09,
        z: 0.,
        r: r * if phase == Phase::Rest { 1. } else { 1.6 },
        s: 1.,
    }
}

#[derive(Clone, Copy, Debug)]
struct Channel {
    value: f32,
    velocity: f32,
}
impl Channel {
    fn new(value: f32) -> Self {
        Self {
            value,
            velocity: 0.,
        }
    }
    fn snap(&mut self, value: f32) {
        *self = Self::new(value);
    }
    fn step(&mut self, target: f32, omega: f32, zeta: f32, dt: f32, reduced: bool) -> bool {
        if reduced {
            self.snap(target);
            return false;
        }
        let sample = SpringSolver::new(
            SpringSpec::physics(omega * omega, 2. * zeta * omega),
            self.value as f64,
            target as f64,
            self.velocity as f64,
        )
        .with_rest_thresholds(0.01, 0.01)
        .sample(dt as f64);
        self.value = sample.value;
        self.velocity = sample.velocity;
        if sample.settled {
            self.snap(target);
        }
        !sample.settled
    }
}
struct Paper {
    p: [Channel; 7], // x/y/z/rotation/scale/lift/alpha
    outside: bool,
    out: Pose,
    order: usize,
    insert_until: f64,
}
impl Paper {
    fn new(p: Pose) -> Self {
        Self {
            p: [
                Channel::new(p.x),
                Channel::new(p.y),
                Channel::new(p.z),
                Channel::new(p.r),
                Channel::new(p.s),
                Channel::new(0.),
                Channel::new(1.),
            ],
            outside: false,
            out: p,
            order: 0,
            insert_until: 0.,
        }
    }
    fn pose(&self) -> Pose {
        Pose {
            x: self.p[0].value,
            y: self.p[1].value,
            z: self.p[2].value,
            r: self.p[3].value,
            s: self.p[4].value,
        }
    }
}
struct Drag {
    index: usize,
    down: (f32, f32),
    grab: (f32, f32),
    position: (f32, f32),
    samples: Vec<(f64, f32, f32)>,
    active: bool,
    scale: f32,
}
fn velocity(samples: &[(f64, f32, f32)]) -> (f32, f32) {
    match (samples.first(), samples.last()) {
        (Some(a), Some(b)) if samples.len() > 1 => {
            let dt = (b.0 - a.0).max(0.016) as f32;
            ((b.1 - a.1) / dt, (b.2 - a.2) / dt)
        }
        _ => (0., 0.),
    }
}
#[derive(Clone, Default)]
struct TextGeometry {
    width: f32,
    contours: Vec<Vec<(f32, f32)>>,
}
fn text_geometry(text: &str, font_size: f32) -> TextGeometry {
    let family = if cfg!(target_os = "windows") {
        "Microsoft YaHei"
    } else {
        "Noto Sans CJK SC"
    };
    with_face(family, 600, |face| {
        let k = font_size / face.units_per_em() as f32;
        let mut g = TextGeometry::default();
        for ch in text.chars().take(160) {
            let glyph = face.glyph_index(ch).unwrap_or(ttf_parser::GlyphId(0));
            for path in Outline::glyph(face, glyph).contours {
                g.contours.push(
                    path.points
                        .iter()
                        .map(|p| (g.width + p.x * k, p.y * k))
                        .collect(),
                );
            }
            g.width += face
                .glyph_hor_advance(glyph)
                .unwrap_or(face.units_per_em() / 2) as f32
                * k;
        }
        Ok(g)
    })
    .unwrap_or_default()
}
struct State {
    open: bool,
    phase: Phase,
    previous: Phase,
    changed: f64,
    last: f64,
    front: Channel,
    rx: Channel,
    ry: Channel,
    squash: Channel,
    hovered: bool,
    pointer: (f32, f32),
    hovered_item: Option<usize>,
    focus: Option<usize>,
    handle: FocusHandle,
    item_handles: Vec<FocusHandle>,
    papers: Vec<Paper>,
    drag: Option<Drag>,
    pressed: bool,
    drop_count: usize,
    intro_start: Option<f64>,
    intro_done: bool,
    visible: bool,
    bounds: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    geometry_key: Vec<SharedString>,
    geometry: Option<Arc<Vec<TextGeometry>>>,
    generation: u64,
}
impl State {
    fn new(open: bool, cx: &mut App) -> Self {
        Self {
            open,
            phase: Phase::Rest,
            previous: Phase::Rest,
            changed: 0.,
            last: 0.,
            front: Channel::new(0.),
            rx: Channel::new(0.),
            ry: Channel::new(0.),
            squash: Channel::new(1.),
            hovered: false,
            pointer: (0., 0.),
            hovered_item: None,
            focus: None,
            handle: cx.focus_handle().tab_index(0).tab_stop(true),
            item_handles: Vec::new(),
            papers: Vec::new(),
            drag: None,
            pressed: false,
            drop_count: 0,
            intro_start: None,
            intro_done: false,
            visible: false,
            bounds: Bounds::default(),
            clip: Bounds::default(),
            geometry_key: Vec::new(),
            geometry: None,
            generation: 0,
        }
    }
    fn phase(&self, c: &FolderConfig, now: f64) -> Phase {
        if self.open {
            Phase::Open
        } else if self
            .drag
            .as_ref()
            .is_some_and(|d| d.active && self.over_folder(d.position, c))
            || self.papers.iter().any(|p| p.insert_until > now)
        {
            Phase::Receive
        } else if c.peek && self.hovered && !self.drag.as_ref().is_some_and(|d| d.active) {
            Phase::Peek
        } else {
            Phase::Rest
        }
    }
    fn over_folder(&self, p: (f32, f32), c: &FolderConfig) -> bool {
        let g = Geometry::new(c, 0., false);
        let shift = if g.book {
            g.w / 2. * (-self.front.value / 180.).clamp(0., 1.)
        } else {
            0.
        };
        let left = if g.book && self.front.value < -90. {
            shift - g.w
        } else {
            shift
        };
        p.0 >= left && p.0 <= shift + g.w && p.1 >= 0. && p.1 <= g.total()
    }
    fn tick(
        &mut self,
        now: f64,
        c: &FolderConfig,
        g: Geometry,
        reduced: bool,
        count: usize,
    ) -> bool {
        let first = self.papers.is_empty();
        let phase = self.phase(c, now);
        let dt = if self.last <= 0. {
            1. / 60.
        } else {
            (now - self.last).clamp(0., 0.05) as f32
        };
        self.last = now;
        while self.papers.len() < count {
            self.papers.push(Paper::new(place(
                self.papers.len(),
                count,
                Phase::Rest,
                c,
                g,
                None,
            )));
        }
        self.papers.truncate(count);
        if self.drag.as_ref().is_some_and(|d| d.index >= count) {
            self.drag = None;
        }
        if self
            .focus
            .is_some_and(|i| i >= count || (!self.open && !self.papers[i].outside))
        {
            self.focus = None;
        }
        if phase != self.phase {
            self.previous = self.phase;
            self.phase = phase;
            self.changed = now;
        }
        if reduced || !c.intro {
            self.intro_done = true;
        }
        if !self.intro_done && self.visible && self.intro_start.is_none() {
            self.intro_start = Some(now);
        }
        let intro_t = self
            .intro_start
            .map_or(0., |start| ((now - start) as f32).max(0.));
        let inside = self.papers.iter().filter(|p| !p.outside).count();
        let close_at = (0.16 + inside as f32 * 0.085 + 0.3) / c.speed;
        if !self.intro_done
            && (intro_t > close_at + 1. / c.speed || self.open || self.drag.is_some())
        {
            self.intro_done = true;
        }
        let staged = !self.intro_done;
        let elapsed = (now - self.changed).max(0.) as f32;
        let closing_delay = if self.previous == Phase::Open && phase != Phase::Open {
            (if g.book { 0.1 } else { 0.06 } + 0.035 * inside as f32) / c.speed
        } else {
            0.
        };
        let front_phase = if elapsed < closing_delay && !reduced {
            self.previous
        } else {
            phase
        };
        let angle = match front_phase {
            Phase::Open => {
                if g.book {
                    -180.
                } else {
                    -64.
                }
            }
            Phase::Receive => {
                if g.book {
                    -24.
                } else {
                    -30.
                }
            }
            Phase::Peek => {
                if g.book {
                    -13.
                } else {
                    -15.
                }
            }
            Phase::Rest => 0.,
        };
        let target = if staged && intro_t < close_at {
            if g.book { -150. } else { -42. }
        } else {
            angle
        };
        let zeta = 1. - 0.72 * c.bounce;
        let front_omega = std::f32::consts::TAU * if g.book { 1.55 } else { 2. } * c.speed;
        let omega = std::f32::consts::TAU * 2.1 * c.speed;
        let soft = std::f32::consts::TAU * 1.6 * c.speed;
        if first {
            self.front.snap(if staged { target } else { angle });
        }
        let mut busy = (staged && self.visible) || elapsed < closing_delay;
        busy |= self.front.step(target, front_omega, zeta, dt, reduced);
        if self.front.value > 0. {
            self.front.value = -self.front.value;
            self.front.velocity *= -(0.2 + 0.35 * c.bounce);
        }
        if g.book && self.front.value < -180. {
            self.front.value = -360. - self.front.value;
            self.front.velocity *= -(0.2 + 0.35 * c.bounce);
        }
        busy |= self.rx.step(
            if self.hovered && !reduced {
                -self.pointer.1 * 8. * c.tilt
            } else {
                0.
            },
            soft,
            1.,
            dt,
            reduced,
        );
        busy |= self.ry.step(
            if self.hovered && !reduced {
                self.pointer.0 * 10. * c.tilt
            } else {
                0.
            },
            soft,
            1.,
            dt,
            reduced,
        );
        busy |= self.squash.step(
            if self.pressed { 0.975 } else { 1. },
            std::f32::consts::TAU * 3.2,
            0.6,
            dt,
            reduced,
        );
        let mut rank = 0;
        for (index, paper) in self.papers.iter_mut().enumerate() {
            let inside_rank = rank;
            if !paper.outside {
                rank += 1;
            }
            let opening = phase == Phase::Open && self.previous != Phase::Open;
            let order = if opening && g.book {
                inside.saturating_sub(1 + inside_rank)
            } else {
                inside_rank
            };
            let delay = if reduced {
                0.
            } else if opening {
                (if g.book { 0.16 } else { 0.05 }
                    + order as f32 * if g.book { 0.055 } else { 0.045 })
                    / c.speed
            } else {
                order as f32 * 0.03 / c.speed
            };
            let active = if elapsed < delay {
                self.previous
            } else {
                phase
            };
            let mut target = place(
                inside_rank,
                inside,
                active,
                c,
                g,
                self.hovered.then_some((self.pointer.0 + 1.) / 2. * g.w),
            );
            let mut lift = if active == Phase::Open { 0.2 } else { 0. };
            let mut alpha = 1.;
            let mut follow = false;
            if self.focus == Some(index) {
                target = Pose {
                    x: g.w / 2.,
                    y: if g.book {
                        g.tab_h + g.h / 2.
                    } else {
                        g.tab_h + g.h * 0.36
                    },
                    z: 0.,
                    r: 0.,
                    s: (g.total() * 1.18 / g.doc_h).clamp(1.2, 2.2),
                };
                lift = 2.4;
            } else if let Some(drag) = &self.drag
                && drag.index == index
                && drag.active
            {
                let (vx, _) = velocity(&drag.samples);
                target = Pose {
                    x: drag.position.0 + drag.grab.0,
                    y: drag.position.1 + drag.grab.1,
                    z: 0.,
                    r: (vx * 0.012).clamp(-14., 14.),
                    s: drag.scale * 1.05,
                };
                lift = 1.4;
                follow = true;
            } else if paper.outside {
                target = paper.out;
                lift = if self.hovered_item == Some(index) {
                    1.
                } else {
                    0.15
                };
            } else if staged
                && intro_t
                    < (0.16 + inside.saturating_sub(1 + inside_rank) as f32 * 0.085) / c.speed
            {
                if g.book {
                    target.s *= 1.12;
                } else {
                    target.y -= g.h * 0.8 + g.doc_h * 0.5;
                }
                target.r += if inside_rank % 2 == 1 { 9. } else { -7. };
                alpha = 0.;
            } else if paper.insert_until > now {
                if g.book {
                    target.x = target.x.max(g.w + g.doc_w * 0.54 * target.s);
                } else {
                    target.y = target
                        .y
                        .min(g.front_top - g.doc_h * target.s / 2. - 8. * g.scale);
                }
                busy = true;
            } else if active == Phase::Open && self.hovered_item == Some(index) {
                target.y -= 6. * g.scale;
                target.r *= 0.2;
                target.s *= 1.05;
                lift = 1.;
            }
            let values = [
                target.x, target.y, target.z, target.r, target.s, lift, alpha,
            ];
            if first {
                paper.p = values.map(Channel::new);
            }
            if !paper.outside && elapsed < delay {
                busy = true;
            }
            for (i, (channel, target)) in paper.p.iter_mut().zip(values).enumerate() {
                let frequency = if i == 6 {
                    std::f32::consts::TAU * 3. * c.speed
                } else if follow {
                    std::f32::consts::TAU * 5.
                } else {
                    omega
                };
                busy |= channel.step(
                    target,
                    frequency,
                    if i == 6 {
                        1.
                    } else if follow {
                        0.78
                    } else {
                        zeta
                    },
                    dt,
                    reduced,
                );
            }
            // flap 内页不可穿透底部；拖出/放大页不受口袋约束。
            if !g.book && !paper.outside && !follow && self.focus != Some(index) {
                let theta = paper.p[3].value.to_radians();
                let reach = (g.doc_w * theta.sin().abs() + g.doc_h * theta.cos().abs())
                    * paper.p[4].value
                    / 2.;
                let floor = g.total() - 2. * g.scale - reach;
                if paper.p[1].value > floor {
                    paper.p[1].value = floor;
                    if paper.p[1].velocity > 0. {
                        paper.p[1].velocity *= -0.25;
                    }
                }
            }
        }
        busy || self.drag.as_ref().is_some_and(|d| d.active)
    }
}

/// 列主序与上游 matrix3d 相同；投影中心是文件夹中心，不是每个纸张自己的中心。
#[derive(Clone, Copy)]
struct Mat([f32; 16]);
impl Mat {
    fn identity() -> Self {
        Self([
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ])
    }
    fn then(self, rhs: Self) -> Self {
        let mut out = [0.; 16];
        for col in 0..4 {
            for row in 0..4 {
                out[col * 4 + row] = (0..4)
                    .map(|k| self.0[k * 4 + row] * rhs.0[col * 4 + k])
                    .sum();
            }
        }
        Self(out)
    }
    fn shift(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::identity();
        m.0[12] = x;
        m.0[13] = y;
        m.0[14] = z;
        m
    }
    fn scale(k: f32) -> Self {
        let mut m = Self::identity();
        m.0[0] = k;
        m.0[5] = k;
        m
    }
    fn x(deg: f32) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        Self([1., 0., 0., 0., 0., c, s, 0., 0., -s, c, 0., 0., 0., 0., 1.])
    }
    fn y(deg: f32) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        Self([c, 0., -s, 0., 0., 1., 0., 0., s, 0., c, 0., 0., 0., 0., 1.])
    }
    fn z(deg: f32) -> Self {
        let (s, c) = deg.to_radians().sin_cos();
        Self([c, s, 0., 0., -s, c, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.])
    }
    fn project(self, p: (f32, f32), g: Geometry) -> (f32, f32) {
        let m = self.0;
        let x = m[0] * p.0 + m[4] * p.1 + m[12];
        let y = m[1] * p.0 + m[5] * p.1 + m[13];
        let z = m[2] * p.0 + m[6] * p.1 + m[14];
        let origin = (g.w / 2., g.tab_h + g.h / 2.);
        let k = 1. / (1. - z / (g.w.max(g.h) * 5.)).max(0.1);
        (origin.0 + (x - origin.0) * k, origin.1 + (y - origin.1) * k)
    }
}
#[derive(Clone)]
struct DrawPaper {
    index: usize,
    matrix: Mat,
    layer: usize,
    alpha: f32,
    lift: f32,
}
struct Scene {
    back: Mat,
    front: Mat,
    papers: Vec<DrawPaper>,
    front_layer: usize,
    appear: f32,
}
fn scene(s: &State, g: Geometry, now: f64, c: &FolderConfig) -> Scene {
    let unfold = if g.book {
        (-s.front.value / 180.).clamp(0., 1.)
    } else {
        0.
    };
    let shift = g.w / 2. * unfold;
    let pivot = (g.w / 2., g.tab_h + g.h / 2.);
    let appear = if s.intro_done {
        1.
    } else {
        1. - (1. - ((now - s.intro_start.unwrap_or(now)) as f32 / (0.34 / c.speed)).clamp(0., 1.))
            .powi(3)
    };
    let desk = Mat::shift(pivot.0, pivot.1, 0.)
        .then(Mat::x(s.rx.value))
        .then(Mat::y(s.ry.value))
        .then(Mat::scale(s.squash.value * (0.94 + 0.06 * appear)))
        .then(Mat::shift(-pivot.0, -pivot.1, 0.));
    let back = desk.then(Mat::shift(shift, 0., 0.));
    let front = if g.book {
        back.then(Mat::shift(0., g.front_top, 2. * g.scale * (1. - unfold)))
            .then(Mat::y(s.front.value))
    } else {
        back.then(Mat::shift(0., g.total(), 2. * g.scale))
            .then(Mat::x(s.front.value))
            .then(Mat::shift(0., -g.front_h, 0.))
    };
    let mut rank = 0;
    let mut papers = Vec::new();
    for (index, p) in s.papers.iter().enumerate() {
        let pose = p.pose();
        let layer = if s.focus == Some(index) {
            90
        } else if s
            .drag
            .as_ref()
            .is_some_and(|d| d.index == index && d.active)
            || p.insert_until > now
        {
            80
        } else if p.outside {
            50 + p.order
        } else if s.open && s.hovered_item == Some(index) {
            30
        } else {
            10 + s.papers.len() - rank
        };
        if !p.outside {
            rank += 1;
        }
        papers.push(DrawPaper {
            index,
            matrix: desk
                .then(Mat::shift(
                    pose.x,
                    pose.y,
                    3. * g.scale + pose.z + p.p[5].value * 26. * g.scale,
                ))
                .then(Mat::z(pose.r))
                .then(Mat::scale(pose.s))
                .then(Mat::shift(-g.doc_w / 2., -g.doc_h / 2., 0.)),
            layer,
            alpha: p.p[6].value.clamp(0., 1.),
            lift: p.p[5].value.max(0.),
        });
    }
    papers.sort_by_key(|p| p.layer);
    Scene {
        back,
        front,
        papers,
        front_layer: if g.book && s.front.value < -90. {
            3
        } else {
            40
        },
        appear,
    }
}
fn polygon_contains(poly: &[(f32, f32)], p: (f32, f32)) -> bool {
    let mut inside = false;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
    }
    inside
}
fn rect_points(w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    let r = r.max(0.).min(w / 2.).min(h / 2.);
    let mut pts = Vec::with_capacity(36);
    for (x, y, start) in [
        (w - r, r, -90_f32),
        (w - r, h - r, 0.),
        (r, h - r, 90.),
        (r, r, 180.),
    ] {
        for i in 0..=8 {
            let a = (start + i as f32 * 90. / 8.).to_radians();
            pts.push((x + a.cos() * r, y + a.sin() * r));
        }
    }
    pts
}
fn back_points(g: Geometry) -> Vec<(f32, f32)> {
    let mut pts = rect_points(g.w, g.h, g.r)
        .into_iter()
        .map(|(x, y)| (x, y + g.tab_h))
        .collect::<Vec<_>>();
    // Book 的书脊为直角；右侧保留圆角，路径仍顺时针。
    if g.book {
        for p in &mut pts {
            if p.0 <= g.r && p.1 <= g.tab_h + g.r {
                *p = (0., g.tab_h);
            } else if p.0 <= g.r && p.1 >= g.total() - g.r {
                *p = (0., g.total());
            }
        }
    }
    let mut tab = vec![(g.tab_x - g.shoulder, g.tab_h)];
    for (a, b, c, d) in [
        (
            (g.tab_x - g.shoulder, g.tab_h),
            (g.tab_x, g.tab_h),
            (g.tab_x, 0.),
            (g.tab_x + g.shoulder, 0.),
        ),
        (
            (g.tab_x + g.tab_w - g.shoulder, 0.),
            (g.tab_x + g.tab_w, 0.),
            (g.tab_x + g.tab_w, g.tab_h),
            (g.tab_x + g.tab_w + g.shoulder, g.tab_h),
        ),
    ] {
        for i in 0..=12 {
            let t = i as f32 / 12.;
            let u = 1. - t;
            tab.push((
                u.powi(3) * a.0 + 3. * u * u * t * b.0 + 3. * u * t * t * c.0 + t.powi(3) * d.0,
                u.powi(3) * a.1 + 3. * u * u * t * b.1 + 3. * u * t * t * c.1 + t.powi(3) * d.1,
            ));
        }
    }
    // 原 rect 从右上角开始：tab 放在最后一段 top 边，然后回到右上角。
    pts.extend(tab);
    pts
}
fn hit_item(s: &State, c: &FolderConfig, g: Geometry, p: (f32, f32), now: f64) -> Option<usize> {
    let sc = scene(s, g, now, c);
    let front = rect_points(g.w, g.front_h, g.r)
        .into_iter()
        .map(|p| sc.front.project(p, g))
        .collect::<Vec<_>>();
    for paper in sc.papers.iter().rev() {
        if !s.open && !s.papers[paper.index].outside && s.focus != Some(paper.index) {
            continue;
        }
        if paper.layer < sc.front_layer && polygon_contains(&front, p) {
            continue;
        }
        let points = rect_points(g.doc_w, g.doc_h, 7. * g.scale)
            .into_iter()
            .map(|p| paper.matrix.project(p, g))
            .collect::<Vec<_>>();
        if polygon_contains(&points, p) {
            return Some(paper.index);
        }
    }
    None
}
fn change_open(
    state: &SharedState,
    next: bool,
    controlled: bool,
    cb: &Option<OpenHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = {
        let mut s = state.borrow_mut();
        let changed = s.open != next;
        if !controlled {
            s.open = next;
        }
        changed
    };
    if changed {
        if let Some(cb) = cb {
            cb(&next, window, cx);
        }
        window.refresh();
    }
}
fn select_item(
    state: &SharedState,
    index: usize,
    c: &FolderConfig,
    items: &[FolderItem],
    cb: &Option<ItemHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    if index >= items.len() {
        return;
    }
    {
        let mut s = state.borrow_mut();
        if !s.open && !s.papers[index].outside {
            return;
        }
        if c.zoom_on_click {
            s.focus = if s.focus == Some(index) {
                None
            } else {
                Some(index)
            };
        }
    }
    if let Some(cb) = cb {
        cb(
            &FolderSelection {
                item: items[index].clone(),
                index,
            },
            window,
            cx,
        );
    }
    window.refresh();
}
#[allow(clippy::too_many_arguments)]
fn release(
    state: &SharedState,
    c: &FolderConfig,
    items: &[FolderItem],
    cb: &Option<DropHandler>,
    position: (f32, f32),
    now: f64,
    window: &mut Window,
    cx: &mut App,
) {
    let result = {
        let mut s = state.borrow_mut();
        s.pressed = false;
        let Some(mut drag) = s.drag.take() else {
            return;
        };
        drag.position = position;
        if !drag.active {
            return;
        }
        let inside = s.over_folder(position, c);
        let g = Geometry::new(c, 0., false);
        let offset = g.offset();
        let (vx, vy) = velocity(&drag.samples);
        s.drop_count += 1;
        let order = s.drop_count;
        let clip = s.clip;
        let root = s.bounds;
        let p = &mut s.papers[drag.index];
        if inside {
            let entering = p.outside;
            p.outside = false;
            p.insert_until = if entering && !is_reduced_motion(cx) {
                now + 0.24 / c.speed as f64
            } else {
                0.
            };
        } else {
            let margin_x = g.doc_w * drag.scale * 0.54 + 8. * g.scale;
            let margin_y = g.doc_h * drag.scale * 0.54 + 8. * g.scale;
            let left = f32::from(clip.origin.x - root.origin.x) - offset.0 + margin_x;
            let top = f32::from(clip.origin.y - root.origin.y) - offset.1 + margin_y;
            let right = f32::from(clip.right() - root.origin.x) - offset.0 - margin_x;
            let bottom = f32::from(clip.bottom() - root.origin.y) - offset.1 - margin_y;
            p.outside = true;
            p.order = order;
            p.out = Pose {
                x: (position.0 + drag.grab.0 + vx.clamp(-2400., 2400.) * 0.09)
                    .clamp(left, right.max(left)),
                y: (position.1 + drag.grab.1 + vy.clamp(-2400., 2400.) * 0.09)
                    .clamp(top, bottom.max(top)),
                z: 0.,
                r: (p.p[3].value * 0.5
                    + vx.clamp(-2400., 2400.) * 0.003
                    + DROP_TURN[drag.index % 6] * 0.6)
                    .clamp(-12., 12.),
                s: drag.scale,
            };
        }
        Some((drag.index, inside))
    };
    if let Some((index, inside)) = result
        && let Some(cb) = cb
    {
        cb(
            &FolderDrop {
                item: items[index].clone(),
                index,
                inside,
            },
            window,
            cx,
        );
    }
    window.refresh();
}

#[derive(IntoElement)]
pub struct Folder {
    id: ElementId,
    items: Vec<FolderItem>,
    label: SharedString,
    config: FolderConfig,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenHandler>,
    on_item_click: Option<ItemHandler>,
    on_item_drop: Option<DropHandler>,
}
impl Folder {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: ["Brand guidelines", "Launch plan", "Moodboard"]
                .into_iter()
                .map(FolderItem::from)
                .collect(),
            label: "".into(),
            config: FolderConfig::default(),
            open: None,
            default_open: false,
            on_open_change: None,
            on_item_click: None,
            on_item_drop: None,
        }
    }
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<FolderItem>>) -> Self {
        let items: Vec<_> = items.into_iter().take(MAX_ITEMS).map(Into::into).collect();
        if !items.is_empty() {
            self.items = items;
        }
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn config(mut self, config: FolderConfig) -> Self {
        self.config = config;
        self
    }
    pub fn open(mut self, value: bool) -> Self {
        self.open = Some(value);
        self
    }
    pub fn default_open(mut self, value: bool) -> Self {
        self.default_open = value;
        self
    }
    pub fn on_open_change(mut self, cb: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(cb));
        self
    }
    pub fn on_item_click(
        mut self,
        cb: impl Fn(&FolderSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(cb));
        self
    }
    pub fn on_item_drop(
        mut self,
        cb: impl Fn(&FolderDrop, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_drop = Some(Rc::new(cb));
        self
    }
}
impl RenderOnce for Folder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = self.config.sanitized();
        let now = motion_now(cx);
        let reduced = is_reduced_motion(cx);
        let state = window
            .use_keyed_state(
                ElementId::NamedChild(self.id.clone().into(), "folder-state".into()),
                cx,
                |_, cx| {
                    Rc::new(RefCell::new(State::new(
                        self.open.unwrap_or(self.default_open),
                        cx,
                    )))
                },
            )
            .read(cx)
            .clone();
        let key: Vec<_> = std::iter::once(self.label.clone())
            .chain(
                self.items
                    .iter()
                    .flat_map(|i| [i.title.clone(), i.description.clone()]),
            )
            .collect();
        if state.borrow().geometry_key != key {
            let mut s = state.borrow_mut();
            s.geometry_key = key.clone();
            s.geometry = None;
            s.generation += 1;
            let generation = s.generation;
            drop(s);
            let target = state.clone();
            let job = cx.background_executor().spawn(async move {
                Arc::new(
                    key.iter()
                        .enumerate()
                        .map(|(i, t)| {
                            text_geometry(
                                t,
                                if i == 0 {
                                    10.5
                                } else if i % 2 == 1 {
                                    11.
                                } else {
                                    9.
                                },
                            )
                        })
                        .collect::<Vec<_>>(),
                )
            });
            window
                .spawn(cx, async move |cx| {
                    let geometry = job.await;
                    let _ = cx.update(|window, _| {
                        let mut s = target.borrow_mut();
                        if s.generation == generation {
                            s.geometry = Some(geometry);
                            window.refresh();
                        }
                    });
                })
                .detach();
        }
        let texts = state.borrow().geometry.clone();
        let label_w = texts.as_ref().map_or(0., |v| v[0].width * c.size);
        let g = Geometry::new(&c, label_w, !self.label.is_empty());
        let (workspace_w, workspace_h) = g.workspace();
        let offset = g.offset();
        {
            let mut s = state.borrow_mut();
            if let Some(open) = self.open {
                s.open = open;
            }
            while s.item_handles.len() < self.items.len() {
                s.item_handles
                    .push(cx.focus_handle().tab_index(0).tab_stop(true));
            }
            let active = s.tick(now, &c, g, reduced, self.items.len());
            if active && s.visible {
                window.request_animation_frame();
            }
        }
        let controlled = self.open.is_some();
        let items = Rc::new(self.items);
        let sc = {
            let s = state.borrow();
            scene(&s, g, now, &c)
        };
        let images: Vec<_> = items
            .iter()
            .map(|i| i.image.as_ref().and_then(|src| load_image(src, window, cx)))
            .collect();
        let focus = state.borrow().handle.clone();
        let open = state.borrow().open;
        // 透明原生按钮负责键盘与可访问性；鼠标由同一 canvas 的投影命中检测，避免 AABB 假命中。
        let trigger_state = state.clone();
        let cb = self.on_open_change.clone();
        let trigger_mode = c.open_on;
        let mut elements = vec![
            BaseButton::new(ElementId::NamedChild(
                self.id.clone().into(),
                "trigger".into(),
            ))
            .accessibility_label(if self.label.is_empty() {
                SharedString::from("Folder")
            } else {
                format!("{} folder", self.label).into()
            })
            .track_focus(&focus)
            .aria_expanded(open)
            .on_click(move |event, window, cx| {
                if matches!(event, ClickEvent::Mouse(_)) {
                    return;
                }
                if trigger_state.borrow_mut().focus.take().is_some() {
                    window.refresh();
                    return;
                }
                if trigger_mode == FolderOpenOn::Click {
                    let next = !trigger_state.borrow().open;
                    change_open(&trigger_state, next, controlled, &cb, window, cx);
                }
            })
            .absolute()
            .left(px(offset.0))
            .top(px(offset.1))
            .w(px(g.w))
            .h(px(g.total()))
            .into_any_element(),
        ];
        for paper in &sc.papers {
            let index = paper.index;
            if !open && !state.borrow().papers[index].outside {
                continue;
            }
            let corners = rect_points(g.doc_w, g.doc_h, 0.)
                .into_iter()
                .map(|p| paper.matrix.project(p, g))
                .collect::<Vec<_>>();
            let (x0, y0, x1, y1) = aabb(&corners);
            let click_state = state.clone();
            let click_items = items.clone();
            let config = c.clone();
            let cb = self.on_item_click.clone();
            let handle = state.borrow().item_handles[index].clone();
            elements.push(
                BaseButton::new(ElementId::NamedChild(
                    self.id.clone().into(),
                    format!("item-{index}").into(),
                ))
                .accessibility_label(if items[index].alt.is_empty() {
                    items[index].title.clone()
                } else {
                    items[index].alt.clone()
                })
                .track_focus(&handle)
                .on_click(move |event, window, cx| {
                    if !matches!(event, ClickEvent::Mouse(_)) {
                        select_item(&click_state, index, &config, &click_items, &cb, window, cx);
                    }
                })
                .absolute()
                .left(px(offset.0 + x0))
                .top(px(offset.1 + y0))
                .w(px((x1 - x0).max(1.)))
                .h(px((y1 - y0).max(1.)))
                .into_any_element(),
            );
        }
        let key_state = state.clone();
        let key_cb = self.on_open_change.clone();
        let close_on_outside = c.close_on_outside_click;
        let paint_state = state.clone();
        let bounds_state = state.clone();
        let event_c = c.clone();
        let event_items = items.clone();
        let event_open = self.on_open_change.clone();
        let event_click = self.on_item_click.clone();
        let event_drop = self.on_item_drop.clone();
        div()
            .id(self.id)
            .test_support()
            .role(Role::Group)
            .aria_label(self.label)
            .relative()
            .flex_none()
            .w(px(workspace_w))
            .h(px(workspace_h))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    let focused = key_state.borrow_mut().focus.take().is_some();
                    key_state.borrow_mut().drag = None;
                    if !focused && close_on_outside {
                        change_open(&key_state, false, controlled, &key_cb, window, cx);
                    }
                    window.refresh();
                    cx.stop_propagation();
                }
            })
            .children(elements)
            .child(
                canvas(
                    move |bounds, window, _| {
                        let mut s = bounds_state.borrow_mut();
                        s.bounds = bounds;
                        s.clip = bounds.intersect(&window.content_mask().bounds);
                        let folder_bounds = gpui_kit::bounds(
                            point(
                                bounds.origin.x + px(offset.0),
                                bounds.origin.y + px(offset.1),
                            ),
                            size(px(g.w), px(g.total())),
                        );
                        let visible = !folder_bounds
                            .intersect(&window.content_mask().bounds)
                            .is_empty();
                        if visible && !s.visible {
                            window.request_animation_frame();
                        }
                        s.visible = visible;
                    },
                    move |bounds, _, window, _| {
                        let origin = (
                            f32::from(bounds.origin.x) + offset.0,
                            f32::from(bounds.origin.y) + offset.1,
                        );
                        paint_folder(
                            &sc,
                            g,
                            &c,
                            origin,
                            texts.as_deref(),
                            &items,
                            &images,
                            window,
                        );
                        let st = paint_state.clone();
                        let config = event_c.clone();
                        let cb = event_open.clone();
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                            if !phase.capture() {
                                return;
                            }
                            let mut s = st.borrow_mut();
                            let p = (
                                f32::from(e.position.x - s.bounds.origin.x) - offset.0,
                                f32::from(e.position.y - s.bounds.origin.y) - offset.1,
                            );
                            let now = motion_now(cx);
                            let old = s.hovered;
                            let old_item = s.hovered_item;
                            let in_clip = s.clip.contains(&e.position);
                            let hit = if in_clip {
                                hit_item(&s, &config, g, p, now)
                            } else {
                                None
                            };
                            let over = in_clip && (s.over_folder(p, &config) || hit.is_some());
                            s.hovered = over;
                            s.hovered_item = hit;
                            s.pointer = (
                                (p.0 / g.w * 2. - 1.).clamp(-1.5, 1.5),
                                (p.1 / g.total() * 2. - 1.).clamp(-1.5, 1.5),
                            );
                            let dragging = s.drag.is_some();
                            if let Some(d) = s.drag.as_mut()
                                && e.pressed_button == Some(MouseButton::Left)
                            {
                                d.active |=
                                    config.draggable && (p.0 - d.down.0).hypot(p.1 - d.down.1) > 4.;
                                d.position = p;
                                d.samples.push((now, p.0, p.1));
                                while d.samples.len() > 2 && now - d.samples[0].0 > 0.1 {
                                    d.samples.remove(0);
                                }
                            }
                            if s.drag.as_ref().is_some_and(|d| d.active) {
                                s.focus = None;
                            }
                            if e.pressed_button != Some(MouseButton::Left) && dragging {
                                s.drag = None;
                                s.pressed = false;
                            }
                            let needs_refresh = dragging || over || old != over || old_item != hit;
                            let hover_change =
                                config.open_on == FolderOpenOn::Hover && old != over && !dragging;
                            drop(s);
                            if hover_change {
                                change_open(&st, over, controlled, &cb, window, cx);
                            }
                            if needs_refresh {
                                window.refresh();
                            }
                        });
                        let st = paint_state.clone();
                        let config = event_c.clone();
                        let cb = event_open.clone();
                        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                            if !phase.capture() || e.button != MouseButton::Left {
                                return;
                            }
                            let now = motion_now(cx);
                            let mut s = st.borrow_mut();
                            let p = (
                                f32::from(e.position.x - s.bounds.origin.x) - offset.0,
                                f32::from(e.position.y - s.bounds.origin.y) - offset.1,
                            );
                            let in_clip = s.clip.contains(&e.position);
                            let hit = if in_clip {
                                hit_item(&s, &config, g, p, now)
                            } else {
                                None
                            };
                            let over = in_clip && s.over_folder(p, &config);
                            if let Some(index) = hit {
                                let pose = s.papers[index].pose();
                                let handle = s.item_handles[index].clone();
                                s.drag = Some(Drag {
                                    index,
                                    down: p,
                                    grab: (pose.x - p.0, pose.y - p.1),
                                    position: p,
                                    samples: vec![(now, p.0, p.1)],
                                    active: false,
                                    scale: pose.s,
                                });
                                drop(s);
                                window.focus(&handle, cx);
                                window.refresh();
                            } else if over {
                                s.pressed = true;
                                let handle = s.handle.clone();
                                drop(s);
                                window.focus(&handle, cx);
                                window.refresh();
                            } else {
                                let focused = s.focus.take().is_some();
                                drop(s);
                                if config.close_on_outside_click {
                                    change_open(&st, false, controlled, &cb, window, cx);
                                }
                                if focused {
                                    window.refresh();
                                }
                            }
                        });
                        let st = paint_state.clone();
                        let config = event_c.clone();
                        let items = event_items.clone();
                        let cb_open = event_open.clone();
                        let cb_click = event_click.clone();
                        let cb_drop = event_drop.clone();
                        window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
                            if !phase.capture() || e.button != MouseButton::Left {
                                return;
                            }
                            let now = motion_now(cx);
                            let (p, drag, pressed, over) = {
                                let s = st.borrow();
                                let p = (
                                    f32::from(e.position.x - s.bounds.origin.x) - offset.0,
                                    f32::from(e.position.y - s.bounds.origin.y) - offset.1,
                                );
                                (
                                    p,
                                    s.drag.as_ref().map(|d| (d.index, d.active)),
                                    s.pressed,
                                    s.clip.contains(&e.position) && s.over_folder(p, &config),
                                )
                            };
                            if let Some((index, active)) = drag {
                                if active && config.draggable {
                                    release(&st, &config, &items, &cb_drop, p, now, window, cx);
                                } else {
                                    st.borrow_mut().drag = None;
                                    if !active
                                        && hit_item(&st.borrow(), &config, g, p, now) == Some(index)
                                    {
                                        select_item(
                                            &st, index, &config, &items, &cb_click, window, cx,
                                        );
                                    }
                                    window.refresh();
                                }
                            } else if pressed && over {
                                let focused = st.borrow_mut().focus.take().is_some();
                                if !focused && config.open_on == FolderOpenOn::Click {
                                    let next = !st.borrow().open;
                                    change_open(&st, next, controlled, &cb_open, window, cx);
                                }
                            }
                            st.borrow_mut().pressed = false;
                            window.refresh();
                        });
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}
fn aabb(points: &[(f32, f32)]) -> (f32, f32, f32, f32) {
    points.iter().fold(
        (
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ),
        |(l, t, r, b), &(x, y)| (l.min(x), t.min(y), r.max(x), b.max(y)),
    )
}
fn load_image(source: &ImageSource, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    match source {
        ImageSource::Resource(r) => window
            .use_asset::<ImgResourceLoader>(r, cx)
            .and_then(Result::ok),
        ImageSource::Render(i) => Some(i.clone()),
        ImageSource::Image(i) => i.clone().use_render_image(window, cx),
        ImageSource::Custom(f) => f(window, cx).and_then(Result::ok),
    }
}
fn mix(c: Hsla, target: u32, t: f32) -> Hsla {
    let a: gpui_kit::Rgba = c.into();
    let b: gpui_kit::Rgba = gpui_kit::rgb(target);
    gpui_kit::Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: c.a,
    }
    .into()
}
fn alpha(mut c: Hsla, a: f32) -> Hsla {
    c.a *= a.clamp(0., 1.);
    c
}
fn paint_path(
    points: impl IntoIterator<Item = (f32, f32)>,
    m: Mat,
    g: Geometry,
    origin: (f32, f32),
    color: Hsla,
    window: &mut Window,
) {
    if color.a <= 0.002 {
        return;
    }
    let mut path = PathBuilder::fill();
    for (i, p) in points.into_iter().enumerate() {
        let p = m.project(p, g);
        let p = point(px(origin.0 + p.0), px(origin.1 + p.1));
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
#[allow(clippy::too_many_arguments)]
fn paint_text(
    text: &TextGeometry,
    at: (f32, f32),
    max_w: f32,
    k: f32,
    m: Mat,
    g: Geometry,
    origin: (f32, f32),
    color: Hsla,
    window: &mut Window,
) {
    let k = k.min(max_w / text.width.max(1.));
    let mut path = PathBuilder::fill();
    for contour in &text.contours {
        for (i, &(x, y)) in contour.iter().enumerate() {
            let p = m.project((at.0 + x * k, at.1 + y * k), g);
            let p = point(px(origin.0 + p.0), px(origin.1 + p.1));
            if i == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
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
    sc: &Scene,
    g: Geometry,
    c: &FolderConfig,
    origin: (f32, f32),
    texts: Option<&Vec<TextGeometry>>,
    items: &[FolderItem],
    images: &[Option<Arc<RenderImage>>],
    window: &mut Window,
) {
    let opacity = sc.appear;
    let black = gpui_kit::rgb(0x000000).into();
    let white = gpui_kit::rgb(0xffffff).into();
    let ground = if c.theme == FolderTheme::Light {
        0.12
    } else {
        0.25
    };
    for i in (0..5).rev() {
        let pad = i as f32 * 3. * g.scale;
        paint_path(
            rect_points(g.w + pad * 2., g.h * 0.13 + pad, 12. * g.scale)
                .into_iter()
                .map(|(x, y)| (x - pad, y + g.total() - g.h * 0.045)),
            sc.back,
            g,
            origin,
            alpha(black, ground / 5. * opacity),
            window,
        );
    }
    if sc.front_layer < 4 {
        paint_front(sc, g, c, origin, window);
    }
    paint_path(
        back_points(g),
        sc.back,
        g,
        origin,
        alpha(mix(c.color, 0, 0.16), opacity),
        window,
    );
    if let Some(text) = texts.and_then(|t| t.first()) {
        let k = g.scale.min((g.tab_w - 14. * g.scale) / text.width.max(1.));
        let rgb: gpui_kit::Rgba = c.color.into();
        let ink = if 0.2126 * rgb.r + 0.7152 * rgb.g + 0.0722 * rgb.b > 0.6 {
            black
        } else {
            white
        };
        paint_text(
            text,
            (g.tab_x + (g.tab_w - text.width * k) / 2., g.tab_h * 0.7),
            g.tab_w - 14. * g.scale,
            k,
            sc.back,
            g,
            origin,
            alpha(ink, opacity),
            window,
        );
    }
    let mut front_painted = sc.front_layer < 4;
    for p in &sc.papers {
        if !front_painted && p.layer > sc.front_layer {
            paint_front(sc, g, c, origin, window);
            front_painted = true;
        }
        let a = p.alpha * opacity;
        if a <= 0.005 {
            continue;
        }
        let m = p.matrix;
        for i in (0..3).rev() {
            let pad = (i as f32 + 1.) * (1. + p.lift * 2.) * g.scale;
            paint_path(
                rect_points(
                    g.doc_w + pad * 2.,
                    g.doc_h + pad * 2.,
                    (7. * g.scale + pad).max(0.),
                )
                .into_iter()
                .map(|(x, y)| (x - pad, y - pad + 2. * g.scale)),
                m,
                g,
                origin,
                alpha(black, 0.025 * a),
                window,
            );
        }
        paint_path(
            rect_points(g.doc_w, g.doc_h, 7. * g.scale),
            m,
            g,
            origin,
            alpha(c.paper_color, a),
            window,
        );
        if let Some(image) = images.get(p.index).and_then(Option::as_ref) {
            paint_photo(image, m, g, origin, window);
        } else {
            let ink = mix(c.paper_color, 0, 0.11);
            let strong = mix(c.paper_color, 0, 0.28);
            let text_color = mix(c.paper_color, 0, 0.72);
            if let Some(text) = texts.and_then(|t| t.get(1 + p.index * 2)) {
                paint_text(
                    text,
                    (13. * g.scale, 24. * g.scale),
                    g.doc_w - 26. * g.scale,
                    g.scale,
                    m,
                    g,
                    origin,
                    alpha(text_color, a),
                    window,
                );
            }
            let has_description = !items[p.index].description.is_empty();
            if has_description && let Some(text) = texts.and_then(|t| t.get(2 + p.index * 2)) {
                paint_text(
                    text,
                    (13. * g.scale, 38. * g.scale),
                    g.doc_w - 26. * g.scale,
                    g.scale,
                    m,
                    g,
                    origin,
                    alpha(strong, a),
                    window,
                );
            }
            let mut y = if has_description { 48. } else { 36. } * g.scale;
            for fraction in [0.92, 0.84, 0.88] {
                paint_path(
                    rect_points(
                        (g.doc_w - 26. * g.scale) * fraction,
                        4. * g.scale,
                        2. * g.scale,
                    )
                    .into_iter()
                    .map(|(x, v)| (x + 13. * g.scale, y + v)),
                    m,
                    g,
                    origin,
                    alpha(ink, a),
                    window,
                );
                y += 10. * g.scale;
            }
            let block_h = (g.doc_h - y - 32. * g.scale).clamp(0., 40. * g.scale);
            paint_path(
                rect_points(g.doc_w - 26. * g.scale, block_h, 5. * g.scale)
                    .into_iter()
                    .map(|(x, v)| (x + 13. * g.scale, y + v)),
                m,
                g,
                origin,
                alpha(ink, a * 0.75),
                window,
            );
            y += block_h + 9. * g.scale;
            for fraction in [0.8, 0.62] {
                if y + 4. * g.scale < g.doc_h - 6. * g.scale {
                    paint_path(
                        rect_points(
                            (g.doc_w - 26. * g.scale) * fraction,
                            4. * g.scale,
                            2. * g.scale,
                        )
                        .into_iter()
                        .map(|(x, v)| (x + 13. * g.scale, y + v)),
                        m,
                        g,
                        origin,
                        alpha(ink, a),
                        window,
                    );
                }
                y += 10. * g.scale;
            }
        }
    }
    if !front_painted {
        paint_front(sc, g, c, origin, window);
    }
}
fn paint_front(sc: &Scene, g: Geometry, c: &FolderConfig, origin: (f32, f32), window: &mut Window) {
    let glass = c.variant == FolderVariant::Glass && sc.front_layer > 4;
    // 分条构成连续渐变；glass 让真实内页透过，不用不透明的假纸张替身。
    let n = 32;
    for i in 0..n {
        let y = g.front_h * i as f32 / n as f32;
        let h = g.front_h / n as f32 + 0.3;
        let r = g.r;
        let inset = |y: f32| {
            let d = if y < r {
                r - y
            } else if y > g.front_h - r {
                y - (g.front_h - r)
            } else {
                0.
            };
            r - (r * r - d * d).max(0.).sqrt()
        };
        let top = inset(y);
        let bottom = inset((y + h).min(g.front_h));
        let t = i as f32 / (n - 1) as f32;
        let tone = match c.variant {
            FolderVariant::Matte => c.color,
            _ => {
                if sc.front_layer < 4 {
                    mix(c.color, 0, 0.08 + 0.08 * t)
                } else if t < 0.48 {
                    mix(c.color, 0xffffff, 0.12 * (1. - t / 0.48))
                } else {
                    mix(c.color, 0, 0.06 * (t - 0.48) / 0.52)
                }
            }
        };
        let opacity = if glass { 0.22 + c.frost * 0.16 } else { 1. };
        paint_path(
            [
                (top, y),
                (g.w - top, y),
                (g.w - bottom, (y + h).min(g.front_h)),
                (bottom, (y + h).min(g.front_h)),
            ],
            sc.front,
            g,
            origin,
            alpha(tone, opacity * sc.appear),
            window,
        );
    }
    if glass {
        let mut path = PathBuilder::stroke(px(g.scale));
        for (i, p) in rect_points(g.w, g.front_h, g.r).into_iter().enumerate() {
            let p = sc.front.project(p, g);
            let p = point(px(origin.0 + p.0), px(origin.1 + p.1));
            if i == 0 {
                path.move_to(p);
            } else {
                path.line_to(p);
            }
        }
        path.close();
        if let Ok(path) = path.build() {
            window.paint_path(
                path,
                alpha(gpui_kit::rgb(0xffffff).into(), 0.48 * sc.appear),
            );
        }
        paint_path(
            [
                (g.r, 2. * g.scale),
                (g.w - g.r, 2. * g.scale),
                (g.w * 0.65, g.front_h * 0.4),
                (g.r, g.front_h * 0.14),
            ],
            sc.front,
            g,
            origin,
            alpha(gpui_kit::rgb(0xffffff).into(), 0.09 * sc.appear),
            window,
        );
    }
}
fn paint_photo(
    image: &Arc<RenderImage>,
    m: Mat,
    g: Geometry,
    origin: (f32, f32),
    window: &mut Window,
) {
    if image.frame_count() == 0 {
        return;
    }
    let sz = image.size(0);
    let iw = sz.width.0 as f32;
    let ih = sz.height.0 as f32;
    if iw <= 0. || ih <= 0. {
        return;
    }
    let w = g.doc_w - 10. * g.scale;
    let h = g.doc_h - 10. * g.scale;
    let ratio = (w / iw).max(h / ih);
    let content_w = iw * ratio;
    let content_h = ih * ratio;
    // GPUI paint_image 没有透视变换：对 8×12 小块做局部仿射采样，保留 object-fit:cover。
    for row in 0..12 {
        for col in 0..8 {
            let x = 5. * g.scale + w * col as f32 / 8.;
            let y = 5. * g.scale + h * row as f32 / 12.;
            let tw = w / 8.;
            let th = h / 12.;
            let points =
                [(x, y), (x + tw, y), (x + tw, y + th), (x, y + th)].map(|p| m.project(p, g));
            let (l, t, r, b) = aabb(&points);
            let sx = (r - l) / tw;
            let sy = (b - t) / th;
            let tile = bounds(
                point(px(origin.0 + l), px(origin.1 + t)),
                size(px((r - l).max(0.1)), px((b - t).max(0.1))),
            );
            let full = bounds(
                point(
                    px(origin.0 + l - ((content_w - w) / 2. + x - 5. * g.scale) * sx),
                    px(origin.1 + t - ((content_h - h) / 2. + y - 5. * g.scale) * sy),
                ),
                size(px(content_w * sx), px(content_h * sy)),
            );
            let _ = window.paint_image(tile, full, Corners::default(), image.clone(), 0, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        Context, Render, TestAppContext,
        test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    };
    use std::cell::Cell;

    struct Host {
        changes: Rc<Cell<usize>>,
        clicks: Rc<Cell<usize>>,
        controlled: bool,
    }
    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let changes = self.changes.clone();
            let clicks = self.clicks.clone();
            let folder = Folder::new("folder-test")
                .label("Projects")
                .items(["Brand guidelines", "Launch plan"])
                .config(FolderConfig {
                    intro: false,
                    tilt: 0.,
                    ..Default::default()
                })
                .on_open_change(move |_, _, _| changes.set(changes.get() + 1))
                .on_item_click(move |e, _, _| {
                    assert_eq!(e.index, 0);
                    clicks.set(clicks.get() + 1);
                });
            div().child(if self.controlled {
                folder.open(false)
            } else {
                folder
            })
        }
    }
    #[gpui_kit::test]
    fn folder_native_open_select_and_zoom(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let changes = Rc::new(Cell::new(0));
        let clicks = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Host {
            changes: changes.clone(),
            clicks: clicks.clone(),
            controlled: false,
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            let root = window.find("folder-test").bounds();
            let g = Geometry::new(&FolderConfig::default(), 0., false);
            let o = g.offset();
            let trigger = point(
                root.origin.x + px(o.0 + g.w / 2.),
                root.origin.y + px(o.1 + g.total() - 20.),
            );
            window.pointer_down(trigger, MouseButton::Left, cx);
            window.pointer_up(trigger, MouseButton::Left, cx);
            window.render_frame(cx);
            assert_eq!(changes.get(), 1);
            let item = window.find_by_label("Brand guidelines");
            assert_eq!(item.role(), Some(Role::Button));
            let p = item.bounds().center();
            window.pointer_down(p, MouseButton::Left, cx);
            window.pointer_up(p, MouseButton::Left, cx);
            window.render_frame(cx);
            assert_eq!(clicks.get(), 1);
            assert_eq!(changes.get(), 1);
            window.key_down("escape", false, cx);
            window.render_frame(cx);
            assert_eq!(changes.get(), 1); // 第一次 Escape 只退放大。
            window.key_down("escape", false, cx);
            window.render_frame(cx);
            assert_eq!(changes.get(), 2);
        });
    }
    #[gpui_kit::test]
    fn folder_controlled_and_reduced_state(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let c = FolderConfig {
                intro: false,
                ..Default::default()
            };
            let g = Geometry::new(&c, 0., false);
            let mut s = State::new(false, cx);
            s.tick(1., &c, g, true, 3);
            assert_eq!(s.front.value, 0.);
            s.open = true;
            s.tick(2., &c, g, true, 3);
            assert_eq!(s.front.value, -64.);
            s.hovered = true;
            s.pointer = (1., 1.);
            s.tick(2.5, &c, g, true, 3);
            assert_eq!(s.rx.value, 0.);
            assert_eq!(s.ry.value, 0.);
            s.open = false;
            s.hovered = false;
            s.tick(3., &c, g, true, 3);
            assert_eq!(s.front.value, 0.);
            s.drag = Some(Drag {
                index: 2,
                down: (0., 0.),
                grab: (0., 0.),
                position: (0., 0.),
                samples: Vec::new(),
                active: true,
                scale: 1.,
            });
            s.tick(4., &c, g, true, 1);
            assert!(s.drag.is_none());
            let shared = Rc::new(RefCell::new(s));
            // 不需要窗口就能验证受控状态没有被直接改写的基础条件。
            assert!(!shared.borrow().open);
        });
    }

    #[gpui_kit::test]
    fn folder_controlled_click_only_emits(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let changes = Rc::new(Cell::new(0));
        let clicks = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Host {
            changes: changes.clone(),
            clicks,
            controlled: true,
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            let b = window.find("folder-test").bounds();
            let g = Geometry::new(&FolderConfig::default(), 0., false);
            let o = g.offset();
            let p = point(
                b.origin.x + px(o.0 + g.w / 2.),
                b.origin.y + px(o.1 + g.total() - 20.),
            );
            for _ in 0..2 {
                window.pointer_down(p, MouseButton::Left, cx);
                window.pointer_up(p, MouseButton::Left, cx);
                window.render_frame(cx);
            }
            assert_eq!(changes.get(), 2); // 两次都请求 true，内部不能擅自切换为已开。
        });
    }
    #[gpui_kit::test]
    fn folder_drop_out_and_return_report_inside(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
        });
        let (_, cx) = cx.add_window_view(|_, _| Host {
            changes: Rc::new(Cell::new(0)),
            clicks: Rc::new(Cell::new(0)),
            controlled: false,
        });
        cx.update(|window, cx| {
            let config = FolderConfig {
                intro: false,
                ..Default::default()
            };
            let g = Geometry::new(&config, 0., false);
            let mut s = State::new(true, cx);
            s.tick(1., &config, g, true, 3);
            let (w, h) = g.workspace();
            s.bounds = bounds(point(px(0.), px(0.)), size(px(w), px(h)));
            s.clip = s.bounds;
            let state = Rc::new(RefCell::new(s));
            let items = vec![FolderItem::new("a"); 3];
            let drops = Rc::new(RefCell::new(Vec::new()));
            let sink = drops.clone();
            let cb: Option<DropHandler> =
                Some(Rc::new(move |e, _, _| sink.borrow_mut().push(e.inside)));
            for position in [(-60., 40.), (g.w / 2., g.total() / 2.)] {
                state.borrow_mut().drag = Some(Drag {
                    index: 0,
                    down: (0., 0.),
                    grab: (0., 0.),
                    position,
                    samples: Vec::new(),
                    active: true,
                    scale: 0.8,
                });
                release(&state, &config, &items, &cb, position, 2., window, cx);
            }
            assert_eq!(&*drops.borrow(), &[false, true]);
            assert!(!state.borrow().papers[0].outside);
        });
    }
    #[test]
    fn folder_source_geometry_and_tab_bounds() {
        for mode in [FolderMode::Flap, FolderMode::Book] {
            for tab in [
                FolderTabPosition::Left,
                FolderTabPosition::Center,
                FolderTabPosition::Right,
            ] {
                let c = FolderConfig {
                    mode,
                    tab_position: tab,
                    ..Default::default()
                };
                let g = Geometry::new(&c, 10000., true);
                assert!(g.tab_x >= 0.);
                assert!(g.tab_x + g.tab_w <= g.w);
                assert_eq!(g.w, if mode == FolderMode::Book { 180. } else { 224. });
                assert_eq!(
                    g.total(),
                    if mode == FolderMode::Book { 252. } else { 196. }
                );
            }
        }
    }
    #[test]
    fn folder_all_layouts_are_finite() {
        for mode in [FolderMode::Flap, FolderMode::Book] {
            for layout in [FolderLayout::Spread, FolderLayout::Stack, FolderLayout::Row] {
                let c = FolderConfig {
                    mode,
                    layout,
                    ..Default::default()
                };
                let g = Geometry::new(&c, 0., false);
                for count in 1..=6 {
                    for rank in 0..count {
                        for phase in [Phase::Rest, Phase::Peek, Phase::Receive, Phase::Open] {
                            let p = place(rank, count, phase, &c, g, Some(g.w / 2.));
                            assert!(p.x.is_finite() && p.y.is_finite() && p.s > 0.);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn folder_book_cover_really_flips() {
        let g = Geometry::new(
            &FolderConfig {
                mode: FolderMode::Book,
                ..Default::default()
            },
            0.,
            false,
        );
        let left = Mat::y(-180.).project((g.w, 0.), g);
        assert!((left.0 + g.w).abs() < 0.001);
        let edge = Mat::y(-90.).project((g.w, 0.), g);
        assert_ne!(left.0, edge.0);
    }
    #[test]
    fn folder_invalid_numbers_are_sanitized() {
        let c = FolderConfig {
            size: f32::NAN,
            bounce: 100.,
            speed: 0.,
            frost: -1.,
            tilt: f32::INFINITY,
            ..Default::default()
        }
        .sanitized();
        assert_eq!(c.size, 1.);
        assert_eq!(c.speed, 0.2);
        assert_eq!(c.bounce, 1.);
        assert_eq!(c.frost, 0.);
        assert_eq!(c.tilt, 0.5);
    }
    #[test]
    fn folder_polygon_rejects_aabb_corner() {
        let p = [(0., 5.), (5., 0.), (10., 5.), (5., 10.)];
        assert!(polygon_contains(&p, (5., 5.)));
        assert!(!polygon_contains(&p, (1., 1.)));
    }
    #[test]
    fn folder_items_are_limited_and_empty_keeps_samples() {
        assert_eq!(
            Folder::new("empty")
                .items(Vec::<FolderItem>::new())
                .items
                .len(),
            3
        );
        assert_eq!(
            Folder::new("six")
                .items((0..20).map(|i| FolderItem::new(i.to_string())))
                .items
                .len(),
            6
        );
    }
}
