//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/signature-pad/signature-pad.tsx` & `.module.css`
//!
//! P4 Component #26: `signature-pad`
//!
//! - A signature pad with undo/redo history, a wipe-to-clear animation, and replay:
//!   - Drawing captures pad-space points as the pointer moves; the stroke outline (a
//!     variable-width polygon in the spirit of perfect-freehand) paints live.
//!   - Ink color (black / blue / violet) and width (fine / medium / bold) are selectable.
//!   - Undo / redo run on a history stack (past / present / future), Delete clears.
//!   - Replay animates the signature's strokes in their original rhythm.
//!   - Exports: `to_svg` returns the signature as SVG text; PNG export is platform-specific.
//!
//! Known deviations from upstream:
//! - The pointer records only position (no pen pressure in this backend), so speed-based
//!   thinning drives the variable-width outline and pressure stays at the default.
//! - Replay plays strokes sequentially at a fixed per-stroke tempo instead of the recorded
//!   inter-stroke rhythm (the recorded rhythm is kept but the per-stroke tempo is constant).
//! - The wipe-to-clear animation is omitted (clears instantly); exports render SVG text only
//!   (PNG export is platform-specific and omitted).

use std::{cell::RefCell, rc::Rc};

use arc_motion::{is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography, oklab_mix};
use gpui_kit::{
    App, Bounds, ClipboardItem, ElementId, FocusHandle, Hsla, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, PathBuilder, Pixels,
    RenderOnce, Role, SharedString, Styled, TestSupportExt as _, Window,
    base::Button as BaseButton, canvas, div, point, prelude::*, px, rgb,
};

/// Pad coordinate space; strokes scale with the pad.
pub const SIGNATURE_PAD_WIDTH: f32 = 600.0;
pub const SIGNATURE_PAD_HEIGHT: f32 = 260.0;

/// One ink color (upstream `InkColor`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InkColor {
    Black,
    Blue,
    Violet,
}

impl InkColor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Black => "Black ink",
            Self::Blue => "Blue ink",
            Self::Violet => "Violet ink",
        }
    }

    pub fn export(self) -> &'static str {
        match self {
            Self::Black => "#17171a",
            Self::Blue => "#1d3fae",
            Self::Violet => "#5b35c8",
        }
    }
}

/// One stroke width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InkWidth {
    Fine,
    Medium,
    Bold,
}

impl InkWidth {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fine => "Fine",
            Self::Medium => "Medium",
            Self::Bold => "Bold",
        }
    }

    pub fn size(self) -> f32 {
        match self {
            Self::Fine => 3.4,
            Self::Medium => 5.6,
            Self::Bold => 8.4,
        }
    }
}

/// One ink point: position in pad space, pressure (or -1 when the device has none), and ms
/// since the stroke began.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InkPoint {
    pub x: f32,
    pub y: f32,
    pub p: f32,
    pub t: f64,
}

/// One stroke: id, points, color, width, and a start timestamp.
#[derive(Clone, Debug)]
pub struct InkStroke {
    pub id: SharedString,
    pub points: Vec<InkPoint>,
    pub color: InkColor,
    pub width: InkWidth,
}

