//! 知识图谱 2D 画布。数据来自 [`arc_graph_core`]，渲染走 arc-tokens。
//!
//! 渲染分层（与 arc-flow 同套路）：
//! 1. 背景 canvas：批量边（直线退化为细长 quad 填充，同色一条路径）+ 节点点 / 外壳 quad；
//! 2. 浮动标签层（缩小模式）：按度数优先级 + 屏幕网格碰撞剔除，≤ 200 个；
//! 3. 节点卡片层（放大模式）：div 圆角卡片 + 文字。

use arc_flow_core::Viewport;
use arc_flow_core::geometry::{Rect, Size2, Vec2};
use arc_flow_core::spatial::SpatialGrid;
use arc_graph_core::{GraphPayload, KnowledgeGraph, LayoutConfig, LayoutWorker2D};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use gpui_kit::{
    App, Bounds, Context, Corners, Edges, ElementId, FocusHandle, Focusable, InteractiveElement,
    IntoElement, MouseButton, ParentElement, PathBuilder, Pixels, Render, ScrollDelta, ScrollEvent,
    SharedString, Styled, TestSupportExt as _, Window, canvas, div, px, quad, size,
};

use std::sync::Arc;

// ---------- 常量（几何值，非样式；样式一律走 arc-tokens） ----------

/// 节点世界直径（布局坐标下）。
const NODE_WORLD_SIZE: f32 = 36.0;
/// 边基线宽（屏幕 px，随 zoom 缩放）。
const EDGE_WIDTH: f32 = 1.5;
/// 节点在屏幕上小于该高时画点（px）。
const LOD_DOT_PX: f32 = 4.0;
/// 节点在屏幕上小于该高时画外壳（px）。
const LOD_SHELL_PX: f32 = 14.0;
/// 全局点模式：节点数达到该值且缩放不超过该值时，全部按点 / 外壳画。
const LOD_MIN_NODES: usize = 500;
const LOD_GLOBAL_ZOOM: f32 = 0.25;
/// 点 / 外壳最小绘制尺寸（px），避免缩没了看不见。
const DOT_MIN_PX: f32 = 2.5;
/// 浮动标签同屏上限（方案 §5）。
const MAX_LABELS: usize = 200;
/// 视口裁剪外扩余量（px）。
const CULL_MARGIN: f32 = 40.0;
/// 滚轮缩放速度。
const WHEEL_ZOOM_SPEED: f32 = 0.01;
/// 知识图谱缩放范围（大图要能缩到很小的全景）。
const KG_MIN_ZOOM: f32 = 0.02;
const KG_MAX_ZOOM: f32 = 4.0;
/// 行高（滚轮一格的像素）。
const LINE_HEIGHT: f32 = 20.0;

/// LOD 层级。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
    Full,
    Shell,
    Dot,
}

/// 渲染统计（窗口测试与 story 状态栏用）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct RenderCounts {
    /// Full 卡片数。
    pub full: usize,
    /// Shell 外壳数。
    pub shell: usize,
    /// Dot 点数。
    pub dot: usize,
    /// 边数。
    pub edges: usize,
    /// 浮动标签数。
    pub labels: usize,
}

/// 2D 知识图谱画布。
pub struct Graph2D {
    id: SharedString,
    label: SharedString,
    focus: FocusHandle,
    graph: KnowledgeGraph,
    /// 槽位快照（node_ids 升序），边的槽位对从这里取。
    payload: GraphPayload,
    /// 每槽位度数（浮动标签优先级）。
    degrees: Vec<u32>,
    /// 后台布局线程；`new_static` 时为 None。
    worker: Option<LayoutWorker2D>,
    /// 最新坐标快照（槽位对齐）。
    positions: Arc<Vec<Vec2>>,
    positions_rev: u64,
    viewport: Viewport,
    view_size: Option<Size2>,
    fit_pending: bool,
    /// 节点空间索引（按 positions_rev 失效）。
    spatial: Option<SpatialGrid<u32>>,
    spatial_rev: u64,
    /// 可见集缓存（视口 / 布局版本失效）。
    visible_cache: Option<VisibleCache>,
    /// 背景拖拽平移状态（起点 + 起始 offset）。
    pan_drag: Option<(Vec2, Vec2)>,
    rendered: RenderCounts,
    bounds_cell: Arc<std::sync::Mutex<Option<Bounds<Pixels>>>>,
}

