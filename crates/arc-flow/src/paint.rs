//! 低层绘制：背景点阵、边、箭头、端口。全部在画布局部屏幕坐标中构建路径，
//! 因此描边宽度可独立于缩放控制。

use arc_flow_core::{
    EdgeGeometry, EdgeState, Marker, Vec2, Viewport, dash_polyline, trim_polyline,
};
use gpui_kit::{
    BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Window, point, px, quad, size,
};

use crate::metrics::*;

fn to_window(bounds: &Bounds<Pixels>, p: Vec2) -> gpui_kit::Point<Pixels> {
    point(bounds.origin.x + px(p.x), bounds.origin.y + px(p.y))
}

/// 点阵：屏幕间距过小时按 2 的幂放大，最多绘制可见区域内的点。
pub fn paint_grid(bounds: Bounds<Pixels>, vp: &Viewport, color: Hsla, window: &mut Window) {
    let mut gap = GRID_GAP * vp.zoom;
    while gap < GRID_MIN_SCREEN_GAP {
        gap *= 2.0;
    }
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let start_x = vp.offset.x.rem_euclid(gap);
    let start_y = vp.offset.y.rem_euclid(gap);
    let r = GRID_DOT_RADIUS;
    let mut y = start_y;
    while y < h {
        let mut x = start_x;
        while x < w {
            let origin = to_window(&bounds, Vec2::new(x - r, y - r));
            window.paint_quad(gpui_kit::fill(
                Bounds {
                    origin,
                    size: size(px(r * 2.0), px(r * 2.0)),
                },
                color,
            ));
            x += gap;
        }
        y += gap;
    }
}

pub struct EdgePaint<'a> {
    pub geometry: &'a EdgeGeometry,
    pub state: EdgeState,
    pub marker: Marker,
    pub selected: bool,
    /// 绘入比例（F6），1 为完整。
    pub progress: f32,
    /// 运行中边的虚线相位（屏幕 px，F6）。
    pub dash_phase: f32,
}

pub struct EdgeColors {
    pub idle: Hsla,
    pub selected: Hsla,
    pub active: Hsla,
    pub error: Hsla,
}

fn edge_width(vp: &Viewport) -> f32 {
    (EDGE_WIDTH * vp.zoom).max(EDGE_MIN_SCREEN_WIDTH)
}

fn arrow_length(vp: &Viewport, marker: Marker) -> f32 {
    if marker == Marker::Arrow {
        ARROW_LENGTH * vp.zoom
    } else {
        0.0
    }
}

/// 把完整的边（三次贝塞尔或折线）追加到描边路径；末端收短 `arrow_len`（屏幕 px）给箭头让位。
fn append_edge(
    builder: &mut PathBuilder,
    bounds: &Bounds<Pixels>,
    vp: &Viewport,
    geo: &EdgeGeometry,
    arrow_len: f32,
) {
    let screen = |p: Vec2| to_window(bounds, vp.world_to_screen(p));
    match geo.cubic {
        Some([a, b, c, d]) => {
            let end = d.minus(geo.end_dir.scale(arrow_len / vp.zoom));
            builder.move_to(screen(a));
            builder.cubic_bezier_to(screen(end), screen(b), screen(c));
        }
        None => {
            let n = geo.points.len();
            builder.move_to(screen(geo.points[0]));
            for (i, p) in geo.points.iter().enumerate().skip(1) {
                let p = if i == n - 1 {
                    p.minus(geo.end_dir.scale(arrow_len / vp.zoom))
                } else {
                    *p
                };
                builder.line_to(screen(p));
            }
        }
    }
}

/// 把箭头三角追加到填充路径。
fn append_arrow(
    builder: &mut PathBuilder,
    bounds: &Bounds<Pixels>,
    vp: &Viewport,
    geo: &EdgeGeometry,
    arrow_len: f32,
) {
    let tip = vp.world_to_screen(*geo.points.last().expect("non-empty"));
    let dir = geo.end_dir;
    let normal = Vec2::new(-dir.y, dir.x);
    let base = tip.minus(dir.scale(arrow_len));
    let hw = ARROW_HALF_WIDTH * vp.zoom;
    builder.move_to(to_window(bounds, tip));
    builder.line_to(to_window(bounds, base.plus(normal.scale(hw))));
    builder.line_to(to_window(bounds, base.minus(normal.scale(hw))));
    builder.close();
}