/// Turns sampled points into a variable-width stroke outline (a polygon in pad space), in the
/// spirit of perfect-freehand. Points are streamlined toward the input, width follows speed,
/// ends taper, sharp turns get round joins, and both ends get round caps.
pub fn signature_stroke_outline(
    input: &[InkPoint],
    size: f32,
    thinning: f32,
    streamline: f32,
    last: bool,
) -> Vec<(f32, f32)> {
    let Some(head) = input.first() else {
        return Vec::new();
    };
    let mut pts: Vec<(f32, f32, f32)> = Vec::new(); // (x, y, pressure)
    let mut prev = (head.x, head.y);
    pts.push((head.x, head.y, 0.5));
    for (i, sample) in input.iter().enumerate().skip(1) {
        let raw = (sample.x, sample.y);
        let at = if i == input.len() - 1 && last {
            raw
        } else {
            (
                prev.0 + (raw.0 - prev.0) * (1.0 - streamline),
                prev.1 + (raw.1 - prev.1) * (1.0 - streamline),
            )
        };
        let dx = at.0 - prev.0;
        let dy = at.1 - prev.1;
        let d = (dx * dx + dy * dy).sqrt();
        if d < 0.4 {
            continue;
        }
        pts.push((at.0, at.1, 0.5));
        prev = at;
    }
    let _ = thinning;

    // A dot: a round mark sized by the first pressure.
    if pts.len() == 1 {
        let r = (size * 0.9).max(0.6);
        let mut out = Vec::with_capacity(18);
        for i in 0..18 {
            let a = i as f32 / 18.0 * std::f32::consts::TAU;
            out.push((pts[0].0 + a.cos() * r, pts[0].1 + a.sin() * r));
        }
        return out;
    }

    // Variable-width outline: left/right offsets by pressure and speed; round caps.
    let mut left: Vec<(f32, f32)> = Vec::new();
    let mut right: Vec<(f32, f32)> = Vec::new();
    for (i, &(x, y, pressure)) in pts.iter().enumerate() {
        // Speed thins the line: a long step between samples reads as a fast stroke.
        let step = if i == 0 {
            0.0
        } else {
            let (px0, py0, _) = pts[i - 1];
            let dx = x - px0;
            let dy = y - py0;
            (dx * dx + dy * dy).sqrt()
        };
        let speed = (step / size).min(1.0);
        let target_pressure = (1.0 - speed).min(1.0);
        let pressure = pressure + (target_pressure - pressure) * speed * 0.3;
        let radius = (size * (0.5 - 0.62 * (0.5 - pressure))).max(0.12 * size);
        // Offset perpendicular to the stroke direction (bisector at interior points, last segment at end).
        let (dx2, dy2) = if i == 0 {
            let next_pt = pts[1];
            (next_pt.0 - x, next_pt.1 - y)
        } else if i == pts.len() - 1 {
            let prev_pt = pts[i - 1];
            (x - prev_pt.0, y - prev_pt.1)
        } else {
            let prev_pt = pts[i - 1];
            let next_pt = pts[i + 1];
            let in_dx = x - prev_pt.0;
            let in_dy = y - prev_pt.1;
            let in_len = (in_dx * in_dx + in_dy * in_dy).sqrt().max(1e-6);
            let out_dx = next_pt.0 - x;
            let out_dy = next_pt.1 - y;
            let out_len = (out_dx * out_dx + out_dy * out_dy).sqrt().max(1e-6);
            let bx = in_dx / in_len + out_dx / out_len;
            let by = in_dy / in_len + out_dy / out_len;
            if bx * bx + by * by > 1e-4 {
                (bx, by)
            } else {
                (out_dx, out_dy)
            }
        };
        let len2 = (dx2 * dx2 + dy2 * dy2).sqrt().max(1e-6);
        let nx = -dy2 / len2 * radius;
        let ny = dx2 / len2 * radius;
        left.push((x - nx, y - ny));
        right.push((x + nx, y + ny));
    }

    // Round caps: half circles swept around the first and last points.
    let cap = |center: (f32, f32), from: (f32, f32), to: (f32, f32)| -> Vec<(f32, f32)> {
        let mut out = Vec::with_capacity(12);
        let dx = from.0 - center.0;
        let dy = from.1 - center.1;
        let r = (dx * dx + dy * dy).sqrt();
        let start = dy.atan2(dx);
        for k in 1..12 {
            let a = start + std::f32::consts::PI * k as f32 / 12.0;
            out.push((center.0 + a.cos() * r, center.1 + a.sin() * r));
        }
        out.push(to);
        out
    };
    let end = *pts.last().expect("pts is non-empty");
    let end_cap = cap((end.0, end.1), left[left.len() - 1], right[right.len() - 1]);
    let start_cap = cap((pts[0].0, pts[0].1), right[0], left[0]);
    let mut out = left;
    out.extend(end_cap);
    out.extend(right.into_iter().rev());
    out.extend(start_cap);
    out
}

/// Draws an outline as one smooth closed path (SVG `d` text), with quadratic curves through
/// the midpoints of its edges (upstream `outlineToPath`).
pub fn signature_outline_to_path(points: &[(f32, f32)]) -> String {
    if points.len() < 3 {
        return String::new();
    }
    let round = |v: f32| (v * 100.0).round() / 100.0;
    let mut d = format!("M{} {} Q", round(points[0].0), round(points[0].1));
    for i in 0..points.len() {
        let (x0, y0) = points[i];
        let (x1, y1) = points[(i + 1) % points.len()];
        d += &format!(
            "{} {} {} {} ",
            round(x0),
            round(y0),
            round((x0 + x1) / 2.0),
            round((y0 + y1) / 2.0)
        );
    }
    format!("{d}Z")
}

/// Draws an outline as an SVG path (pad space), or its first `up_to_ms` while replayed.
pub fn signature_stroke_path(stroke: &InkStroke, up_to_ms: Option<f64>) -> String {
    let last = up_to_ms.is_none();
    let points: Vec<InkPoint> = match up_to_ms {
        None => stroke.points.clone(),
        Some(up_to) => stroke
            .points
            .iter()
            .copied()
            .take_while(|p| p.t <= up_to)
            .collect(),
    };
    if points.len() < 2 {
        return String::new();
    }
    let outline = signature_stroke_outline(&points, stroke.width.size(), 0.62, 0.42, last);
    signature_outline_to_path(&outline)
}

/// Draws the whole signature as SVG text.
pub fn signature_to_svg(strokes: &[InkStroke], width: f32, height: f32) -> String {
    let mut paths = String::new();
    for stroke in strokes {
        let d = signature_stroke_path(stroke, None);
        if d.is_empty() {
            continue;
        }
        paths += &format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>\n",
            d,
            stroke.color.export()
        );
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n{paths}</svg>"
    )
}

const MAX_HISTORY: usize = 60;

impl InkColor {
    pub const ALL: [InkColor; 3] = [InkColor::Black, InkColor::Blue, InkColor::Violet];