struct VisibleCache {
    /// (视口位模式, positions_rev) 缓存键。
    key: ([u32; 3], u64),
    slots: Vec<u32>,
    edges: Vec<(u32, u32)>,
}

impl Graph2D {
    /// 带后台力导向布局创建（推荐入口）。
    pub fn new(id: impl Into<SharedString>, graph: KnowledgeGraph, cx: &mut Context<Self>) -> Self {
        let payload = GraphPayload::from_graph(&graph);
        let worker = LayoutWorker2D::spawn(LayoutConfig::default(), payload.clone());
        Self::build(id, graph, payload, Some(worker), cx)
    }

    /// 使用预先算好的坐标创建（跳过后台布局；坐标按 `NodeId` 升序对齐）。
    pub fn new_static(
        id: impl Into<SharedString>,
        graph: KnowledgeGraph,
        positions: Vec<Vec2>,
        cx: &mut Context<Self>,
    ) -> Self {
        let payload = GraphPayload::from_graph(&graph);
        let mut view = Self::build(id, graph, payload, None, cx);
        view.positions = Arc::new(positions);
        view.positions_rev = 1;
        view.fit_pending = true;
        view
    }

    fn build(
        id: impl Into<SharedString>,
        graph: KnowledgeGraph,
        payload: GraphPayload,
        worker: Option<LayoutWorker2D>,
        _cx: &mut Context<Self>,
    ) -> Self {
        let degrees = {
            let mut d = vec![0u32; payload.node_ids.len()];
            for &(s, t, _) in &payload.edges {
                if s != t {
                    d[s as usize] += 1;
                    d[t as usize] += 1;
                }
            }
            d
        };
        let viewport = Viewport {
            min_zoom: KG_MIN_ZOOM,
            max_zoom: KG_MAX_ZOOM,
            ..Viewport::default()
        };
        let focus = _cx.focus_handle();
        Self {
            id: id.into(),
            label: "Knowledge graph".into(),
            focus,
            graph,
            degrees,
            worker,
            payload,
            positions: Arc::new(Vec::new()),
            positions_rev: 0,
            viewport,
            view_size: None,
            fit_pending: false,
            spatial: None,
            spatial_rev: 0,
            visible_cache: None,
            pan_drag: None,
            rendered: RenderCounts::default(),
            bounds_cell: Arc::new(std::sync::Mutex::new(None)),
        }
    }

    /// 无障碍名称。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 首个布局快照到达后自动适配视图。
    pub fn fit_on_mount(mut self) -> Self {
        self.fit_pending = true;
        self
    }

    /// 当前视口。
    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// 最近一次渲染统计。
    pub fn rendered_counts(&self) -> RenderCounts {
        self.rendered
    }

    /// 槽位坐标（与 `GraphPayload.node_ids` 对齐），测试与 story 状态栏用。
    pub fn positions(&self) -> &Arc<Vec<Vec2>> {
        &self.positions
    }

    /// 适配视图（包含全部节点与半径）。
    pub fn fit_view(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        if let Some(world) = self.world_bounds() {
            let view = self.view_size.unwrap_or(Size2::new(800.0, 600.0));
            self.viewport.fit(&world, view, 60.0);
        }
    }

    /// 以画布中心为锚缩放。
    pub fn zoom_by(&mut self, factor: f32, _window: &mut Window, _cx: &mut Context<Self>) {
        let view = self.view_size.unwrap_or(Size2::new(800.0, 600.0));
        let anchor = Vec2::new(view.w / 2.0, view.h / 2.0);
        self.viewport.zoom_by_at(factor, anchor);
    }

    fn world_bounds(&self) -> Option<Rect> {
        let p = self.positions.as_ref();
        if p.is_empty() {
            return None;
        }
        let r = NODE_WORLD_SIZE / 2.0;
        let mut lo = p[0];
        let mut hi = p[0];
        for v in p.iter().skip(1) {
            lo = Vec2::new(lo.x.min(v.x - r), lo.y.min(v.y - r));
            hi = Vec2::new(hi.x.max(v.x + r), hi.y.max(v.y + r));
        }
        Some(Rect { min: lo, max: hi })
    }