/// 同色同宽的完整边合并成一条描边路径 + 一条箭头填充路径（F8 边批量绘制）。
/// `simplify` 为 LOD 外壳模式：每条边只画两端点之间的直线，省掉曲线细分。
pub fn paint_edge_batch(
    bounds: Bounds<Pixels>,
    vp: &Viewport,
    edges: &[(&EdgeGeometry, Marker)],
    color: Hsla,
    simplify: bool,
    window: &mut Window,
) {
    if edges.is_empty() {
        return;
    }
    if simplify {
        // 直线直接拼成细长四边形填充：同色、同绕向，省掉描边展开（stroke outline）的开销。
        let half = edge_width(vp) / 2.0;
        let mut fill = PathBuilder::fill();
        for (geo, _) in edges {
            let a = vp.world_to_screen(geo.points[0]);
            let b = vp.world_to_screen(*geo.points.last().expect("non-empty"));
            let d = b.minus(a);
            let len = d.length();
            if len < 0.5 {
                continue;
            }
            let n = Vec2::new(-d.y / len * half, d.x / len * half);
            fill.move_to(to_window(&bounds, a.plus(n)));
            fill.line_to(to_window(&bounds, b.plus(n)));
            fill.line_to(to_window(&bounds, b.minus(n)));
            fill.line_to(to_window(&bounds, a.minus(n)));
            fill.close();
        }
        if let Ok(path) = fill.build() {
            window.paint_path(path, color);
        }
        return;
    }
    let mut stroke = PathBuilder::stroke(px(edge_width(vp)));
    let mut arrows = PathBuilder::fill();
    let mut any_arrow = false;
    for (geo, marker) in edges {
        let len = arrow_length(vp, *marker);
        append_edge(&mut stroke, &bounds, vp, geo, len);
        if len > 0.0 {
            append_arrow(&mut arrows, &bounds, vp, geo, len);
            any_arrow = true;
        }
    }
    if let Ok(path) = stroke.build() {
        window.paint_path(path, color);
    }
    if any_arrow && let Ok(path) = arrows.build() {
        window.paint_path(path, color);
    }
}

pub fn paint_edge(
    bounds: Bounds<Pixels>,
    vp: &Viewport,
    edge: &EdgePaint,
    colors: &EdgeColors,
    window: &mut Window,
) {
    let color = match (edge.state, edge.selected) {
        (EdgeState::Error, _) => colors.error,
        (EdgeState::Active, _) => colors.active,
        (_, true) => colors.selected,
        _ => colors.idle,
    };
    let geo = edge.geometry;
    // 箭头占据末端，把线收短到箭头底边，避免线头从箭尖穿出。
    let arrow_len = arrow_length(vp, edge.marker);
    let partial = edge.progress < 1.0;
    let dashed = edge.state == EdgeState::Active;
    let mut builder = PathBuilder::stroke(px(edge_width(vp)));
    if partial || dashed {
        // 在屏幕坐标里按弧长处理，虚线长度不随缩放变化；末端为箭头让位。
        let mut pts: Vec<Vec2> = geo.points.iter().map(|p| vp.world_to_screen(*p)).collect();
        if !partial && arrow_len > 0.0 {
            let last = pts.len() - 1;
            pts[last] = pts[last].minus(geo.end_dir.scale(arrow_len));
        }
        let pieces = if partial {
            vec![trim_polyline(&pts, edge.progress)]
        } else {
            dash_polyline(&pts, ACTIVE_DASH[0], ACTIVE_DASH[1], edge.dash_phase)
        };
        for piece in pieces.iter().filter(|p| p.len() >= 2) {
            builder.move_to(to_window(&bounds, piece[0]));
            for p in &piece[1..] {
                builder.line_to(to_window(&bounds, *p));
            }
        }
    } else {
        append_edge(&mut builder, &bounds, vp, geo, arrow_len);
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
    if arrow_len > 0.0 && !partial {
        let mut arrow = PathBuilder::fill();
        append_arrow(&mut arrow, &bounds, vp, geo, arrow_len);
        if let Ok(path) = arrow.build() {
            window.paint_path(path, color);
        }
    }
}

/// 端口：圆形 quad（底色 + 描边），比路径更省。
pub fn paint_port(
    bounds: Bounds<Pixels>,
    vp: &Viewport,
    anchor: Vec2,
    fill: Hsla,
    stroke: Hsla,
    window: &mut Window,
) {
    let c = vp.world_to_screen(anchor);
    let r = PORT_RADIUS * vp.zoom;
    let origin = to_window(&bounds, Vec2::new(c.x - r, c.y - r));
    window.paint_quad(quad(
        Bounds {
            origin,
            size: size(px(r * 2.0), px(r * 2.0)),
        },
        Corners::all(px(r)),
        fill,
        Edges::all(px((PORT_STROKE * vp.zoom).max(1.0))),
        stroke,
        BorderStyle::Solid,
    ));
}