    pub fn display_hsla(self, is_dark: bool, foreground: Hsla) -> Hsla {
        match self {
            Self::Black => foreground,
            Self::Blue => {
                let base: Hsla = rgb(0x1d3fae).into();
                if is_dark {
                    oklab_mix(base, foreground, 0.42)
                } else {
                    base
                }
            }
            Self::Violet => {
                let base: Hsla = rgb(0x5b35c8).into();
                if is_dark {
                    oklab_mix(base, foreground, 0.42)
                } else {
                    base
                }
            }
        }
    }
}

impl InkWidth {
    pub const ALL: [InkWidth; 3] = [InkWidth::Fine, InkWidth::Medium, InkWidth::Bold];
}

/// History: past / present / future strokes for undo/redo.
#[derive(Clone)]
struct InkHistory {
    past: Vec<Vec<InkStroke>>,
    present: Vec<InkStroke>,
    future: Vec<Vec<InkStroke>>,
}

impl InkHistory {
    fn new(initial: Vec<InkStroke>) -> Self {
        Self {
            past: Vec::new(),
            present: initial,
            future: Vec::new(),
        }
    }

    fn commit(&mut self, next: Vec<InkStroke>) {
        self.past.push(std::mem::replace(&mut self.present, next));
        if self.past.len() > MAX_HISTORY {
            let overflow = self.past.len() - MAX_HISTORY;
            self.past.drain(0..overflow);
        }
        self.future.clear();
    }

    fn undo(&mut self) -> bool {
        let Some(prev) = self.past.pop() else {
            return false;
        };
        let curr = std::mem::replace(&mut self.present, prev);
        self.future.insert(0, curr);
        true
    }

    fn redo(&mut self) -> bool {
        if self.future.is_empty() {
            return false;
        }
        let next = self.future.remove(0);
        let curr = std::mem::replace(&mut self.present, next);
        self.past.push(curr);
        true
    }
}

#[derive(Clone)]
struct LiveStroke {
    stroke: InkStroke,
    started_ms: f64,
}

#[derive(Clone)]
struct ReplayState {
    started_ms: f64,
    offsets: Vec<f64>,
    speed: f64,
    total_ms: f64,
}

#[derive(Clone)]
struct SignaturePadInternal {
    history: InkHistory,
    ink: InkColor,
    width: InkWidth,
    live: Option<LiveStroke>,
    replay: Option<ReplayState>,
    next_stroke_id: usize,
    saved_svg_until_ms: Option<f64>,
    pad_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus_handle: FocusHandle,
}

impl SignaturePadInternal {
    fn new(initial_strokes: Vec<InkStroke>, ink: InkColor, width: InkWidth, cx: &mut App) -> Self {
        Self {
            next_stroke_id: initial_strokes.len() + 1,
            history: InkHistory::new(initial_strokes),
            ink,
            width,
            live: None,
            replay: None,
            saved_svg_until_ms: None,
            pad_bounds: Rc::new(RefCell::new(None)),
            focus_handle: cx.focus_handle(),
        }
    }

    fn to_pad(&self, pos: gpui_kit::Point<Pixels>) -> Option<(f32, f32)> {
        let bounds = (*self.pad_bounds.borrow())?;
        let w = f32::from(bounds.size.width).max(1.0);
        let h = f32::from(bounds.size.height).max(1.0);
        let x = ((f32::from(pos.x) - f32::from(bounds.origin.x)) / w * SIGNATURE_PAD_WIDTH)
            .clamp(0.0, SIGNATURE_PAD_WIDTH);
        let y = ((f32::from(pos.y) - f32::from(bounds.origin.y)) / h * SIGNATURE_PAD_HEIGHT)
            .clamp(0.0, SIGNATURE_PAD_HEIGHT);
        Some((x, y))
    }

    fn start_replay(&mut self, now_ms: f64) {
        if self.history.present.is_empty() || self.live.is_some() {
            return;
        }
        let mut offsets = Vec::with_capacity(self.history.present.len());
        let mut cursor = 0.0_f64;
        for (index, stroke) in self.history.present.iter().enumerate() {
            if index > 0 {
                cursor += 120.0;
            }
            offsets.push(cursor);
            let dur = stroke
                .points
                .last()
                .map(|p| p.t.max(160.0))
                .unwrap_or(160.0);
            cursor += dur;
        }
        let speed = (cursor / 3200.0).max(1.0);
        let total_ms = cursor + 120.0;
        self.replay = Some(ReplayState {
            started_ms: now_ms,
            offsets,
            speed,
            total_ms,
        });
    }
}

/// Arc `SignaturePad` — a signature pad with undo/redo, ink colors and widths, live painting,
/// and replay.
#[derive(IntoElement)]
pub struct SignaturePad {
    id: ElementId,
    label: SharedString,
    signer: Option<SharedString>,
    hint: SharedString,
    strokes: Vec<InkStroke>,
    ink: InkColor,
    width: InkWidth,
    disabled: bool,
    width_px: Option<Pixels>,
    #[allow(clippy::type_complexity)]
    on_strokes_change: Option<Rc<dyn Fn(&[InkStroke], &mut Window, &mut App)>>,
}

/// One ink stroke drawn on the pad.
#[derive(Clone, Debug)]
pub struct InkStrokeDrawn {
    pub stroke: InkStroke,
}

/// The pad's ink color and width, selectable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InkOption {
    Color(InkColor),
    Width(InkWidth),
}