    fn poll_layout(&mut self) {
        let Some(worker) = &mut self.worker else {
            return;
        };
        while let Some(snap) = worker.try_snapshot() {
            self.positions = snap.positions;
            self.positions_rev += 1;
            if snap.cooled {
                break;
            }
        }
        if self.fit_pending && !self.positions.is_empty() {
            self.fit_pending = false;
            if let Some(world) = self.world_bounds() {
                let view = self.view_size.unwrap_or(Size2::new(800.0, 600.0));
                self.viewport.fit(&world, view, 60.0);
            }
        }
    }

    fn refresh_spatial(&mut self) {
        if self.spatial_rev == self.positions_rev && self.spatial.is_some() {
            return;
        }
        let mut grid = SpatialGrid::new(NODE_WORLD_SIZE * 3.0);
        let r = NODE_WORLD_SIZE / 2.0;
        for (i, p) in self.positions.iter().enumerate() {
            let rect = Rect {
                min: Vec2::new(p.x - r, p.y - r),
                max: Vec2::new(p.x + r, p.y + r),
            };
            grid.insert(i as u32, rect);
        }
        self.spatial = Some(grid);
        self.spatial_rev = self.positions_rev;
    }

    fn visible_world(&self) -> Rect {
        let view = self.view_size.unwrap_or(Size2::new(4096.0, 4096.0));
        self.viewport
            .visible_world_rect(view)
            .inflate(CULL_MARGIN / self.viewport.zoom.max(0.02))
    }

    fn refresh_visible(&mut self) {
        let key = (
            [
                self.viewport.offset.x.to_bits(),
                self.viewport.offset.y.to_bits(),
                self.viewport.zoom.to_bits(),
            ],
            self.positions_rev,
        );
        if let Some(c) = &self.visible_cache
            && c.key == key
        {
            return;
        }
        let visible = self.visible_world();
        let mut slots = self
            .spatial
            .as_ref()
            .map(|g| g.query(&visible))
            .unwrap_or_default();
        slots.sort_unstable();
        let r = NODE_WORLD_SIZE / 2.0;
        let mut edges = Vec::new();
        for &(s, t, _) in &self.payload.edges {
            // 线段包围盒与视口相交即视为可见（直线边足够准确）。
            let (Some(a), Some(b)) = (
                self.positions.get(s as usize),
                self.positions.get(t as usize),
            ) else {
                continue;
            };
            let seg = Rect {
                min: Vec2::new(a.x.min(b.x) - r, a.y.min(b.y) - r),
                max: Vec2::new(a.x.max(b.x) + r, a.y.max(b.y) + r),
            };
            if seg.intersects(&visible) {
                edges.push((s, t));
            }
        }
        edges.sort_unstable();
        self.visible_cache = Some(VisibleCache { key, slots, edges });
    }

    fn local(&self, position: gpui_kit::Point<Pixels>) -> Vec2 {
        let b = self.bounds_cell.lock().ok().and_then(|g| *g);
        match b {
            Some(bounds) => Vec2::new(
                f32::from(position.x - bounds.origin.x),
                f32::from(position.y - bounds.origin.y),
            ),
            None => Vec2::ZERO,
        }
    }

    fn on_scroll(&mut self, ev: &ScrollEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let delta = ev.delta.pixel_delta(px(LINE_HEIGHT));
        let (dx, dy) = (f32::from(delta.x), f32::from(delta.y));
        if ev.modifiers.secondary(cx) || ev.modifiers.control {
            let anchor = self.local(ev.position);
            let dy = if matches!(ev.delta, ScrollDelta::Lines(_)) {
                dy * 2.0
            } else {
                dy
            };
            self.viewport
                .zoom_by_at((dy * WHEEL_ZOOM_SPEED).exp(), anchor);
        } else {
            self.viewport.pan_by(Vec2::new(dx, dy));
        }
        cx.stop_propagation();
    }

    fn on_left_down(
        &mut self,
        ev: &gpui_kit::MouseDownEvent,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // G4 接管节点点选；当前左键一律用于背景平移。
        let local = self.local(ev.position);
        self.pan_drag = Some((local, self.viewport.offset));
        cx.stop_propagation();
    }

