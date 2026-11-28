//! 低层绘制：背景点阵、边、箭头、端口。全部在画布局部屏幕坐标中构建路径，
//! 因此描边宽度可独立于缩放控制。

use arc_flow_core::{EdgeGeometry, EdgeState, Marker, Vec2, Viewport};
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
}

pub struct EdgeColors {
    pub idle: Hsla,
    pub selected: Hsla,
    pub active: Hsla,
    pub error: Hsla,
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
    let width = (EDGE_WIDTH * vp.zoom).max(EDGE_MIN_SCREEN_WIDTH);
    let geo = edge.geometry;
    let screen = |p: Vec2| to_window(&bounds, vp.world_to_screen(p));

    // 箭头占据末端，把线收短到箭头底边，避免线头从箭尖穿出。
    let arrow_len = if edge.marker == Marker::Arrow {
        ARROW_LENGTH * vp.zoom
    } else {
        0.0
    };
    let mut builder = PathBuilder::stroke(px(width));
    if edge.state == EdgeState::Active {
        builder = builder.dash_array(&[px(ACTIVE_DASH[0] * vp.zoom), px(ACTIVE_DASH[1] * vp.zoom)]);
    }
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
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }

    if edge.marker == Marker::Arrow {
        let tip = vp.world_to_screen(*geo.points.last().expect("non-empty"));
        let dir = geo.end_dir;
        let normal = Vec2::new(-dir.y, dir.x);
        let base = tip.minus(dir.scale(arrow_len));
        let hw = ARROW_HALF_WIDTH * vp.zoom;
        let mut arrow = PathBuilder::fill();
        arrow.move_to(to_window(&bounds, tip));
        arrow.line_to(to_window(&bounds, base.plus(normal.scale(hw))));
        arrow.line_to(to_window(&bounds, base.minus(normal.scale(hw))));
        arrow.close();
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