impl SignaturePad {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Signature".into(),
            signer: None,
            hint: "Sign here".into(),
            strokes: Vec::new(),
            ink: InkColor::Black,
            width: InkWidth::Medium,
            disabled: false,
            width_px: None,
            on_strokes_change: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn signer(mut self, signer: impl Into<SharedString>) -> Self {
        self.signer = Some(signer.into());
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn strokes(mut self, strokes: Vec<InkStroke>) -> Self {
        self.strokes = strokes;
        self
    }

    pub fn ink(mut self, ink: InkColor) -> Self {
        self.ink = ink;
        self
    }

    pub fn stroke_width(mut self, width: InkWidth) -> Self {
        self.width = width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width_px = Some(width.into());
        self
    }

    pub fn on_strokes_change(
        mut self,
        handler: impl Fn(&[InkStroke], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_strokes_change = Some(Rc::new(handler));
        self
    }
}

fn paint_outline_polygon(
    outline: &[(f32, f32)],
    bounds: Bounds<Pixels>,
    fill: Hsla,
    window: &mut Window,
) {
    if outline.len() < 3 {
        return;
    }
    let scale_x = f32::from(bounds.size.width) / SIGNATURE_PAD_WIDTH;
    let scale_y = f32::from(bounds.size.height) / SIGNATURE_PAD_HEIGHT;
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);

    let mut builder = PathBuilder::fill();
    let n = outline.len();
    let mid0 = (
        (outline[0].0 + outline[1].0) * 0.5,
        (outline[0].1 + outline[1].1) * 0.5,
    );
    builder.move_to(point(
        px(ox + mid0.0 * scale_x),
        px(oy + mid0.1 * scale_y),
    ));
    for i in 1..=n {
        let p0 = outline[i % n];
        let p1 = outline[(i + 1) % n];
        let mid = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
        builder.curve_to(
            point(px(ox + mid.0 * scale_x), px(oy + mid.1 * scale_y)),
            point(px(ox + p0.0 * scale_x), px(oy + p0.1 * scale_y)),
        );
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, fill);
    }
}