    fn on_mouse_move(
        &mut self,
        ev: &gpui_kit::MouseMoveEvent,
        _w: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        let Some((start, base)) = self.pan_drag else {
            return;
        };
        let local = self.local(ev.position);
        self.viewport.offset = base.plus(local.minus(start));
    }

    fn on_mouse_up(
        &mut self,
        _ev: &gpui_kit::MouseUpEvent,
        _w: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.pan_drag = None;
    }

    fn on_pinch(&mut self, ev: &gpui_kit::PinchEvent, _w: &mut Window, _cx: &mut Context<Self>) {
        let anchor = self.local(ev.position);
        self.viewport.zoom_by_at(1.0 + ev.delta, anchor);
    }
}

impl Focusable for Graph2D {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Graph2D {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.poll_layout();
        self.refresh_spatial();
        self.refresh_visible();

        let colors = cx.arc_theme().colors;
        let vp = self.viewport;

        let (slots, edge_pairs) = {
            match &self.visible_cache {
                Some(c) => (c.slots.clone(), c.edges.clone()),
                None => (Vec::new(), Vec::new()),
            }
        };
        let global_dots = self.graph.node_count() >= LOD_MIN_NODES && vp.zoom <= LOD_GLOBAL_ZOOM;

        // ---------- LOD 判定 ----------
        let mut full_slots: Vec<u32> = Vec::new();
        let mut shells: Vec<(Vec2, f32)> = Vec::new();
        let mut dots: Vec<(Vec2, f32)> = Vec::new();
        let mut label_pool: Vec<(u32, u32)> = Vec::new(); // (槽位, 度数)
        for &slot in &slots {
            let Some(p) = self.positions.get(slot as usize) else {
                continue;
            };
            let center = vp.world_to_screen(*p);
            let screen_h = NODE_WORLD_SIZE * vp.zoom;
            let lod = if screen_h < LOD_DOT_PX || (global_dots && screen_h < LOD_SHELL_PX) {
                Lod::Dot
            } else if screen_h < LOD_SHELL_PX {
                Lod::Shell
            } else {
                Lod::Full
            };
            match lod {
                Lod::Full => full_slots.push(slot),
                Lod::Shell => {
                    shells.push((center, (screen_h).max(DOT_MIN_PX * 2.0)));
                    label_pool.push((slot, self.degrees[slot as usize]));
                }
                Lod::Dot => {
                    dots.push((center, DOT_MIN_PX.max(screen_h)));
                    label_pool.push((slot, self.degrees[slot as usize]));
                }
            }
        }
        // 浮动标签：度数优先 + 屏幕网格碰撞剔除 + 上限 200。
        label_pool.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let label_font = f32::from(Typography::TEXT_XS).max(10.0);
        let mut label_cells: std::collections::HashSet<(i32, i32)> =
            std::collections::HashSet::new();
        let mut labels: Vec<(Vec2, SharedString)> = Vec::new();
        'pool: for &(slot, _) in &label_pool {
            if labels.len() >= MAX_LABELS {
                break;
            }
            let Some(node) = self.graph.node(self.payload.node_ids[slot as usize]) else {
                continue;
            };
            let Some(center) = self
                .positions
                .get(slot as usize)
                .map(|p| vp.world_to_screen(*p))
            else {
                continue;
            };
            let approx_w = node.label.chars().count() as f32 * label_font * 0.62;
            let cell_w = 24.0f32.max(approx_w * 0.5);
            let cx0 = (center.x / cell_w).floor() as i32;
            let cy0 = (center.y / 18.0).floor() as i32;
            // 2×2 邻域去重（近似碰撞即可）。
            for dx in 0..=1 {
                for dy in 0..=1 {
                    if !label_cells.insert((cx0 + dx, cy0 + dy)) {
                        continue 'pool;
                    }
                }
            }
            labels.push((
                Vec2::new(
                    center.x - approx_w / 2.0,
                    center.y + NODE_WORLD_SIZE * vp.zoom / 2.0 + 2.0,
                ),
                SharedString::from(node.label.clone()),
            ));
        }
        self.rendered = RenderCounts {
            full: full_slots.len(),
            shell: shells.len(),
            dot: dots.len(),
            edges: edge_pairs.len(),
            labels: labels.len(),
        };

        // ---------- 第 1 层：边 + 点 / 外壳（一个 canvas 批量画） ----------
        let half = (EDGE_WIDTH * vp.zoom).max(0.5) / 2.0;
        let positions = self.positions.clone();
        let edge_color = colors.border_strong;
        let dot_color = colors.border_strong;
        let shell_fill = colors.surface_raised;
        let shell_border = colors.border_strong;
        let shell_radius = f32::from(Radii::CONTROL) * vp.zoom;
        let bounds_for_edges = self.bounds_cell.clone();
        let edge_list = edge_pairs.clone();
        let dot_list = dots.clone();
        let shell_list = shells.clone();
        let back_layer = canvas(
            {
                let bounds_cell = bounds_for_edges.clone();
                move |b: Bounds<Pixels>, _window, _| {
                    if let Ok(mut g) = bounds_cell.lock() {
                        *g = Some(b);
                    }
                }
            },
            move |b: Bounds<Pixels>, _, window: &mut Window, _| {
                // 边：同色直线合并成一条路径（细长四边形填充，省 stroke 展开）。
                if !edge_list.is_empty() {
                    let mut fill = PathBuilder::fill();
                    for &(s, t) in &edge_list {
                        let (Some(a), Some(bw)) =
                            (positions.get(s as usize), positions.get(t as usize))
                        else {
                            continue;
                        };
                        let a = vp.world_to_screen(*a);
                        let b2 = vp.world_to_screen(*bw);
                        let d = b2.minus(a);
                        let len = d.length();
                        if len < 1.0 {
                            continue;
                        }
                        let n = Vec2::new(-d.y / len * half, d.x / len * half);
                        let to = |v: Vec2| {
                            gpui_kit::point(
                                px(f32::from(b.origin.x)) + px(v.x),
                                px(f32::from(b.origin.y)) + px(v.y),
                            )
                        };
                        fill.move_to(to(a.plus(n)));
                        fill.line_to(to(b2.plus(n)));
                        fill.line_to(to(b2.minus(n)));
                        fill.line_to(to(a.minus(n)));
                        fill.close();
                    }
                    if let Ok(path) = fill.build() {
                        window.paint_path(path, edge_color);
                    }
                }
                // 节点点。
                for (c, d) in &dot_list {
                    window.paint_quad(gpui_kit::fill(
                        Bounds {
                            origin: gpui_kit::point(
                                b.origin.x + px(c.x - d / 2.0),
                                b.origin.y + px(c.y - d / 2.0),
                            ),
                            size: size(px(*d), px(*d)),
                        },
                        dot_color,
                    ));
                }
                // 外壳。
                for (c, s) in &shell_list {
                    let half_s = s / 2.0;
                    window.paint_quad(quad(
                        Bounds {
                            origin: gpui_kit::point(
                                b.origin.x + px(c.x - half_s),
                                b.origin.y + px(c.y - half_s),
                            ),
                            size: size(px(*s), px(*s)),
                        },
                        Corners::all(px(shell_radius)),
                        shell_fill,
                        Edges::all(px(1.0)),
                        shell_border,
                        gpui_kit::BorderStyle::Solid,
                    ));
                }
            },
        )
        .absolute()
        .size_full();

        // ---------- 第 2 层：浮动标签 ----------
        let label_els: Vec<_> = labels
            .into_iter()
            .map(|(p, text)| {
                div()
                    .absolute()
                    .left(px(p.x))
                    .top(px(p.y))
                    .text_size(px(label_font))
                    .text_color(colors.text_secondary)
                    .whitespace_nowrap()
                    .child(text)
            })
            .collect();