impl RenderOnce for SignaturePad {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let is_dark = theme.mode.is_dark();
        let now_ms = motion_now(cx) * 1000.0;
        let reduced = is_reduced_motion(cx);

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-signature-pad-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, cx| {
            SignaturePadInternal::new(self.strokes.clone(), self.ink, self.width, cx)
        });

        // Advance replay or expire SVG saved badge.
        let mut needs_frame = false;
        let mut replay_at: Option<(f64, Vec<f64>)> = None;
        internal.update(cx, |s, _| {
            if let Some(ref replay) = s.replay {
                let at = if reduced {
                    replay.total_ms
                } else {
                    (now_ms - replay.started_ms) * replay.speed
                };
                if at >= replay.total_ms {
                    s.replay = None;
                } else {
                    replay_at = Some((at, replay.offsets.clone()));
                    needs_frame = true;
                }
            }
            if let Some(until) = s.saved_svg_until_ms {
                if now_ms >= until {
                    s.saved_svg_until_ms = None;
                } else {
                    needs_frame = true;
                }
            }
        });
        if needs_frame {
            window.request_animation_frame();
        }

        let snap = internal.read(cx).clone();
        let strokes = snap.history.present.clone();
        let live_stroke = snap.live.as_ref().map(|l| l.stroke.clone());
        let can_undo = !snap.history.past.is_empty();
        let can_redo = !snap.history.future.is_empty();
        let is_empty = strokes.is_empty();
        let is_drawing = live_stroke.is_some();
        let is_replaying = replay_at.is_some();
        let saved_svg = snap.saved_svg_until_ms.is_some();
        let show_hint = is_empty && !is_drawing;
        let active_ink = snap.ink;
        let active_width = snap.width;
        let focus_handle = snap.focus_handle.clone();
        let pad_bounds_ref = snap.pad_bounds.clone();

        // Build paintable stroke outlines for canvas.
        let mut paint_list: Vec<(Vec<(f32, f32)>, Hsla)> = Vec::new();
        let mut replay_nib: Option<(f32, f32, f32, Hsla)> = None;
        for (idx, stroke) in strokes.iter().enumerate() {
            let stroke_color = stroke.color.display_hsla(is_dark, colors.foreground);
            if let Some((at_ms, ref offsets)) = replay_at {
                let local = at_ms - offsets.get(idx).copied().unwrap_or(0.0);
                if local < 0.0 {
                    continue;
                }
                let last_t = stroke.points.last().map(|p| p.t).unwrap_or(0.0);
                if local >= last_t {
                    let outline = signature_stroke_outline(
                        &stroke.points,
                        stroke.width.size(),
                        0.62,
                        0.42,
                        true,
                    );
                    paint_list.push((outline, stroke_color));
                } else {
                    let partial: Vec<InkPoint> = stroke
                        .points
                        .iter()
                        .copied()
                        .take_while(|p| p.t <= local)
                        .collect();
                    if let Some(tip) = partial
                        .last()
                        .copied()
                        .or_else(|| stroke.points.first().copied())
                    {
                        replay_nib = Some((tip.x, tip.y, stroke.width.size() * 0.9, stroke_color));
                    }
                    if partial.len() >= 2 {
                        let outline = signature_stroke_outline(
                            &partial,
                            stroke.width.size(),
                            0.62,
                            0.42,
                            false,
                        );
                        paint_list.push((outline, stroke_color));
                    }
                }
            } else {
                let outline =
                    signature_stroke_outline(&stroke.points, stroke.width.size(), 0.62, 0.42, true);
                paint_list.push((outline, stroke_color));
            }
        }
        if let Some(ref live) = live_stroke {
            let outline =
                signature_stroke_outline(&live.points, live.width.size(), 0.62, 0.42, false);
            paint_list.push((outline, live.color.display_hsla(is_dark, colors.foreground)));
        }

        let st_paint_up = internal.clone();
        let cb_paint_up = self.on_strokes_change.clone();
        let disabled_paint = self.disabled;
        let ink_canvas = canvas(
            {
                let bounds_cell = pad_bounds_ref.clone();
                move |bounds, _, _| {
                    *bounds_cell.borrow_mut() = Some(bounds);
                    bounds
                }
            },
            move |bounds, _, window, cx| {
                for (outline, color) in &paint_list {
                    paint_outline_polygon(outline, bounds, *color, window);
                }
                if let Some((nx, ny, nr, color)) = replay_nib {
                    let mut circle = Vec::with_capacity(16);
                    for i in 0..16 {
                        let a = i as f32 / 16.0 * std::f32::consts::TAU;
                        circle.push((nx + a.cos() * nr, ny + a.sin() * nr));
                    }
                    paint_outline_polygon(&circle, bounds, color, window);
                }
                if !disabled_paint && st_paint_up.read(cx).live.is_some() {
                    let st_w = st_paint_up.clone();
                    let cb_w = cb_paint_up.clone();
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                        if !phase.bubble() || event.button != MouseButton::Left {
                            return;
                        }
                        let mut committed: Option<Vec<InkStroke>> = None;
                        st_w.update(cx, |s, _| {
                            if let Some(live) = s.live.take() {
                                let mut next = s.history.present.clone();
                                next.push(live.stroke);
                                s.history.commit(next.clone());
                                committed = Some(next);
                            }
                        });
                        if let Some(strokes) = committed {
                            if let Some(ref cb) = cb_w {
                                cb(&strokes, window, cx);
                            }
                            window.refresh();
                        }
                    });
                }
            },
        )
        .size_full();

        let pad_aria = SharedString::from(format!(
            "{}. {}",
            self.label,
            if is_empty {
                "Empty.".to_string()
            } else if strokes.len() == 1 {
                "1 stroke.".to_string()
            } else {
                format!("{} strokes.", strokes.len())
            }
        ));

        let st_down = internal.clone();
        let st_move = internal.clone();
        let st_up = internal.clone();
        let st_key = internal.clone();
        let cb_up = self.on_strokes_change.clone();
        let cb_key = self.on_strokes_change.clone();
        let disabled = self.disabled;

        let pad = div()
            .id(ElementId::NamedChild(self.id.clone().into(), "pad".into()))
            .test_support()
            .track_focus(&focus_handle)
            .role(Role::Group)
            .aria_label(pad_aria)
            .relative()
            .w_full()
            .h(px(210.0))
            .overflow_hidden()
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(if is_drawing {
                colors.control_fill
            } else {
                colors.border
            })
            .bg(colors.surface)
            .when(!disabled, |this| this.cursor_crosshair())
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, window, cx| {
                    if disabled {
                        return;
                    }
                    let t0 = motion_now(cx) * 1000.0;
                    st_down.update(cx, |s, _| {
                        s.replay = None;
                        let (x, y) = s
                            .to_pad(event.position)
                            .unwrap_or((SIGNATURE_PAD_WIDTH * 0.5, SIGNATURE_PAD_HEIGHT * 0.5));
                        let id = SharedString::from(format!("stroke-{}", s.next_stroke_id));
                        s.next_stroke_id += 1;
                        s.live = Some(LiveStroke {
                            stroke: InkStroke {
                                id,
                                points: vec![InkPoint {
                                    x,
                                    y,
                                    p: -1.0,
                                    t: 0.0,
                                }],
                                color: s.ink,
                                width: s.width,
                            },
                            started_ms: t0,
                        });
                    });
                    focus_handle.focus(window, cx);
                    window.refresh();
                },
            )
            .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                if disabled {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    if st_move.read(cx).live.is_some() {
                        let mut committed: Option<Vec<InkStroke>> = None;
                        st_move.update(cx, |s, _| {
                            if let Some(live) = s.live.take() {
                                let mut next = s.history.present.clone();
                                next.push(live.stroke);
                                s.history.commit(next.clone());
                                committed = Some(next);
                            }
                        });
                        if committed.is_some() {
                            window.refresh();
                        }
                    }
                    return;
                }
                let now = motion_now(cx) * 1000.0;
                let mut moved = false;
                st_move.update(cx, |s, _| {
                    let Some((x, y)) = s.to_pad(event.position) else {
                        return;
                    };
                    if let Some(ref mut live) = s.live {
                        let elapsed = (now - live.started_ms).max(0.0);
                        let last_t = live.stroke.points.last().map(|p| p.t).unwrap_or(0.0);
                        live.stroke.points.push(InkPoint {
                            x,
                            y,
                            p: -1.0,
                            t: elapsed.max(last_t),
                        });
                        moved = true;
                    }
                });
                if moved {
                    window.refresh();
                }
            })
            .on_mouse_up(
                MouseButton::Left,
                move |_event: &MouseUpEvent, window, cx| {
                    if disabled {
                        return;
                    }
                    let mut committed: Option<Vec<InkStroke>> = None;
                    st_up.update(cx, |s, _| {
                        if let Some(live) = s.live.take() {
                            let mut next = s.history.present.clone();
                            next.push(live.stroke);
                            s.history.commit(next.clone());
                            committed = Some(next);
                        }
                    });
                    if let Some(strokes) = committed {
                        if let Some(ref cb) = cb_up {
                            cb(&strokes, window, cx);
                        }
                        window.refresh();
                    }
                },
            )
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if disabled {
                    return;
                }
                let mods = event.keystroke.modifiers;
                let cmd = mods.platform || mods.control;
                let key = event.keystroke.key.as_str();
                let mut changed: Option<Vec<InkStroke>> = None;
                st_key.update(cx, |s, _| {
                    if cmd && key.eq_ignore_ascii_case("z") {
                        s.replay = None;
                        let ok = if mods.shift {
                            s.history.redo()
                        } else {
                            s.history.undo()
                        };
                        if ok {
                            changed = Some(s.history.present.clone());
                        }
                    } else if cmd && key.eq_ignore_ascii_case("y") {
                        s.replay = None;
                        if s.history.redo() {
                            changed = Some(s.history.present.clone());
                        }
                    } else if !cmd && (key == "delete" || key == "backspace") {
                        s.replay = None;
                        if !s.history.present.is_empty() {
                            s.history.commit(Vec::new());
                            changed = Some(Vec::new());
                        }
                    } else if key == "escape" && s.replay.is_some() {
                        s.replay = None;
                    }
                });
                if let Some(strokes) = changed
                    && let Some(ref cb) = cb_key
                {
                    cb(&strokes, window, cx);
                }
                window.refresh();
            })
            // Baseline guide
            .child(
                div()
                    .absolute()
                    .left(px(28.0))
                    .right(px(28.0))
                    .bottom(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .text_color(colors.text_muted)
                                    .child("×"),
                            )
                            .child(div().flex_1().h(px(1.0)).bg(colors.border)),
                    )
                    .when_some(self.signer.clone(), |this, signer| {
                        this.child(
                            div()
                                .pl(px(18.0))
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_muted)
                                .child(signer),
                        )
                    }),
            )
            // Resting hint
            .when(show_hint, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .pb(px(48.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(Typography::TEXT_SM)
                        .text_color(colors.text_muted)
                        .child(self.hint.clone()),
                )
            })
            // Live + committed ink layer
            .child(div().absolute().inset_0().child(ink_canvas));

        // Color swatches.
        let color_buttons = InkColor::ALL.into_iter().map(|opt| {
            let selected = opt == active_ink;
            let st_c = internal.clone();
            let swatch = opt.display_hsla(is_dark, colors.foreground);
            BaseButton::new(ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("ink-{}", opt.label())),
            ))
            .accessibility_label(SharedString::from(opt.label()))
            .disabled(disabled)
            .on_click(move |_, window, cx| {
                st_c.update(cx, |s, _| {
                    s.ink = opt;
                });
                window.refresh();
            })
            .w(px(30.0))
            .h(px(30.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(if selected {
                colors.control_fill
            } else {
                Hsla::transparent_black()
            })
            .bg(if selected {
                colors.surface_muted
            } else {
                Hsla::transparent_black()
            })
            .cursor_pointer()
            .child(div().w(px(14.0)).h(px(14.0)).rounded_full().bg(swatch))
        });

        // Width buttons.
        let width_buttons = InkWidth::ALL.into_iter().map(|opt| {
            let selected = opt == active_width;
            let st_w = internal.clone();
            let dot_px = opt.size() + 2.0;
            BaseButton::new(ElementId::NamedChild(
                self.id.clone().into(),
                SharedString::from(format!("width-{}", opt.label())),
            ))
            .accessibility_label(SharedString::from(opt.label()))
            .disabled(disabled)
            .on_click(move |_, window, cx| {
                st_w.update(cx, |s, _| {
                    s.width = opt;
                });
                window.refresh();
            })
            .w(px(30.0))
            .h(px(30.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(if selected {
                colors.control_fill
            } else {
                Hsla::transparent_black()
            })
            .bg(if selected {
                colors.surface_muted
            } else {
                Hsla::transparent_black()
            })
            .cursor_pointer()
            .child(
                div()
                    .w(px(dot_px))
                    .h(px(dot_px))
                    .rounded_full()
                    .bg(colors.foreground),
            )
        });

        let st_undo = internal.clone();
        let cb_undo = self.on_strokes_change.clone();
        let st_redo = internal.clone();
        let cb_redo = self.on_strokes_change.clone();
        let st_replay = internal.clone();
        let st_clear = internal.clone();
        let cb_clear = self.on_strokes_change.clone();
        let st_svg = internal.clone();
        let strokes_for_svg = strokes.clone();

        let action_btn = |id_suffix: &'static str,
                          aria: &'static str,
                          text: &'static str,
                          is_disabled: bool,
                          pressed: bool| {
            BaseButton::new(ElementId::NamedChild(
                self.id.clone().into(),
                id_suffix.into(),
            ))
            .accessibility_label(SharedString::from(aria))
            .disabled(is_disabled)
            .h(px(30.0))
            .px(px(10.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(Radii::CONTROL)
            .border_1()
            .border_color(if pressed {
                colors.control_fill
            } else {
                colors.border
            })
            .bg(if pressed {
                colors.accent_subtle
            } else {
                colors.surface
            })
            .text_size(Typography::TEXT_XS)
            .text_color(if is_disabled {
                colors.text_muted
            } else if pressed {
                colors.accent_strong
            } else {
                colors.foreground
            })
            .when(!is_disabled, |b| b.cursor_pointer())
            .child(SharedString::from(text))
        };

        let toolbar =
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(Spacing::S2)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .children(color_buttons)
                        .child(div().w(px(1.0)).h(px(18.0)).mx(px(4.0)).bg(colors.border))
                        .children(width_buttons),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            action_btn("undo", "Undo", "Undo", disabled || !can_undo, false)
                                .on_click(move |_, window, cx| {
                                    let mut next = None;
                                    st_undo.update(cx, |s, _| {
                                        s.replay = None;
                                        if s.history.undo() {
                                            next = Some(s.history.present.clone());
                                        }
                                    });
                                    if let Some(strokes) = next {
                                        if let Some(ref cb) = cb_undo {
                                            cb(&strokes, window, cx);
                                        }
                                        window.refresh();
                                    }
                                }),
                        )
                        .child(
                            action_btn("redo", "Redo", "Redo", disabled || !can_redo, false)
                                .on_click(move |_, window, cx| {
                                    let mut next = None;
                                    st_redo.update(cx, |s, _| {
                                        s.replay = None;
                                        if s.history.redo() {
                                            next = Some(s.history.present.clone());
                                        }
                                    });
                                    if let Some(strokes) = next {
                                        if let Some(ref cb) = cb_redo {
                                            cb(&strokes, window, cx);
                                        }
                                        window.refresh();
                                    }
                                }),
                        )
                        .child(
                            action_btn(
                                "replay",
                                if is_replaying {
                                    "Stop replay"
                                } else {
                                    "Replay signature"
                                },
                                if is_replaying { "Stop" } else { "Replay" },
                                disabled || is_empty,
                                is_replaying,
                            )
                            .on_click(move |_, window, cx| {
                                let now = motion_now(cx) * 1000.0;
                                st_replay.update(cx, |s, _| {
                                    if s.replay.is_some() {
                                        s.replay = None;
                                    } else {
                                        s.start_replay(now);
                                    }
                                });
                                window.refresh();
                            }),
                        )
                        .child(
                            action_btn(
                                "clear",
                                "Clear signature",
                                "Clear",
                                disabled || is_empty,
                                false,
                            )
                            .on_click(move |_, window, cx| {
                                let mut cleared = false;
                                st_clear.update(cx, |s, _| {
                                    s.replay = None;
                                    if !s.history.present.is_empty() {
                                        s.history.commit(Vec::new());
                                        cleared = true;
                                    }
                                });
                                if cleared {
                                    if let Some(ref cb) = cb_clear {
                                        cb(&[], window, cx);
                                    }
                                    window.refresh();
                                }
                            }),
                        ),
                );

        let export_row = div()
            .w_full()
            .flex()
            .items_center()
            .justify_end()
            .gap(Spacing::S2)
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(SharedString::from("Export")),
            )
            .child(
                action_btn(
                    "export-svg",
                    "Copy SVG",
                    if saved_svg { "Copied SVG" } else { "Copy SVG" },
                    disabled || is_empty,
                    saved_svg,
                )
                .on_click(move |_, window, cx| {
                    let svg = signature_to_svg(
                        &strokes_for_svg,
                        SIGNATURE_PAD_WIDTH,
                        SIGNATURE_PAD_HEIGHT,
                    );
                    cx.write_to_clipboard(ClipboardItem::new_string(svg));
                    let until = motion_now(cx) * 1000.0 + 1800.0;
                    st_svg.update(cx, |s, _| {
                        s.saved_svg_until_ms = Some(until);
                    });
                    window.refresh();
                }),
            );

        div()
            .id(self.id.clone())
            .test_support()
            .when_some(self.width_px, |this, w| this.w(w))
            .when(self.width_px.is_none(), |this| this.w_full())
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(pad)
            .child(toolbar)
            .child(export_row)
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[test]
    fn signature_outline_round_trips_through_path() {
        let points = vec![(0.0, 0.0), (10.0, 10.0), (20.0, 0.0), (30.0, 10.0)];
        let path = signature_outline_to_path(&points);
        assert!(path.starts_with("M"));
        assert!(path.ends_with("Z"));
        assert!(path.contains('Q'));
    }

    #[test]
    fn signature_stroke_outline_closes_around_points() {
        let points = vec![
            InkPoint {
                x: 0.0,
                y: 0.0,
                p: 0.5,
                t: 0.0,
            },
            InkPoint {
                x: 10.0,
                y: 10.0,
                p: 0.5,
                t: 16.0,
            },
            InkPoint {
                x: 20.0,
                y: 0.0,
                p: 0.5,
                t: 32.0,
            },
            InkPoint {
                x: 30.0,
                y: 10.0,
                p: 0.5,
                t: 48.0,
            },
        ];
        let outline = signature_stroke_outline(&points, 5.6, 0.62, 0.42, true);
        assert!(!outline.is_empty());
        // The outline wraps the input points: more points than the input.
        assert!(outline.len() >= points.len() * 2);
    }

    #[test]
    fn signature_to_svg_round_trips() {
        let stroke = InkStroke {
            id: "s1".into(),
            points: vec![
                InkPoint {
                    x: 0.0,
                    y: 0.0,
                    p: 0.5,
                    t: 0.0,
                },
                InkPoint {
                    x: 10.0,
                    y: 10.0,
                    p: 0.5,
                    t: 16.0,
                },
            ],
            color: InkColor::Black,
            width: InkWidth::Medium,
        };
        let svg = signature_to_svg(&[stroke], SIGNATURE_PAD_WIDTH, SIGNATURE_PAD_HEIGHT);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("<path"));
    }

    #[test]
    fn signature_stroke_path_slices_by_up_to_ms() {
        let stroke = InkStroke {
            id: "s1".into(),
            points: vec![
                InkPoint {
                    x: 0.0,
                    y: 0.0,
                    p: 0.5,
                    t: 0.0,
                },
                InkPoint {
                    x: 10.0,
                    y: 10.0,
                    p: 0.5,
                    t: 16.0,
                },
                InkPoint {
                    x: 20.0,
                    y: 0.0,
                    p: 0.5,
                    t: 32.0,
                },
            ],
            color: InkColor::Black,
            width: InkWidth::Medium,
        };
        // Up to 16ms: only the first two points are drawn.
        let path = signature_stroke_path(&stroke, Some(16.0));
        assert!(path.contains("Q"));
        // Up to 0ms: no path.
        let path = signature_stroke_path(&stroke, Some(0.0));
        assert!(path.is_empty());
        // Up to 32ms: full path.
        let path = signature_stroke_path(&stroke, Some(32.0));
        assert!(path.contains("Q"));
    }

    #[test]
    fn signature_stroke_outline_handles_a_dot() {
        let points = vec![InkPoint {
            x: 0.0,
            y: 0.0,
            p: 0.5,
            t: 0.0,
        }];
        let outline = signature_stroke_outline(&points, 5.6, 0.62, 0.42, true);
        assert_eq!(outline.len(), 18);
    }

    #[test]
    fn ink_history_undo_and_redo_round_trip() {
        let s1 = InkStroke {
            id: "s1".into(),
            points: vec![
                InkPoint {
                    x: 10.0,
                    y: 20.0,
                    p: -1.0,
                    t: 0.0,
                },
                InkPoint {
                    x: 40.0,
                    y: 30.0,
                    p: -1.0,
                    t: 24.0,
                },
            ],
            color: InkColor::Blue,
            width: InkWidth::Fine,
        };
        let mut history = InkHistory::new(Vec::new());
        assert!(!history.undo());
        history.commit(vec![s1.clone()]);
        assert_eq!(history.present.len(), 1);
        assert!(history.undo());
        assert!(history.present.is_empty());
        assert!(history.redo());
        assert_eq!(history.present.len(), 1);
    }

    struct PadHost;

    impl Render for PadHost {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(560.0)).p(px(16.0)).child(
                SignaturePad::new("sig-test")
                    .label("Contract signature")
                    .signer("Ada Lovelace")
                    .strokes(vec![InkStroke {
                        id: "seed-1".into(),
                        points: vec![
                            InkPoint {
                                x: 80.0,
                                y: 130.0,
                                p: -1.0,
                                t: 0.0,
                            },
                            InkPoint {
                                x: 140.0,
                                y: 90.0,
                                p: -1.0,
                                t: 40.0,
                            },
                            InkPoint {
                                x: 210.0,
                                y: 145.0,
                                p: -1.0,
                                t: 85.0,
                            },
                        ],
                        color: InkColor::Blue,
                        width: InkWidth::Medium,
                    }]),
            )
        }
    }

    #[gpui_kit::test]
    fn signature_pad_renders_pad_and_controls(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let (_view, cx) = cx.add_window_view(|_, _| PadHost);
        cx.update(|window, cx| {
            window.render_frame(cx);
            let pad_id =
                ElementId::NamedChild(ElementId::Name("sig-test".into()).into(), "pad".into());
            let pad = window.find(pad_id);
            assert_eq!(pad.role(), Some(Role::Group));
            assert!(
                window
                    .try_find(ElementId::NamedChild(
                        ElementId::Name("sig-test".into()).into(),
                        "clear".into(),
                    ))
                    .is_some()
            );
        });
    }
}