        // ---------- 第 3 层：Full 卡片 ----------
        let graph = &self.graph;
        let payload = &self.payload;
        let node_font = (f32::from(Typography::TEXT_SM) * vp.zoom).clamp(9.0, 24.0);
        let card_radius = f32::from(Radii::CONTROL) * vp.zoom;
        let card_pad = f32::from(Spacing::S2) * vp.zoom;
        let world = NODE_WORLD_SIZE * vp.zoom;
        let card_els: Vec<_> = full_slots
            .iter()
            .filter_map(|&slot| {
                let node = graph.node(payload.node_ids[slot as usize])?;
                let c = vp.world_to_screen(*self.positions.get(slot as usize)?);
                Some(
                    div()
                        .id(ElementId::NamedInteger(
                            format!("{}-node", self.id).into(),
                            node.id.0,
                        ))
                        .test_support()
                        .absolute()
                        .left(px(c.x - world / 2.0))
                        .top(px(c.y - world / 2.0))
                        .w(px(world))
                        .h(px(world))
                        .rounded(px(card_radius))
                        .bg(colors.surface_raised)
                        .border_1()
                        .border_color(colors.border)
                        .p(px(card_pad))
                        .flex()
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .text_size(px(node_font))
                        .text_color(colors.foreground)
                        .whitespace_nowrap()
                        .child(node.label.clone()),
                )
            })
            .collect();

        // ---------- 组装 ----------
        let id = self.id.clone();
        div()
            .id(ElementId::Name(id))
            .test_support()
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(colors.background)
            .on_scroll(cx.listener(Self::on_scroll))
            .on_pinch(cx.listener(Self::on_pinch))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_left_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .child(back_layer)
            .children(label_els)
            .children(card_els)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        AppContext as _, Entity, Modifiers, PlatformInput, TestAppContext, VisualTestContext,
        point, px, test::TestWindowExt as _,
    };

    struct Host {
        canvas: Entity<Graph2D>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.canvas.clone())
        }
    }

    fn chain_graph(n: usize) -> KnowledgeGraph {
        let mut g = KnowledgeGraph::new();
        let kind = g.add_kind("概念");
        let mut prev = g.add_node("n0", Some(kind));
        for i in 1..n {
            let cur = g.add_node(format!("n{i}"), Some(kind));
            g.add_edge(prev, cur, 1.0, None).unwrap();
            prev = cur;
        }
        g
    }

    /// 网格静态坐标（世界间距 120，节点直径 36）。
    fn grid_positions(n: usize, cols: usize) -> Vec<Vec2> {
        (0..n)
            .map(|i| Vec2::new((i % cols) as f32 * 120.0, (i / cols) as f32 * 120.0))
            .collect()
    }

    fn setup(cx: &mut TestAppContext) -> (Entity<Graph2D>, &mut VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Blue, cx);
        });
        let mut canvas = None;
        let (_, vcx) = cx.add_window_view(|_, cx| {
            let c = cx.new(|cx| {
                Graph2D::new_static("graph", chain_graph(8), grid_positions(8, 4), cx)
                    .aria_label("测试图谱")
                    .fit_on_mount()
            });
            canvas = Some(c.clone());
            Host { canvas: c }
        });
        vcx.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
        });
        (canvas.unwrap(), vcx)
    }

    fn p(x: f32, y: f32) -> gpui_kit::Point<Pixels> {
        point(px(x), px(y))
    }

    #[gpui_kit::test]
    fn renders_full_cards_and_culls_offscreen(cx: &mut TestAppContext) {
        let (canvas, vcx) = setup(cx);
        // fit_on_mount 已适配：8 节点全部可见，7 条边，Full 卡片。
        let counts = canvas.read_with(vcx, |c, _| c.rendered_counts());
        assert_eq!(counts.full, 8, "{counts:?}");
        assert_eq!(counts.edges, 7);
        assert_eq!(counts.shell + counts.dot, 0);
        // 节点卡片是可发现的元素（供测试与读屏）。
        vcx.update(|window, _| {
            let root = window.find("graph");
            assert!(f32::from(root.bounds().size.width) > 0.0);
            let node = window.find(ElementId::NamedInteger("graph-node".into(), 1));
            assert!(!node.bounds().is_empty());
        });
        // 平移到远离图的位置：全部被裁剪。
        canvas.update(vcx, |c, _| {
            let b = c.world_bounds().unwrap();
            c.viewport.offset.x = -(b.max.x + 5000.0);
            c.viewport.offset.y = -(b.max.y + 5000.0);
        });
        vcx.update(|window, cx| window.render_frame(cx));
        let counts = canvas.read_with(vcx, |c, _| c.rendered_counts());
        assert_eq!((counts.full, counts.edges), (0, 0), "{counts:?}");
    }

    #[gpui_kit::test]
    fn zoom_out_switches_to_dots_and_capped_labels(cx: &mut TestAppContext) {
        let (canvas, vcx) = setup(cx);
        // 缩小到全景点模式：Full 卡片消失，出现点 + 浮动标签。
        canvas.update(vcx, |c, _| {
            let b = c.world_bounds().unwrap();
            let view = c.view_size.unwrap_or(Size2::new(800.0, 600.0));
            c.viewport.fit(&b, view, 60.0);
            c.viewport.zoom = 0.06; // 36 * 0.06 ≈ 2.2 px → 点模式
        });
        vcx.update(|window, cx| window.render_frame(cx));
        let counts = canvas.read_with(vcx, |c, _| c.rendered_counts());
        assert!(counts.full == 0, "{counts:?}");
        assert!(counts.dot + counts.shell >= 8, "{counts:?}");
        assert!(
            counts.labels > 0 && counts.labels <= MAX_LABELS,
            "{counts:?}"
        );
        // 大图上限：200 节点以上时标签数不超过 200。
        let big = chain_graph(600);
        let big_positions = grid_positions(600, 30);
        let mut big_view = None;
        cx_update_big(vcx, big, big_positions, &mut big_view);
        let counts = big_view.unwrap().read_with(vcx, |c, _| c.rendered_counts());
        assert!(counts.labels <= MAX_LABELS, "{counts:?}");
    }

    fn cx_update_big(
        vcx: &mut VisualTestContext,
        big: KnowledgeGraph,
        positions: Vec<Vec2>,
        out: &mut Option<Entity<Graph2D>>,
    ) {
        vcx.update(|window, cx| {
            let c =
                cx.new(|cx| Graph2D::new_static("graph-big", big, positions, cx).fit_on_mount());
            window.render_frame(cx);
            window.render_frame(cx);
            *out = Some(c);
        });
    }

    #[gpui_kit::test]
    fn drag_pans_and_ctrl_wheel_zooms_about_cursor(cx: &mut TestAppContext) {
        let (canvas, vcx) = setup(cx);
        let before = canvas.read_with(vcx, |c, _| c.viewport());
        vcx.update(|window, cx| window.drag(p(700.0, 500.0), p(760.0, 470.0), cx));
        let after = canvas.read_with(vcx, |c, _| c.viewport());
        assert!(
            (after.offset.x - before.offset.x - 60.0).abs() < 0.5,
            "{after:?}"
        );
        assert!(
            (after.offset.y - before.offset.y + 30.0).abs() < 0.5,
            "{after:?}"
        );

        // Ctrl+滚轮以光标为锚缩放：锚点的世界坐标不动。
        let vp = canvas.read_with(vcx, |c, _| c.viewport());
        let world_before = vp.screen_to_world(Vec2::new(300.0, 200.0));
        vcx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::Scroll(ScrollEvent {
                    position: p(300.0, 200.0),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(80.0))),
                    modifiers: Modifiers {
                        control: true,
                        ..Default::default()
                    },
                    ..Default::default()
                }),
                cx,
            );
        });
        let vp = canvas.read_with(vcx, |c, _| c.viewport());
        assert!(vp.zoom > 1.0, "{vp:?}");
        assert!(
            vp.world_to_screen(world_before)
                .distance(Vec2::new(300.0, 200.0))
                < 0.01,
            "缩放必须以光标为锚"
        );
    }

    #[gpui_kit::test]
    fn static_positions_skip_layout_worker(cx: &mut TestAppContext) {
        // 静态构造：无后台线程，坐标立即生效（离线布局结果直接渲染的入口）。
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Blue, cx);
        });
        let mut canvas = None;
        let (_, vcx) = cx.add_window_view(|_, cx| {
            let c = cx.new(|cx| {
                Graph2D::new_static("graph-static", chain_graph(4), grid_positions(4, 2), cx)
            });
            canvas = Some(c.clone());
            Host { canvas: c }
        });
        vcx.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
        });
        // 静态坐标立即可渲染（无布局线程）。
        let counts = canvas.unwrap().read_with(vcx, |c, _| c.rendered_counts());
        assert!(counts.full + counts.dot + counts.shell > 0, "{counts:?}");
        assert_eq!(counts.edges, 3);
    }
}
