//! `FlowCanvas`：视口（平移 / 滚轮与捏合缩放 / 适配）、分层渲染与视口裁剪（F2），
//! 选择、框选、拖拽、吸附、连线与重新连接、删除、剪贴板、撤销与快捷键（F3），
//! 边命中与选中（F4），对齐参考线、小地图、控件栏、锁定与右键菜单回调（F5），
//! Arc 动效（F6，见 `motion`）。
//!
//! 节点内控件若不希望触发拖拽，在其上 `on_mouse_down(.., |_, _, cx| cx.stop_propagation())`
//! （等价于 xyflow 的 `nodrag`）；键盘快捷键只在画布本身持有焦点时生效，不会抢节点内输入框的按键。

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use arc_flow_core::edge_path::{infer_target_side, path_between};
use arc_flow_core::{
    AlignSnap, Clip, ConnectError, ConnectionValidator, DefaultValidator, Edge, EdgeGeometry,
    EdgeId, EdgeShape, EdgeState, Graph, GraphOp, Guide, History, Marker, MinimapTransform, NodeId,
    PortDirection, PortId, Rect, Side, Size2, SpatialGrid, Vec2, Viewport, align_snap, port_anchor,
};
use arc_motion::{is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant};
use gpui_kit::{
    App, BorderStyle, Bounds, Context, Corners, Edges, ElementId, FocusHandle, Focusable,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, PinchEvent, Pixels, Render, Role, ScrollDelta, ScrollEvent,
    SharedString, Styled, TestSupportExt as _, Window, assets::IconName, canvas, div, prelude::*,
    px, quad, size,
};

use crate::a11y;
use crate::metrics::*;
use crate::motion::{Appear, FlowMotion};
use crate::paint::{EdgeColors, EdgePaint, paint_edge, paint_edge_batch, paint_grid, paint_port};
use crate::renderer::{DefaultNodeRenderer, NodeRenderCtx, NodeRenderer};

/// 空间索引格子边长（世界 px）。
const GRID_CELL: f32 = 256.0;
/// 方向键微移的撤销合并键。
const NUDGE_KEY: u64 = 0x6e75_6467;

/// 图修订号变化时才重建的派生数据。
struct DerivedCache {
    revision: u64,
    nodes: SpatialGrid<NodeId>,
    order: HashMap<NodeId, usize>,
    edge_index: SpatialGrid<EdgeId>,
    edge_lookup: HashMap<EdgeId, Rc<EdgeGeometry>>,
    /// 每条边几何的输入；没变就复用上次的几何（F8：拖动少量节点时不必重算全部边）。
    edge_keys: HashMap<EdgeId, EdgeKey>,
    /// 每条边的 (源端口, 目标端口, 形状, 源节点, 目标节点)，用于判断结构是否变化。
    edge_ends: HashMap<EdgeId, (PortId, PortId, EdgeShape, NodeId, NodeId)>,
}

type EdgeKey = (Vec2, Side, Vec2, Side, EdgeShape);

/// 可见集合缓存（F8 静态层缓存）：图与视口都没变时直接复用。
struct VisibleCache {
    key: (u64, [u32; 5], Option<EdgeId>),
    nodes: Vec<NodeId>,
    edges: Vec<(EdgeId, Rc<EdgeGeometry>)>,
}

/// 节点的细节层级（F8）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
    /// 完整渲染（div + 自定义渲染器 + 端口）。
    Full,
    /// 只画外壳（圆角矩形），批量绘制。
    Shell,
    /// 只画一个点。
    Dot,
}

impl DerivedCache {
    fn empty() -> Self {
        Self {
            revision: u64::MAX,
            nodes: SpatialGrid::new(GRID_CELL),
            order: HashMap::new(),
            edge_index: SpatialGrid::new(GRID_CELL),
            edge_lookup: HashMap::new(),
            edge_keys: HashMap::new(),
            edge_ends: HashMap::new(),
        }
    }
}

/// 正在进行的连线（或重新连接）。
#[derive(Clone, Debug)]
pub struct ConnectDrag {
    /// 固定的一端。
    pub origin: PortId,
    /// 重新连接时被拾起的边。
    pub replacing: Option<EdgeId>,
    /// 指针（世界坐标）。
    pub pointer: Vec2,
    /// 吸附到的目标端口。
    pub target: Option<PortId>,
    /// 目标端口不合法时的原因。
    pub error: Option<ConnectError>,
}

#[derive(Clone, Debug)]
enum Drag {
    Pan {
        last: gpui_kit::Point<Pixels>,
        start: Vec2,
        moved: bool,
        clear_on_click: bool,
    },
    Nodes {
        start: Vec2,
        origins: Vec<(NodeId, Vec2)>,
        moved: bool,
        /// 拖动开始时被拖节点的世界包围盒（首次移动时计算），用于对齐。
        base: Option<Rect>,
    },
    /// 在小地图上按住拖动：视口中心跟随指针。变换在按下时冻结，
    /// 否则视口移动会改变小地图的内容范围，指针下的世界点随之漂移。
    Minimap {
        transform: MinimapTransform,
        origin: Vec2,
    },
    Marquee {
        start: Vec2,
        current: Vec2,
        base: HashSet<NodeId>,
    },
    Connect(ConnectDrag),
}

type ViewportHandler = Rc<dyn Fn(&Viewport, &mut Window, &mut App)>;
type ConnectErrorHandler = Rc<dyn Fn(&ConnectError, &mut Window, &mut App)>;
type ContextMenuHandler =
    Rc<dyn Fn(&ContextTarget, gpui_kit::Point<Pixels>, &mut Window, &mut App)>;

/// 右键菜单的目标。菜单本身由调用方用 arc-ui 的 context-menu（P3）渲染。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextTarget {
    Pane,
    Node(NodeId),
    Edge(EdgeId),
}

pub struct FlowCanvas {
    id: SharedString,
    graph: Graph,
    history: History,
    viewport: Viewport,
    renderers: HashMap<Arc<str>, Rc<dyn NodeRenderer>>,
    default_renderer: Rc<dyn NodeRenderer>,
    validator: Rc<dyn ConnectionValidator>,
    new_edge_shape: EdgeShape,
    snap_grid: Option<f32>,
    focus: FocusHandle,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    cache: DerivedCache,
    drag: Option<Drag>,
    selection: HashSet<NodeId>,
    edge_selection: HashSet<EdgeId>,
    clipboard: Option<Clip>,
    paste_count: u32,
    last_connect_error: Option<ConnectError>,
    fit_pending: bool,
    on_viewport_change: Option<ViewportHandler>,
    on_connect_error: Option<ConnectErrorHandler>,
    on_context_menu: Option<ContextMenuHandler>,
    align_guides: bool,
    guides: Vec<Guide>,
    show_minimap: bool,
    show_controls: bool,
    interactive: bool,
    motion: FlowMotion,
    /// 视口动画的终点（连续按缩放键时在它上面累加）。
    view_target: Option<Viewport>,
    /// 上一次同步进出场时的节点 / 边集合。
    known_nodes: HashSet<NodeId>,
    known_edges: HashSet<EdgeId>,
    presence_revision: Option<u64>,
    visible_cache: Option<VisibleCache>,
    rendered_lod: (usize, usize, usize),
    /// 键盘沿连线导航的上下文：(出发节点, 是否下游, 在相邻节点中的序号)。
    nav_ring: Option<(NodeId, bool, usize)>,
    /// 阅读顺序缓存：(图修订号, 节点 → 序号)。
    reading_order: (u64, HashMap<NodeId, usize>),
    /// 画布的可访问名称。
    label: SharedString,
    rendered_offscreen: usize,
    rendered_nodes: usize,
    rendered_edges: usize,
}

impl Focusable for FlowCanvas {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl FlowCanvas {
    pub fn new(id: impl Into<SharedString>, graph: Graph, cx: &mut Context<Self>) -> Self {
        Self {
            id: id.into(),
            graph,
            history: History::default(),
            viewport: Viewport::default(),
            renderers: HashMap::new(),
            default_renderer: Rc::new(DefaultNodeRenderer),
            validator: Rc::new(DefaultValidator::default()),
            new_edge_shape: EdgeShape::Bezier { curvature: 0.25 },
            snap_grid: None,
            focus: cx.focus_handle(),
            bounds: Rc::new(Cell::new(None)),
            cache: DerivedCache::empty(),
            drag: None,
            selection: HashSet::new(),
            edge_selection: HashSet::new(),
            clipboard: None,
            paste_count: 0,
            last_connect_error: None,
            fit_pending: false,
            on_viewport_change: None,
            on_connect_error: None,
            on_context_menu: None,
            align_guides: true,
            guides: Vec::new(),
            show_minimap: false,
            show_controls: false,
            interactive: true,
            motion: FlowMotion::default(),
            view_target: None,
            known_nodes: HashSet::new(),
            known_edges: HashSet::new(),
            presence_revision: None,
            visible_cache: None,
            rendered_lod: (0, 0, 0),
            nav_ring: None,
            reading_order: (u64::MAX, HashMap::new()),
            label: SharedString::from("Flow canvas"),
            rendered_offscreen: 0,
            rendered_nodes: 0,
            rendered_edges: 0,
        }
    }

    // ---------- 构建 ----------

    /// 为某种 `Node::kind` 注册渲染器。
    pub fn renderer(mut self, kind: impl Into<Arc<str>>, renderer: impl NodeRenderer) -> Self {
        self.renderers.insert(kind.into(), Rc::new(renderer));
        self
    }

    /// 连线校验器，默认 [`DefaultValidator`]（允许成环）；工作流可用 `DefaultValidator::dag()`。
    pub fn validator(mut self, validator: impl ConnectionValidator + 'static) -> Self {
        self.validator = Rc::new(validator);
        self
    }

    /// 新建连线的形状。
    pub fn new_edge_shape(mut self, shape: EdgeShape) -> Self {
        self.new_edge_shape = shape;
        self
    }

    /// 拖拽时吸附到网格（世界 px）。
    pub fn snap_to_grid(mut self, grid: Option<f32>) -> Self {
        self.snap_grid = grid.filter(|g| *g > 0.0);
        self
    }

    /// 首次布局后自动适配视图。
    /// 拖动节点时与其他节点的边线 / 中线对齐并画参考线（默认开启）。
    pub fn align_guides(mut self, enabled: bool) -> Self {
        self.align_guides = enabled;
        self
    }

    /// 右下角小地图（点击或拖动可移动视口）。
    pub fn minimap(mut self, show: bool) -> Self {
        self.show_minimap = show;
        self
    }

    /// 左下角控件栏：放大、缩小、适配视图、锁定编辑。
    pub fn controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    /// 右键回调：给出目标与窗口坐标，调用方据此弹出菜单。
    pub fn on_context_menu(
        mut self,
        handler: impl Fn(&ContextTarget, gpui_kit::Point<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_context_menu = Some(Rc::new(handler));
        self
    }

    pub fn fit_on_mount(mut self) -> Self {
        self.fit_pending = true;
        self
    }

    pub fn initial_viewport(mut self, viewport: Viewport) -> Self {
        self.viewport = viewport;
        self
    }

    pub fn on_viewport_change(
        mut self,
        handler: impl Fn(&Viewport, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_viewport_change = Some(Rc::new(handler));
        self
    }

    /// 连线被拒时回调（F5 接 toast）。
    pub fn on_connect_error(
        mut self,
        handler: impl Fn(&ConnectError, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_connect_error = Some(Rc::new(handler));
        self
    }

    // ---------- 读写 ----------

    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    /// 直接修改图（运行状态等，不进撤销历史）；结束后自动重绘。
    pub fn update_graph<R>(
        &mut self,
        cx: &mut Context<Self>,
        f: impl FnOnce(&mut Graph) -> R,
    ) -> R {
        let r = f(&mut self.graph);
        self.prune_selection();
        cx.notify();
        r
    }

    /// 应用一个可撤销的操作。
    pub fn commit(
        &mut self,
        op: GraphOp,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> Result<(), arc_flow_core::GraphError> {
        let r = self.history.commit(&mut self.graph, op, label);
        self.prune_selection();
        cx.notify();
        r
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        let _ = self.history.undo(&mut self.graph);
        self.prune_selection();
        cx.notify();
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        let _ = self.history.redo(&mut self.graph);
        self.prune_selection();
        cx.notify();
    }

    pub fn selection(&self) -> &HashSet<NodeId> {
        &self.selection
    }

    pub fn edge_selection(&self) -> &HashSet<EdgeId> {
        &self.edge_selection
    }

    pub fn select_edges(&mut self, ids: impl IntoIterator<Item = EdgeId>, cx: &mut Context<Self>) {
        self.edge_selection = ids
            .into_iter()
            .filter(|id| self.graph.edge(*id).is_some())
            .collect();
        cx.notify();
    }

    pub fn select(&mut self, ids: impl IntoIterator<Item = NodeId>, cx: &mut Context<Self>) {
        self.selection = ids
            .into_iter()
            .filter(|id| self.graph.node(*id).is_some())
            .collect();
        cx.notify();
    }

    /// 正在进行的连线草稿（测试与外部提示用）。
    pub fn connect_drag(&self) -> Option<&ConnectDrag> {
        match &self.drag {
            Some(Drag::Connect(c)) => Some(c),
            _ => None,
        }
    }

    pub fn last_connect_error(&self) -> Option<&ConnectError> {
        self.last_connect_error.as_ref()
    }

    /// 是否允许编辑（拖动、连线、删除、粘贴、选择）。锁定时仍可平移缩放。
    pub fn interactive(&self) -> bool {
        self.interactive
    }

    pub fn set_interactive(&mut self, interactive: bool, cx: &mut Context<Self>) {
        self.interactive = interactive;
        if !interactive {
            self.selection.clear();
            self.edge_selection.clear();
            self.drag = None;
        }
        cx.notify();
    }

    /// 当前绘制中的对齐参考线（世界坐标）。
    pub fn guides(&self) -> &[Guide] {
        &self.guides
    }

    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    /// 画布在可访问性树中的名称（默认 “Flow canvas”）。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// 上一帧以合成可访问节点暴露的视口外节点数（F9）。
    pub fn rendered_offscreen(&self) -> usize {
        self.rendered_offscreen
    }

    /// 键盘导航的当前节点：恰好选中一个节点时即它。
    pub fn active_node(&self) -> Option<NodeId> {
        (self.selection.len() == 1)
            .then(|| self.selection.iter().next().copied())
            .flatten()
    }

    fn ensure_reading_order(&mut self) {
        let rev = self.graph.revision();
        if self.reading_order.0 != rev {
            let order = a11y::reading_order(&self.graph)
                .into_iter()
                .enumerate()
                .map(|(i, id)| (id, i))
                .collect();
            self.reading_order = (rev, order);
        }
    }

    /// 键盘导航到节点：选中它，必要时把视口平移过去（保持缩放）。
    fn nav_to(&mut self, id: NodeId, window: &mut Window, cx: &mut Context<Self>) {
        self.selection = HashSet::from([id]);
        self.edge_selection.clear();
        if let (Some(rect), Some(view)) = (self.graph.world_rect(id), self.view_size()) {
            let target = self.target_viewport();
            let shown = target
                .visible_world_rect(view)
                .inflate(-FIT_PADDING / target.zoom);
            if !shown.contains_rect(&rect) {
                let mut vp = target;
                vp.offset = self.view_center().minus(rect.center().scale(vp.zoom));
                self.animate_viewport(vp, window, cx);
            }
        }
        cx.notify();
    }

    /// Tab / Shift+Tab / Alt+方向键。返回是否处理。
    fn on_nav_key(
        &mut self,
        key: &str,
        shift: bool,
        alt: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let active = self.active_node();
        match (key, alt) {
            ("tab", false) => {
                let order = a11y::reading_order(&self.graph);
                if order.is_empty() {
                    return true;
                }
                let n = order.len();
                let next = match active.and_then(|a| order.iter().position(|x| *x == a)) {
                    Some(i) if shift => (i + n - 1) % n,
                    Some(i) => (i + 1) % n,
                    None if shift => n - 1,
                    None => 0,
                };
                self.nav_ring = None;
                self.nav_to(order[next], window, cx);
                true
            }
            ("right" | "left", true) => {
                let Some(a) = active else {
                    return true;
                };
                let downstream = key == "right";
                if let Some(first) = a11y::neighbours(&self.graph, a, downstream).first() {
                    self.nav_ring = Some((a, downstream, 0));
                    self.nav_to(*first, window, cx);
                }
                true
            }
            ("down" | "up", true) => {
                let Some((origin, downstream, i)) = self.nav_ring else {
                    return true;
                };
                let ring = a11y::neighbours(&self.graph, origin, downstream);
                if ring.is_empty() || active != ring.get(i).copied() {
                    self.nav_ring = None;
                    return true;
                }
                let n = ring.len();
                let j = if key == "down" {
                    (i + 1) % n
                } else {
                    (i + n - 1) % n
                };
                self.nav_ring = Some((origin, downstream, j));
                self.nav_to(ring[j], window, cx);
                true
            }
            _ => false,
        }
    }

    /// 上一帧按细节层级统计的节点数：(完整, 外壳, 点)。
    pub fn rendered_lod(&self) -> (usize, usize, usize) {
        self.rendered_lod
    }

    pub fn rendered_counts(&self) -> (usize, usize) {
        (self.rendered_nodes, self.rendered_edges)
    }

    pub fn set_viewport(
        &mut self,
        viewport: Viewport,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stop_view_animation();
        self.viewport = viewport;
        self.viewport_changed(window, cx);
    }

    /// 平滑过渡到 `target`（`spring.smooth`）；reduced motion 下立即跳转。
    pub fn animate_viewport(
        &mut self,
        target: Viewport,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = self.motion_now(cx);
        let center = self.view_center();
        if self
            .motion
            .animate_view(&self.viewport, &target, center, now)
        {
            self.view_target = Some(target);
            cx.notify();
        } else {
            self.view_target = None;
            self.viewport = target;
            self.viewport_changed(window, cx);
        }
    }

    /// 视口动画的终点；没有动画时即当前视口。
    pub fn target_viewport(&self) -> Viewport {
        self.view_target.unwrap_or(self.viewport)
    }

    fn stop_view_animation(&mut self) {
        self.motion.cancel_view();
        self.view_target = None;
    }

    /// 动效时钟（随 gallery 慢放缩放），顺带同步 reduced motion 设置。
    fn motion_now(&mut self, cx: &mut App) -> f64 {
        self.motion.set_reduced(is_reduced_motion(cx));
        motion_now(cx)
    }

    /// 只读访问动效状态（测试与调试）。
    pub fn motion(&self) -> &FlowMotion {
        &self.motion
    }

    /// 节点显示位置相对模型位置的偏移（含祖先的偏移）。
    fn visual_offset(&self, id: NodeId, now: f64) -> Vec2 {
        if !self.motion.has_offsets() {
            return Vec2::ZERO;
        }
        let mut sum = Vec2::ZERO;
        let mut cur = Some(id);
        while let Some(c) = cur {
            sum = sum.plus(self.motion.own_offset(c, now));
            cur = self.graph.node(c).and_then(|n| n.parent);
        }
        sum
    }

    /// 图修订号变化后，对比节点 / 边集合，给新出现的节点进场、新出现的边绘入。
    fn sync_presence(&mut self, now: f64) {
        let rev = self.graph.revision();
        if self.presence_revision == Some(rev) {
            return;
        }
        let nodes: HashSet<NodeId> = self.graph.node_ids().iter().copied().collect();
        let edges: HashSet<EdgeId> = self.graph.edges().map(|e| e.id).collect();
        if self.presence_revision.is_some() {
            for id in nodes.difference(&self.known_nodes) {
                self.motion.drop_ghost(*id);
                self.motion.node_entered(*id, now);
            }
            for id in edges.difference(&self.known_edges) {
                self.motion.edge_added(*id, now);
            }
        }
        self.known_nodes = nodes;
        self.known_edges = edges;
        self.presence_revision = Some(rev);
    }

    fn viewport_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(h) = self.on_viewport_change.clone() {
            h(&self.viewport, window, cx);
        }
        cx.notify();
    }

    fn view_size(&self) -> Option<Size2> {
        self.bounds
            .get()
            .map(|b| Size2::new(f32::from(b.size.width), f32::from(b.size.height)))
    }

    fn view_center(&self) -> Vec2 {
        self.view_size()
            .map(|s| Vec2::new(s.w / 2.0, s.h / 2.0))
            .unwrap_or(Vec2::ZERO)
    }

    /// 适配全部节点；画布尚未布局时推迟到首帧。
    pub fn fit_view(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match (self.view_size(), self.graph.bounds()) {
            (Some(view), Some(world)) => {
                let mut target = self.target_viewport();
                target.fit(&world, view, FIT_PADDING);
                self.fit_pending = false;
                self.animate_viewport(target, window, cx);
            }
            (None, _) => {
                self.fit_pending = true;
                cx.notify();
            }
            (Some(_), None) => self.fit_pending = false,
        }
    }

    /// 以画布中心缩放。
    pub fn zoom_by(&mut self, factor: f32, window: &mut Window, cx: &mut Context<Self>) {
        let center = self.view_center();
        let mut target = self.target_viewport();
        target.zoom_by_at(factor, center);
        self.animate_viewport(target, window, cx);
    }

    fn local(&self, p: gpui_kit::Point<Pixels>) -> Vec2 {
        let o = self.bounds.get().map(|b| b.origin).unwrap_or_default();
        Vec2::new(f32::from(p.x - o.x), f32::from(p.y - o.y))
    }

    fn refresh_cache(&mut self) {
        if self.cache.revision == self.graph.revision() {
            return;
        }
        if !self.refresh_cache_incremental() {
            self.rebuild_cache();
        }
        self.cache.revision = self.graph.revision();
    }

    /// 端口所属节点。
    fn port_node(&self, port: PortId) -> Option<NodeId> {
        self.graph.port(port).map(|p| p.node)
    }

    fn edge_geometry_for(&self, e: &Edge) -> Option<(EdgeKey, Rc<EdgeGeometry>)> {
        let (a, sa) = port_anchor(&self.graph, e.from)?;
        let (b, sb) = port_anchor(&self.graph, e.to)?;
        let key: EdgeKey = (a, sa, b, sb, e.shape);
        let geo = match (
            self.cache.edge_keys.get(&e.id),
            self.cache.edge_lookup.get(&e.id),
        ) {
            (Some(k), Some(g)) if *k == key => g.clone(),
            _ => Rc::new(path_between(a, sa, b, sb, e.shape)),
        };
        Some((key, geo))
    }

    /// 结构（节点集合、边的端口与形状）没变、只是节点移动或缩放时，只更新动过的节点
    /// 和连到它们的边（F8：拖动 200 个节点时不必重建 5,000 节点 / 8,000 边的索引）。
    fn refresh_cache_incremental(&mut self) -> bool {
        if self.cache.revision == u64::MAX
            || self.graph.node_count() != self.cache.nodes.len()
            || self.graph.edge_count() != self.cache.edge_ends.len()
        {
            return false;
        }
        let same_edges = self.graph.edges().all(|e| {
            self.cache
                .edge_ends
                .get(&e.id)
                .is_some_and(|x| x.0 == e.from && x.1 == e.to && x.2 == e.shape)
        });
        if !same_edges {
            return false;
        }
        let mut moved = HashSet::new();
        for id in self.graph.node_ids() {
            let Some(old) = self.cache.nodes.rect(*id) else {
                return false;
            };
            let Some(new) = self.graph.world_rect(*id) else {
                return false;
            };
            if old != new {
                moved.insert(*id);
            }
        }
        // 绘制顺序（置顶会改变它）。
        self.cache.order = self
            .graph
            .node_ids()
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, i))
            .collect();
        if moved.is_empty() {
            return true;
        }
        for id in &moved {
            if let Some(r) = self.graph.world_rect(*id) {
                self.cache.nodes.insert(*id, r);
            }
        }
        let affected: Vec<EdgeId> = self
            .cache
            .edge_ends
            .iter()
            .filter(|(_, x)| moved.contains(&x.3) || moved.contains(&x.4))
            .map(|(id, _)| *id)
            .collect();
        for id in affected {
            let Some(e) = self.graph.edge(id) else {
                continue;
            };
            if let Some((key, geo)) = self.edge_geometry_for(e) {
                self.cache.edge_index.insert(id, geo.bounds);
                self.cache.edge_lookup.insert(id, geo);
                self.cache.edge_keys.insert(id, key);
            }
        }
        true
    }

    fn rebuild_cache(&mut self) {
        let mut nodes = SpatialGrid::new(GRID_CELL);
        let mut order = HashMap::with_capacity(self.graph.node_count());
        for (i, id) in self.graph.node_ids().iter().enumerate() {
            order.insert(*id, i);
            if let Some(r) = self.graph.world_rect(*id) {
                nodes.insert(*id, r);
            }
        }
        let n = self.graph.edge_count();
        let mut edge_keys = HashMap::with_capacity(n);
        let mut edge_ends = HashMap::with_capacity(n);
        let mut edge_index = SpatialGrid::new(GRID_CELL);
        let mut edge_lookup = HashMap::with_capacity(n);
        for e in self.graph.edges() {
            let (Some(fa), Some(fb)) = (self.port_node(e.from), self.port_node(e.to)) else {
                continue;
            };
            edge_ends.insert(e.id, (e.from, e.to, e.shape, fa, fb));
            if let Some((key, geo)) = self.edge_geometry_for(e) {
                edge_index.insert(e.id, geo.bounds);
                edge_lookup.insert(e.id, geo);
                edge_keys.insert(e.id, key);
            }
        }
        self.cache = DerivedCache {
            revision: self.graph.revision(),
            nodes,
            order,
            edge_index,
            edge_lookup,
            edge_keys,
            edge_ends,
        };
    }

    fn prune_selection(&mut self) {
        let g = &self.graph;
        self.selection.retain(|id| g.node(*id).is_some());
        self.edge_selection.retain(|id| g.edge(*id).is_some());
    }

    // ---------- 命中测试 ----------

    /// 最上层（绘制顺序最后）的节点。
    fn hit_node(&mut self, world: Vec2) -> Option<NodeId> {
        self.refresh_cache();
        let probe = Rect::from_corners(world, world);
        self.cache
            .nodes
            .query(&probe)
            .into_iter()
            .filter(|id| {
                self.graph
                    .world_rect(*id)
                    .is_some_and(|r| r.contains(world))
            })
            .max_by_key(|id| self.cache.order.get(id).copied().unwrap_or(0))
    }

    /// `radius` 为屏幕 px；可按方向过滤。返回最近的端口。
    fn hit_port(
        &mut self,
        world: Vec2,
        radius: f32,
        want: Option<PortDirection>,
    ) -> Option<PortId> {
        self.refresh_cache();
        let r = radius / self.viewport.zoom;
        let probe = Rect::from_corners(world, world).inflate(r);
        let mut best: Option<(f32, PortId)> = None;
        for node in self.cache.nodes.query(&probe) {
            for p in self.graph.ports_of(node) {
                if want.is_some_and(|w| w != p.direction) {
                    continue;
                }
                let Some((a, _)) = port_anchor(&self.graph, p.id) else {
                    continue;
                };
                let d = a.distance(world);
                if d <= r && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, p.id));
                }
            }
        }
        best.map(|(_, id)| id)
    }

    /// 距离最近的边（容差为屏幕 px）。
    fn hit_edge(&mut self, world: Vec2, radius: f32) -> Option<EdgeId> {
        self.refresh_cache();
        let r = radius / self.viewport.zoom;
        self.cache
            .edge_index
            .query_point(world, r)
            .into_iter()
            .filter_map(|id| {
                let d = self.cache.edge_lookup.get(&id)?.distance_to(world);
                (d <= r).then_some((d, id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// `id` 是否是 `roots` 之一或其后代。
    fn in_subtree(&self, id: NodeId, roots: &HashSet<NodeId>) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            if roots.contains(&c) {
                return true;
            }
            cur = self.graph.node(c).and_then(|n| n.parent);
        }
        false
    }

    /// 被拖动的包围盒（已含增量）相对可见的其他节点的对齐吸附。
    fn compute_align(&mut self, moving: Rect, roots: &HashSet<NodeId>) -> AlignSnap {
        self.refresh_cache();
        let tol = ALIGN_SNAP_RADIUS / self.viewport.zoom;
        let area = match self.view_size() {
            Some(v) => self.viewport.visible_world_rect(v),
            None => moving.inflate(1024.0),
        };
        let others: Vec<Rect> = self
            .cache
            .nodes
            .query(&area)
            .into_iter()
            .filter(|id| !self.in_subtree(*id, roots))
            .filter_map(|id| self.graph.world_rect(id))
            .collect();
        align_snap(moving, &others, tol)
    }

    /// 小地图的坐标变换与其在画布内的左上角（屏幕坐标）。
    fn minimap_transform(&self) -> Option<(MinimapTransform, Vec2)> {
        let view = self.view_size()?;
        let visible = self.viewport.visible_world_rect(view);
        let content = self.graph.bounds().map_or(visible, |b| b.union(visible));
        let t = MinimapTransform::new(
            content,
            Size2::new(MINIMAP_WIDTH, MINIMAP_HEIGHT),
            MINIMAP_PADDING,
        );
        let origin = Vec2::new(
            view.w - MINIMAP_WIDTH - OVERLAY_MARGIN,
            view.h - MINIMAP_HEIGHT - OVERLAY_MARGIN,
        );
        Some((t, origin))
    }

    /// 把视口中心移到小地图上 `local`（画布坐标）对应的世界点。
    fn center_from_minimap(
        &mut self,
        t: &MinimapTransform,
        origin: Vec2,
        local: Vec2,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = t.to_world(local.minus(origin));
        let center = self.viewport.screen_to_world(self.view_center());
        self.viewport
            .pan_by(center.minus(target).scale(self.viewport.zoom));
        self.viewport_changed(window, cx);
    }

    fn on_minimap_down(
        &mut self,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        self.stop_view_animation();
        let local = self.local(ev.position);
        let Some((transform, origin)) = self.minimap_transform() else {
            return;
        };
        self.center_from_minimap(&transform, origin, local, window, cx);
        self.drag = Some(Drag::Minimap { transform, origin });
        cx.stop_propagation();
        cx.notify();
    }

    fn on_right_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        let Some(handler) = self.on_context_menu.clone() else {
            return;
        };
        let world = self.viewport.screen_to_world(self.local(ev.position));
        let target = if let Some(n) = self.hit_node(world) {
            ContextTarget::Node(n)
        } else if let Some(e) = self.hit_edge(world, EDGE_HIT_RADIUS) {
            ContextTarget::Edge(e)
        } else {
            ContextTarget::Pane
        };
        // 与桌面习惯一致：右键未选中的元素时先改为选中它。
        if self.interactive {
            match target {
                ContextTarget::Node(n) if !self.selection.contains(&n) => {
                    self.selection = HashSet::from([n]);
                    self.edge_selection.clear();
                }
                ContextTarget::Edge(e) if !self.edge_selection.contains(&e) => {
                    self.selection.clear();
                    self.edge_selection = HashSet::from([e]);
                }
                _ => {}
            }
        }
        cx.stop_propagation();
        cx.notify();
        handler(&target, ev.position, window, cx);
    }

    /// 选中边的源端把手：返回 (边, 固定的目标端口)。
    fn hit_selected_edge_source(&self, world: Vec2) -> Option<(EdgeId, PortId)> {
        let r = PORT_HIT_RADIUS / self.viewport.zoom;
        self.edge_selection.iter().find_map(|id| {
            let e = self.graph.edge(*id)?;
            let (a, _) = port_anchor(&self.graph, e.from)?;
            (a.distance(world) <= r).then_some((e.id, e.to))
        })
    }

    /// 被选中且祖先未被选中的节点（拖拽 / 复制的根）。
    fn selection_roots(&self) -> Vec<NodeId> {
        let mut roots: Vec<NodeId> = self
            .selection
            .iter()
            .copied()
            .filter(|id| {
                !self
                    .selection
                    .iter()
                    .any(|other| other != id && self.graph.is_ancestor(*other, *id))
            })
            .collect();
        roots.sort_by_key(|id| self.cache.order.get(id).copied().unwrap_or(usize::MAX));
        roots
    }

    // ---------- 指针 ----------

    fn on_left_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        self.stop_view_animation();
        self.history.seal();
        let local = self.local(ev.position);
        let world = self.viewport.screen_to_world(local);
        let additive = ev.modifiers.shift || ev.modifiers.secondary(cx) || ev.modifiers.control;

        if !self.interactive {
            self.drag = Some(Drag::Pan {
                last: ev.position,
                start: local,
                moved: false,
                clear_on_click: false,
            });
        } else if let Some((edge, fixed)) = self.hit_selected_edge_source(world) {
            // 选中边的源端把手：固定目标端，拖动源端重新连接。
            self.drag = Some(Drag::Connect(ConnectDrag {
                origin: fixed,
                replacing: Some(edge),
                pointer: world,
                target: None,
                error: None,
            }));
        } else if let Some(port) = self.hit_port(world, PORT_HIT_RADIUS, None) {
            self.begin_connect(port, world);
        } else if let Some(node) = self.hit_node(world) {
            if !additive {
                self.edge_selection.clear();
            }
            if additive {
                if !self.selection.remove(&node) {
                    self.selection.insert(node);
                }
            } else if !self.selection.contains(&node) {
                self.selection = HashSet::from([node]);
            }
            if self.selection.contains(&node) {
                let origins = self
                    .selection_roots()
                    .into_iter()
                    .filter_map(|id| self.graph.node(id).map(|n| (id, n.pos)))
                    .collect();
                self.drag = Some(Drag::Nodes {
                    start: local,
                    origins,
                    moved: false,
                    base: None,
                });
            }
        } else if let Some(edge) = self.hit_edge(world, EDGE_HIT_RADIUS) {
            if additive {
                if !self.edge_selection.remove(&edge) {
                    self.edge_selection.insert(edge);
                }
            } else {
                self.selection.clear();
                self.edge_selection = HashSet::from([edge]);
            }
        } else if ev.modifiers.shift {
            self.drag = Some(Drag::Marquee {
                start: local,
                current: local,
                base: self.selection.clone(),
            });
        } else {
            self.drag = Some(Drag::Pan {
                last: ev.position,
                start: local,
                moved: false,
                clear_on_click: !additive,
            });
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn on_middle_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        self.stop_view_animation();
        self.drag = Some(Drag::Pan {
            last: ev.position,
            start: self.local(ev.position),
            moved: false,
            clear_on_click: false,
        });
        cx.notify();
    }

    fn begin_connect(&mut self, port: PortId, world: Vec2) {
        let Some(p) = self.graph.port(port) else {
            return;
        };
        // 从已占用的输入端拖动 = 拾起最后一条边重新连接（xyflow 的 reconnect 手感）。
        let (origin, replacing) = match (p.direction, self.graph.edges_of_port(port).last()) {
            (PortDirection::Input, Some(e)) => match self.graph.edge(*e) {
                Some(edge) => (edge.from, Some(edge.id)),
                None => (port, None),
            },
            _ => (port, None),
        };
        self.drag = Some(Drag::Connect(ConnectDrag {
            origin,
            replacing,
            pointer: world,
            target: None,
            error: None,
        }));
    }

    fn on_drag_move(
        &mut self,
        position: gpui_kit::Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let local = self.local(position);
        let zoom = self.viewport.zoom;
        let now = self.motion_now(cx);
        let Some(drag) = self.drag.take() else {
            return;
        };
        let drag = match drag {
            Drag::Pan {
                last,
                start,
                moved,
                clear_on_click,
            } => {
                let d = position - last;
                self.viewport
                    .pan_by(Vec2::new(f32::from(d.x), f32::from(d.y)));
                self.viewport_changed(window, cx);
                Drag::Pan {
                    last: position,
                    start,
                    moved: moved || local.distance(start) > DRAG_THRESHOLD,
                    clear_on_click,
                }
            }
            Drag::Nodes {
                start,
                origins,
                moved,
                mut base,
            } => {
                let moved = moved || local.distance(start) > DRAG_THRESHOLD;
                if moved && let Some((_, first)) = origins.first() {
                    if base.is_none() {
                        // 首次移动前图里仍是原位置。
                        base = origins
                            .iter()
                            .filter_map(|(id, _)| self.graph.world_rect(*id))
                            .reduce(|a, b| a.union(b));
                    }
                    let raw = local.minus(start).scale(1.0 / zoom);
                    let mut delta = raw;
                    if let Some(g) = self.snap_grid {
                        delta = first.plus(delta).snap(g).minus(*first);
                    }
                    self.guides.clear();
                    if self.align_guides
                        && let Some(b) = base
                    {
                        let roots: HashSet<NodeId> = origins.iter().map(|(id, _)| *id).collect();
                        let moving = Rect {
                            min: b.min.plus(delta),
                            max: b.max.plus(delta),
                        };
                        let snap = self.compute_align(moving, &roots);
                        // 参考线优先于网格：对齐的轴上取消网格取整。
                        delta = delta.plus(Vec2::new(snap.dx, snap.dy));
                        self.guides = snap.guides;
                    }
                    let moves = origins.iter().map(|(id, o)| (*id, o.plus(delta))).collect();
                    let _ = self.graph.apply(GraphOp::MoveNodes { moves });
                    // 模型落在吸附位置，显示跟手；松手后弹簧落位（reduced motion 下直接吸附）。
                    let follow = if self.motion.reduced() {
                        Vec2::ZERO
                    } else {
                        raw.minus(delta)
                    };
                    for (id, _) in &origins {
                        self.motion.set_live_offset(*id, follow);
                    }
                    cx.notify();
                }
                Drag::Nodes {
                    start,
                    origins,
                    moved,
                    base,
                }
            }
            Drag::Minimap { transform, origin } => {
                self.center_from_minimap(&transform, origin, local, window, cx);
                Drag::Minimap { transform, origin }
            }
            Drag::Marquee { start, base, .. } => {
                let rect = Rect::from_corners(
                    self.viewport.screen_to_world(start),
                    self.viewport.screen_to_world(local),
                );
                let mut sel = base.clone();
                sel.extend(self.graph.nodes_in_rect(&rect, true));
                self.selection = sel;
                cx.notify();
                Drag::Marquee {
                    start,
                    current: local,
                    base,
                }
            }
            Drag::Connect(mut c) => {
                c.pointer = self.viewport.screen_to_world(local);
                let want = match self.graph.port(c.origin).map(|p| p.direction) {
                    Some(PortDirection::Output) => PortDirection::Input,
                    _ => PortDirection::Output,
                };
                c.target = self.hit_port(c.pointer, CONNECT_SNAP_RADIUS, Some(want));
                self.motion.target_changed(c.target, now);
                c.error = c.target.and_then(|t| {
                    let (from, to) = DefaultValidator::normalise(&self.graph, c.origin, t)?;
                    if let Some(e) = c.replacing.and_then(|e| self.graph.edge(e))
                        && e.from == from
                        && e.to == to
                    {
                        return None;
                    }
                    self.validator
                        .validate(&self.graph, from, to, c.replacing)
                        .err()
                });
                cx.notify();
                Drag::Connect(c)
            }
        };
        self.drag = Some(drag);
    }

    fn on_drag_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let now = self.motion_now(cx);
        self.motion.release(now);
        self.motion.target_changed(None, now);
        match drag {
            Drag::Pan {
                moved,
                clear_on_click,
                ..
            } => {
                if !moved && clear_on_click {
                    self.selection.clear();
                    self.edge_selection.clear();
                }
            }
            Drag::Minimap { .. } => {}
            Drag::Nodes { origins, moved, .. } => {
                self.guides.clear();
                if moved {
                    self.history
                        .record(GraphOp::MoveNodes { moves: origins }, "移动节点", None);
                }
            }
            Drag::Marquee { .. } => {}
            Drag::Connect(c) => self.finish_connect(c, window, cx),
        }
        cx.notify();
    }

    fn finish_connect(&mut self, c: ConnectDrag, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(err) = c.error {
            if let Some(t) = c.target {
                let now = self.motion_now(cx);
                self.motion.reject(t, now);
            }
            if let Some(h) = self.on_connect_error.clone() {
                h(&err, window, cx);
            }
            self.last_connect_error = Some(err);
            return;
        }
        let normalised = c
            .target
            .and_then(|t| DefaultValidator::normalise(&self.graph, c.origin, t));
        let op = match (
            normalised,
            c.replacing.and_then(|e| self.graph.edge(e).cloned()),
        ) {
            (Some((from, to)), Some(old)) if old.from == from && old.to == to => None,
            (Some((from, to)), Some(old)) => Some((
                GraphOp::SetEdge {
                    edge: Edge { from, to, ..old },
                },
                "重新连接",
            )),
            (Some((from, to)), None) => {
                let mut edge = Edge::new(self.graph.alloc_edge_id(), from, to);
                edge.shape = self.new_edge_shape;
                Some((GraphOp::AddEdge { edge }, "连线"))
            }
            (None, Some(old)) => Some((GraphOp::RemoveEdge { id: old.id }, "断开连线")),
            (None, None) => None,
        };
        if let Some((op, label)) = op {
            self.last_connect_error = None;
            let _ = self.history.commit(&mut self.graph, op, label);
        }
    }

    fn on_scroll(&mut self, ev: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_view_animation();
        let delta = ev.delta.pixel_delta(px(LINE_HEIGHT));
        let (dx, dy) = (f32::from(delta.x), f32::from(delta.y));
        if ev.modifiers.secondary(cx) || ev.modifiers.control {
            let anchor = self.local(ev.position);
            // 行滚动（鼠标滚轮）一格约 20 px；像素滚动（触控板）细腻连续。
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
        self.viewport_changed(window, cx);
    }

    fn on_pinch(&mut self, ev: &PinchEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_view_animation();
        let anchor = self.local(ev.position);
        self.viewport.zoom_by_at(1.0 + ev.delta, anchor);
        self.viewport_changed(window, cx);
    }

    // ---------- 键盘 ----------

    fn delete_selection(&mut self, label: &'static str, now: f64) {
        let nodes: Vec<NodeId> = self.selection_roots();
        let mut edges: Vec<EdgeId> = self.edge_selection.iter().copied().collect();
        edges.sort();
        if nodes.is_empty() && edges.is_empty() {
            return;
        }
        let roots: HashSet<NodeId> = nodes.iter().copied().collect();
        let doomed: Vec<(arc_flow_core::Node, Rect)> = self
            .graph
            .node_ids()
            .iter()
            .filter(|id| self.in_subtree(**id, &roots))
            .filter_map(|id| Some((self.graph.node(*id)?.clone(), self.graph.world_rect(*id)?)))
            .collect();
        let op = self.graph.delete_ops(&nodes, &edges);
        if self.history.commit(&mut self.graph, op, label).is_ok() {
            for (node, rect) in doomed {
                self.motion.node_removed(node, rect, now);
            }
        }
        self.prune_selection();
    }

    fn copy_selection(&mut self) {
        let roots = self.selection_roots();
        if !roots.is_empty() {
            self.clipboard = Some(self.graph.copy_nodes(&roots));
            self.paste_count = 0;
        }
    }

    fn paste(&mut self, clip: &Clip, steps: u32, label: &'static str) {
        if clip.is_empty() {
            return;
        }
        let offset = PASTE_OFFSET * steps as f32;
        let (op, roots) = self.graph.paste_op(clip, Vec2::new(offset, offset));
        if self.history.commit(&mut self.graph, op, label).is_ok() {
            self.selection = roots.into_iter().collect();
        }
    }

    fn nudge(&mut self, d: Vec2) {
        let moves: Vec<(NodeId, Vec2)> = self
            .selection_roots()
            .into_iter()
            .filter_map(|id| self.graph.node(id).map(|n| (id, n.pos.plus(d))))
            .collect();
        let _ = self.history.commit_merged(
            &mut self.graph,
            GraphOp::MoveNodes { moves },
            "微移节点",
            NUDGE_KEY,
        );
    }

    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // 焦点在节点内控件上时不处理，避免 Backspace 删节点。
        if !self.focus.is_focused(window) {
            return;
        }
        let k = &ev.keystroke;
        let m = k.modifiers;
        // 导航不改图，锁定模式下也可用。
        if !m.control && !m.platform && self.on_nav_key(k.key.as_str(), m.shift, m.alt, window, cx)
        {
            cx.stop_propagation();
            return;
        }
        let secondary = m.secondary(cx) || m.control;
        let step = if m.shift {
            NUDGE_STEP_LARGE
        } else {
            NUDGE_STEP
        };
        let editing = matches!(
            k.key.as_str(),
            "z" | "y"
                | "a"
                | "x"
                | "v"
                | "d"
                | "backspace"
                | "delete"
                | "left"
                | "right"
                | "up"
                | "down"
        );
        if !self.interactive && editing {
            return;
        }
        let mut handled = true;
        match k.key.as_str() {
            "=" | "+" if secondary => self.zoom_by(KEY_ZOOM_STEP, window, cx),
            "-" if secondary => self.zoom_by(1.0 / KEY_ZOOM_STEP, window, cx),
            "0" if secondary => {
                let mut vp = self.target_viewport();
                vp.zoom_to_at(1.0, self.view_center());
                self.animate_viewport(vp, window, cx);
            }
            "1" | "!" if m.shift => self.fit_view(window, cx),
            "z" if secondary && m.shift => self.redo(cx),
            "z" if secondary => self.undo(cx),
            "y" if secondary => self.redo(cx),
            "a" if secondary => {
                self.selection = self.graph.node_ids().iter().copied().collect();
                self.edge_selection = self.graph.edges().map(|e| e.id).collect();
            }
            "c" if secondary => self.copy_selection(),
            "x" if secondary => {
                self.copy_selection();
                let now = self.motion_now(cx);
                self.delete_selection("剪切", now);
            }
            "v" if secondary => {
                if let Some(clip) = self.clipboard.clone() {
                    self.paste_count += 1;
                    self.paste(&clip, self.paste_count, "粘贴");
                }
            }
            "d" if secondary => {
                let clip = self.graph.copy_nodes(&self.selection_roots());
                self.paste(&clip, 1, "复制副本");
            }
            "backspace" | "delete" => {
                let now = self.motion_now(cx);
                self.delete_selection("删除", now);
            }
            "escape" => {
                if self.drag.is_some() {
                    // 取消拖拽：节点回到原位，不记历史。
                    if let Some(Drag::Nodes {
                        origins,
                        moved: true,
                        ..
                    }) = self.drag.take()
                    {
                        let _ = self.graph.apply(GraphOp::MoveNodes { moves: origins });
                    }
                    self.motion.cancel_live();
                    self.guides.clear();
                } else {
                    self.selection.clear();
                    self.edge_selection.clear();
                }
            }
            "left" => self.nudge(Vec2::new(-step, 0.0)),
            "right" => self.nudge(Vec2::new(step, 0.0)),
            "up" => self.nudge(Vec2::new(0.0, -step)),
            "down" => self.nudge(Vec2::new(0.0, step)),
            _ => handled = false,
        }
        if handled {
            cx.stop_propagation();
            cx.notify();
        }
    }
}

impl Render for FlowCanvas {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.fit_pending
            && let (Some(view), Some(world)) = (self.view_size(), self.graph.bounds())
        {
            self.viewport.fit(&world, view, FIT_PADDING);
            self.fit_pending = false;
        }
        let now = self.motion_now(cx);
        if let Some((vp, done)) = self
            .motion
            .view_sample(&self.viewport, self.view_center(), now)
        {
            self.viewport = vp;
            if done {
                self.motion.finish_view();
                self.view_target = None;
                if let Some(h) = self.on_viewport_change.clone() {
                    h(&self.viewport, window, cx);
                }
            }
        }
        self.refresh_cache();
        self.sync_presence(now);
        let animating = self.motion.tick(now);

        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let vp = self.viewport;
        // 首帧尚无尺寸：先按一块足够大的区域裁剪，布局后立即重绘。
        let view = self.view_size().unwrap_or(Size2::new(4096.0, 4096.0));
        let visible = vp.visible_world_rect(view).inflate(CULL_MARGIN);

        let hidden_edge = self.connect_drag().and_then(|c| c.replacing);
        let vkey = (
            self.graph.revision(),
            [
                vp.offset.x.to_bits(),
                vp.offset.y.to_bits(),
                vp.zoom.to_bits(),
                view.w.to_bits(),
                view.h.to_bits(),
            ],
            hidden_edge,
        );
        if self.visible_cache.as_ref().is_none_or(|c| c.key != vkey) {
            let mut nodes = self.cache.nodes.query(&visible);
            nodes.sort_by_key(|id| self.cache.order.get(id).copied().unwrap_or(usize::MAX));
            let mut edges: Vec<(EdgeId, Rc<EdgeGeometry>)> = self
                .cache
                .edge_index
                .query(&visible.inflate(ARROW_LENGTH))
                .into_iter()
                .filter(|id| Some(*id) != hidden_edge)
                .filter_map(|id| {
                    let g = self.cache.edge_lookup.get(&id)?;
                    g.bounds
                        .inflate(ARROW_LENGTH)
                        .intersects(&visible)
                        .then(|| (id, g.clone()))
                })
                .collect();
            edges.sort_by_key(|(id, _)| *id);
            self.visible_cache = Some(VisibleCache {
                key: vkey,
                nodes,
                edges,
            });
        }
        let (nodes, edges) = {
            let c = self.visible_cache.as_ref().expect("filled above");
            (c.nodes.clone(), c.edges.clone())
        };
        // 细节层级：大图缩得很小时整体只画外壳；单个节点在屏幕上过小时也降级。
        let global_shell = self.graph.node_count() >= LOD_MIN_NODES && vp.zoom <= LOD_ZOOM;
        // 拖拽降级：拖动节点时暂停边标签与节点阴影。
        let dragging_nodes = matches!(self.drag, Some(Drag::Nodes { moved: true, .. }));
        self.rendered_nodes = nodes.len();
        self.rendered_edges = edges.len();

        // ---- 第 1 层：点阵 + 边 ----
        let offsets_on = self.motion.has_offsets();
        let node_of = |port: PortId| self.graph.port(port).map(|p| p.node);
        let edge_paint: Vec<(Rc<EdgeGeometry>, EdgeState, Marker, bool, f32)> = edges
            .iter()
            .filter_map(|(id, g)| {
                let e = self.graph.edge(*id)?;
                let mut geo = g.clone();
                if offsets_on {
                    // 落位动画中的节点：边端点跟随显示位置，不和节点脱开。
                    let o1 = node_of(e.from).map_or(Vec2::ZERO, |n| self.visual_offset(n, now));
                    let o2 = node_of(e.to).map_or(Vec2::ZERO, |n| self.visual_offset(n, now));
                    if (o1 != Vec2::ZERO || o2 != Vec2::ZERO)
                        && let (Some((a, sa)), Some((b, sb))) = (
                            port_anchor(&self.graph, e.from),
                            port_anchor(&self.graph, e.to),
                        )
                    {
                        geo = Rc::new(path_between(a.plus(o1), sa, b.plus(o2), sb, e.shape));
                    }
                }
                Some((
                    geo,
                    e.state,
                    if global_shell {
                        Marker::None
                    } else {
                        e.marker_end
                    },
                    self.edge_selection.contains(id),
                    self.motion.draw_progress(*id, now),
                ))
            })
            .collect();
        // 选中边两端的把手（源端可拖动重新连接）。
        let edge_handles: Vec<Vec2> = edge_paint
            .iter()
            .filter(|e| e.3)
            .flat_map(|(g, ..)| [g.points[0], *g.points.last().expect("non-empty")])
            .collect();
        let dash_phase = self.motion.dash_phase(now);
        let has_active = edge_paint.iter().any(|e| e.1 == EdgeState::Active);
        let edge_colors = EdgeColors {
            idle: colors.border_strong,
            selected: colors.accent,
            active: colors.accent,
            error: colors.danger,
        };
        let grid_color = colors.border;
        let bounds_cell = self.bounds.clone();
        let had_bounds = bounds_cell.get().is_some();
        let dragging = self.drag.is_some();
        let entity = cx.entity();
        let back_layer = canvas(
            move |b, window, _| {
                let changed = bounds_cell.get() != Some(b);
                bounds_cell.set(Some(b));
                if changed && !had_bounds {
                    window.refresh();
                }
            },
            move |b, _, window, _| {
                if dragging {
                    // 拖拽期间在窗口层捕获指针：移出画布也能继续，并在任意处松手结束。
                    let e_move = entity.clone();
                    window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                        if phase.bubble() {
                            e_move
                                .update(cx, |this, cx| this.on_drag_move(ev.position, window, cx));
                        }
                    });
                    let e_up = entity.clone();
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                        if phase.bubble() {
                            e_up.update(cx, |this, cx| this.on_drag_end(window, cx));
                        }
                    });
                }
                paint_grid(b, &vp, grid_color, window);
                // 同色同宽的普通边合并成一条路径；选中、运行中、出错、正在绘入的单独画。
                let batch: Vec<(&EdgeGeometry, Marker)> = edge_paint
                    .iter()
                    .filter(|e| e.1 == EdgeState::Idle && !e.3 && e.4 >= 1.0)
                    .map(|e| (&*e.0, e.2))
                    .collect();
                paint_edge_batch(b, &vp, &batch, edge_colors.idle, global_shell, window);
                for (g, state, marker, selected, progress) in edge_paint
                    .iter()
                    .filter(|e| !(e.1 == EdgeState::Idle && !e.3 && e.4 >= 1.0))
                {
                    let ep = EdgePaint {
                        geometry: g,
                        state: *state,
                        marker: *marker,
                        selected: *selected,
                        progress: *progress,
                        dash_phase,
                    };
                    paint_edge(b, &vp, &ep, &edge_colors, window);
                }
            },
        )
        .absolute()
        .size_full();

        // ---- 第 2 层：边标签 ----
        let labels: Vec<_> = edges
            .iter()
            .filter(|_| !(global_shell || dragging_nodes))
            .filter_map(|(id, g)| {
                let label = self.graph.edge(*id)?.label.clone()?;
                let p = vp.world_to_screen(g.label);
                Some(
                    div()
                        .absolute()
                        .left(px(p.x))
                        .top(px(p.y))
                        .w(px(0.0))
                        .h(px(0.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .flex_none()
                                .px(px(f32::from(Spacing::S2) * vp.zoom))
                                .py(px(2.0 * vp.zoom))
                                .rounded(Radii::PILL)
                                .bg(colors.surface_raised)
                                .border_1()
                                .border_color(colors.border)
                                .text_size(px(f32::from(Typography::TEXT_XS) * vp.zoom))
                                .text_color(colors.text_secondary)
                                .whitespace_nowrap()
                                .child(label.to_string()),
                        ),
                )
            })
            .collect();

        // ---- 第 3 层：节点 ----
        let mut node_elements = Vec::with_capacity(nodes.len());
        let mut port_paint: Vec<Vec2> = Vec::new();
        let pulse = self.motion.pulse(now);
        let mut has_running = false;
        let active = self.active_node();
        let locale = cx.arc_locale();
        self.ensure_reading_order();
        let total = self.graph.node_count();
        // LOD 外壳与点：(屏幕矩形, 层级, 是否高亮)，在一个 canvas 里批量画。
        let mut shells: Vec<(Rect, Lod, bool)> = Vec::new();
        // 删除后的残影画在最底下，避免挡住仍在的节点。
        for (ghost, appear) in self.motion.ghosts(now) {
            let s = scale_about_center(vp.world_rect_to_screen(&ghost.rect), appear.scale);
            let ctx = NodeRenderCtx {
                zoom: vp.zoom * appear.scale,
                selected: false,
                colors: &colors,
                mode: theme.mode,
                pulse,
                interacting: false,
            };
            let renderer = self
                .renderers
                .get(&ghost.node.kind)
                .unwrap_or(&self.default_renderer)
                .clone();
            let content = renderer.render(&ghost.node, &ctx, window, cx);
            node_elements.push(
                div()
                    .id(ElementId::NamedInteger(
                        format!("{}-ghost", self.id).into(),
                        ghost.node.id.0,
                    ))
                    .absolute()
                    .left(px(s.min.x))
                    .top(px(s.min.y))
                    .w(px(s.width()))
                    .h(px(s.height()))
                    .opacity(appear.opacity)
                    .child(content)
                    .into_any_element(),
            );
        }
        for id in &nodes {
            let (Some(node), Some(rect)) = (self.graph.node(*id), self.graph.world_rect(*id))
            else {
                continue;
            };
            has_running |= node.status == arc_flow_core::NodeStatus::Running;
            let offset = self.visual_offset(*id, now);
            let appear: Appear = self.motion.enter_sample(*id, now);
            let moved = Rect {
                min: rect.min.plus(offset),
                max: rect.max.plus(offset),
            };
            let s = scale_about_center(vp.world_rect_to_screen(&moved), appear.scale);
            let lod = if active == Some(*id) {
                // 键盘当前节点始终完整渲染，读屏才能把它报告为焦点。
                Lod::Full
            } else if s.height() < LOD_DOT_PX {
                Lod::Dot
            } else if global_shell || s.height() < LOD_SHELL_PX {
                Lod::Shell
            } else {
                Lod::Full
            };
            if lod != Lod::Full {
                let selected = self.selection.contains(id);
                let running = node.status == arc_flow_core::NodeStatus::Running;
                shells.push((s, lod, selected || running));
                continue;
            }
            let ctx = NodeRenderCtx {
                zoom: vp.zoom * appear.scale,
                selected: self.selection.contains(id),
                colors: &colors,
                mode: theme.mode,
                pulse,
                interacting: dragging_nodes,
            };
            let renderer = self
                .renderers
                .get(&node.kind)
                .unwrap_or(&self.default_renderer)
                .clone();
            let content = renderer.render(node, &ctx, window, cx);
            node_elements.push(
                div()
                    .id(ElementId::NamedInteger(self.id.clone(), id.0))
                    .test_support()
                    .role(Role::Group)
                    .aria_label(SharedString::from(node.label.to_string()))
                    .aria_description(SharedString::from(a11y::describe_node(
                        &self.graph,
                        *id,
                        locale,
                    )))
                    .aria_selected(self.selection.contains(id))
                    .aria_position_in_set(self.reading_order.1.get(id).copied().unwrap_or(0) + 1)
                    .aria_size_of_set(total)
                    .when(active == Some(*id), |d| d.aria_active_descendant())
                    .absolute()
                    .left(px(s.min.x))
                    .top(px(s.min.y))
                    .w(px(s.width()))
                    .h(px(s.height()))
                    .when(appear.opacity < 1.0, |d| d.opacity(appear.opacity))
                    .child(content)
                    .into_any_element(),
            );
            port_paint.extend(
                self.graph
                    .ports_of(*id)
                    .filter_map(|p| port_anchor(&self.graph, p.id))
                    .map(|(a, _)| a.plus(offset)),
            );
        }

        let full_count = node_elements.len() - self.motion.ghosts(now).count();
        let shell_count = shells.iter().filter(|s| s.1 == Lod::Shell).count();
        self.rendered_lod = (full_count, shell_count, shells.len() - shell_count);
        let shell_fill = colors.surface_raised;
        let shell_border = colors.border_strong;
        let shell_accent = colors.accent;
        let shell_radius = f32::from(Radii::CONTROL) * vp.zoom;
        let shell_layer = (!shells.is_empty()).then(|| {
            canvas(
                |_, _, _| {},
                move |b, _, window, _| {
                    for (r, lod, hot) in &shells {
                        let border = if *hot { shell_accent } else { shell_border };
                        match lod {
                            Lod::Dot => {
                                let c = r.center();
                                let w = r.width().max(LOD_DOT_MIN);
                                let h = r.height().max(LOD_DOT_MIN);
                                window.paint_quad(gpui_kit::fill(
                                    Bounds {
                                        origin: gpui_kit::point(
                                            b.origin.x + px(c.x - w / 2.0),
                                            b.origin.y + px(c.y - h / 2.0),
                                        ),
                                        size: size(px(w), px(h)),
                                    },
                                    border,
                                ));
                            }
                            _ => {
                                let radius = shell_radius.min(r.height() / 2.0);
                                window.paint_quad(quad(
                                    Bounds {
                                        origin: gpui_kit::point(
                                            b.origin.x + px(r.min.x),
                                            b.origin.y + px(r.min.y),
                                        ),
                                        size: size(px(r.width()), px(r.height())),
                                    },
                                    Corners::all(px(radius)),
                                    shell_fill,
                                    Edges::all(px(1.0)),
                                    border,
                                    BorderStyle::Solid,
                                ));
                            }
                        }
                    }
                },
            )
            .absolute()
            .size_full()
        });

        // ---- 第 4 层：端口、连线草稿、框选（canvas 无命中区，不拦截指针） ----
        let port_fill = colors.surface_raised;
        let port_stroke = colors.border_strong;
        let draft = self.connect_drag().and_then(|c| {
            let (a, side) = port_anchor(&self.graph, c.origin)?;
            let (end, end_side) = match c.target.and_then(|t| port_anchor(&self.graph, t)) {
                Some(t) => t,
                None => (c.pointer, infer_target_side(a, side, c.pointer)),
            };
            let geo = path_between(a, side, end, end_side, self.new_edge_shape);
            let target = c.target.and_then(|t| {
                let (a, _) = port_anchor(&self.graph, t)?;
                let (scale, glow) = self.motion.target_sample(t, now);
                Some((a, scale, glow))
            });
            Some((geo, target, c.error.is_some()))
        });
        let shake = self.motion.shake(now).and_then(|(port, dx)| {
            let (a, _) = port_anchor(&self.graph, port)?;
            let node = self.graph.port(port)?.node;
            Some((a.plus(self.visual_offset(node, now)), dx))
        });
        let marquee = match &self.drag {
            Some(Drag::Marquee { start, current, .. }) => {
                Some(Rect::from_corners(*start, *current))
            }
            _ => None,
        };
        let accent = colors.accent;
        let danger = colors.danger;
        let guides: Vec<(Vec2, Vec2)> = self
            .guides
            .iter()
            .map(|g| (vp.world_to_screen(g.from), vp.world_to_screen(g.to)))
            .collect();
        let front_layer = canvas(
            |_, _, _| {},
            move |b, _, window, _| {
                for a in &port_paint {
                    paint_port(b, &vp, *a, port_fill, port_stroke, window);
                }
                for h in &edge_handles {
                    paint_port(b, &vp, *h, port_fill, accent, window);
                }
                if let Some((geo, target, invalid)) = &draft {
                    let color = if *invalid { danger } else { accent };
                    let ep = EdgePaint {
                        geometry: geo,
                        state: EdgeState::Idle,
                        marker: Marker::None,
                        selected: true,
                        progress: 1.0,
                        dash_phase: 0.0,
                    };
                    let colors = EdgeColors {
                        idle: color,
                        selected: color,
                        active: color,
                        error: color,
                    };
                    paint_edge(b, &vp, &ep, &colors, window);
                    if let Some((t, scale, glow)) = target {
                        if let Some(g) = glow {
                            // 吸附光晕：从端口向外扩散并淡出。
                            let c = vp.world_to_screen(*t);
                            let r = PORT_RADIUS * vp.zoom * (1.0 + (TARGET_GLOW_SCALE - 1.0) * g);
                            window.paint_quad(quad(
                                Bounds {
                                    origin: gpui_kit::point(
                                        b.origin.x + px(c.x - r),
                                        b.origin.y + px(c.y - r),
                                    ),
                                    size: size(px(r * 2.0), px(r * 2.0)),
                                },
                                Corners::all(px(r)),
                                color.opacity(TARGET_GLOW_ALPHA * (1.0 - g)),
                                Edges::default(),
                                color,
                                BorderStyle::Solid,
                            ));
                        }
                        let mut big = vp;
                        big.zoom *= *scale;
                        // 放大后的端口仍以原锚点为中心。
                        big.offset = vp.world_to_screen(*t).minus(t.scale(big.zoom));
                        paint_port(b, &big, *t, port_fill, color, window);
                    }
                }
                if let Some((a, dx)) = shake {
                    let mut shifted = vp;
                    shifted.offset.x += dx;
                    paint_port(b, &shifted, a, port_fill, danger, window);
                }
                for (a, c) in &guides {
                    let r = Rect::from_corners(*a, *c).inflate(GUIDE_WIDTH * 0.5);
                    window.paint_quad(gpui_kit::fill(
                        Bounds {
                            origin: gpui_kit::point(
                                b.origin.x + px(r.min.x),
                                b.origin.y + px(r.min.y),
                            ),
                            size: size(px(r.width()), px(r.height())),
                        },
                        accent,
                    ));
                }
                if let Some(r) = marquee {
                    let origin =
                        gpui_kit::point(b.origin.x + px(r.min.x), b.origin.y + px(r.min.y));
                    window.paint_quad(quad(
                        Bounds {
                            origin,
                            size: size(px(r.width()), px(r.height())),
                        },
                        Corners::default(),
                        accent.opacity(MARQUEE_FILL_ALPHA),
                        Edges::all(px(1.0)),
                        accent,
                        BorderStyle::Solid,
                    ));
                }
            },
        )
        .absolute()
        .size_full();

        // 一次性动画在跑，或有运行中的边 / 节点（虚线流动、边框呼吸）时持续请求下一帧。
        if animating || (!self.motion.reduced() && (has_active || has_running)) {
            window.request_animation_frame();
        }

        // ---- 视口外节点的可访问列表（F9）：裁剪掉的节点以合成节点暴露，读屏可遍历整张图 ----
        let offscreen: Vec<(NodeId, String, String, usize)> = if window.is_a11y_active() {
            let shown: HashSet<NodeId> = nodes.iter().copied().collect();
            let mut list: Vec<(NodeId, String, String, usize)> = self
                .graph
                .node_ids()
                .iter()
                .filter(|id| !shown.contains(id))
                .filter_map(|id| {
                    let n = self.graph.node(*id)?;
                    Some((
                        *id,
                        n.label.to_string(),
                        a11y::describe_node(&self.graph, *id, locale),
                        self.reading_order.1.get(id).copied().unwrap_or(0),
                    ))
                })
                .collect();
            list.sort_by_key(|x| x.3);
            list
        } else {
            Vec::new()
        };
        self.rendered_offscreen = offscreen.len();
        let outline = (!offscreen.is_empty()).then(|| {
            div()
                .id(SharedString::from(format!("{}-offscreen", self.id)))
                .role(Role::List)
                .aria_label(SharedString::from(match locale {
                    arc_tokens::Locale::ZhCn => "视口外的节点",
                    arc_tokens::Locale::EnUs => "Nodes outside the viewport",
                }))
                .absolute()
                .size_0()
                .a11y_synthetic_children(move |b| {
                    for (id, label, desc, pos) in offscreen {
                        let mut node = gpui_kit::accesskit::Node::new(Role::ListItem);
                        node.set_label(label);
                        node.set_description(desc);
                        node.set_position_in_set(pos + 1);
                        node.set_size_of_set(total);
                        let nid = b.synthetic_node_id(id.0);
                        b.push_child(nid, node);
                    }
                })
        });

        // ---- 外围：小地图（右下）与控件栏（左下） ----
        let minimap = self
            .show_minimap
            .then(|| self.minimap_transform())
            .flatten()
            .map(|(t, origin)| {
                let rects: Vec<(Rect, bool)> = self
                    .graph
                    .node_ids()
                    .iter()
                    .filter_map(|id| {
                        let r = self.graph.world_rect(*id)?;
                        Some((t.rect_to_frame(&r), self.selection.contains(id)))
                    })
                    .collect();
                let view_rect = t.rect_to_frame(&vp.visible_world_rect(view));
                minimap_element(
                    ElementId::Name(format!("{}-minimap", self.id).into()),
                    origin,
                    rects,
                    view_rect,
                    &colors,
                    cx.listener(Self::on_minimap_down),
                )
            });
        let controls = self.show_controls.then(|| {
            let this = cx.entity().downgrade();
            let id = self.id.clone();
            let button = |key: &str, icon: IconName, label: &'static str| {
                Button::new(ElementId::Name(format!("{id}-{key}").into()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .icon(icon)
                    .accessibility_label(label)
            };
            let act = |f: fn(&mut FlowCanvas, &mut Window, &mut Context<FlowCanvas>)| {
                let this = this.clone();
                move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                    let _ = this.update(cx, |c, cx| f(c, window, cx));
                }
            };
            div()
                .id(ElementId::Name(format!("{}-controls", self.id).into()))
                .absolute()
                .left(px(OVERLAY_MARGIN))
                .bottom(px(OVERLAY_MARGIN))
                .flex()
                .flex_col()
                .gap(Spacing::S1)
                .p(Spacing::S1)
                .rounded(Radii::CONTROL)
                .bg(colors.surface_raised)
                .border_1()
                .border_color(colors.border)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    button("zoom-in", IconName::ZoomIn, "放大")
                        .on_click(act(|c, w, cx| c.zoom_by(KEY_ZOOM_STEP, w, cx))),
                )
                .child(
                    button("zoom-out", IconName::ZoomOut, "缩小")
                        .on_click(act(|c, w, cx| c.zoom_by(1.0 / KEY_ZOOM_STEP, w, cx))),
                )
                .child(
                    button("fit", IconName::Maximize, "适配视图")
                        .on_click(act(|c, w, cx| c.fit_view(w, cx))),
                )
                .child(
                    button(
                        "lock",
                        if self.interactive {
                            IconName::LockOpen
                        } else {
                            IconName::Lock
                        },
                        if self.interactive {
                            "锁定编辑"
                        } else {
                            "解锁编辑"
                        },
                    )
                    .selected(!self.interactive)
                    .on_click(act(|c, _, cx| c.set_interactive(!c.interactive, cx))),
                )
        });

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Application)
            .aria_label(self.label.clone())
            .aria_description(SharedString::from(a11y::describe_canvas(
                &self.graph,
                locale,
            )))
            .aria_keyshortcuts(a11y::KEY_SHORTCUTS)
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(colors.background)
            .when(matches!(self.drag, Some(Drag::Pan { .. })), |d| {
                d.cursor_grabbing()
            })
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_left_down))
            .on_mouse_down(MouseButton::Middle, cx.listener(Self::on_middle_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_down))
            .on_scroll(cx.listener(Self::on_scroll))
            .on_pinch(cx.listener(Self::on_pinch))
            .on_key_down(cx.listener(Self::on_key))
            .child(back_layer)
            .children(labels)
            .children(shell_layer)
            .children(node_elements)
            .child(front_layer)
            .children(outline)
            .children(minimap)
            .children(controls)
    }
}

/// 以中心为原点缩放矩形（进出场的 0.96→1）。
fn scale_about_center(r: Rect, scale: f32) -> Rect {
    if scale == 1.0 {
        return r;
    }
    let c = r.center();
    let half = Vec2::new(r.width() * 0.5 * scale, r.height() * 0.5 * scale);
    Rect {
        min: c.minus(half),
        max: c.plus(half),
    }
}

/// 小地图面板：节点块、当前视口框。坐标均为面板内的屏幕 px。
fn minimap_element(
    id: ElementId,
    origin: Vec2,
    rects: Vec<(Rect, bool)>,
    view_rect: Rect,
    colors: &arc_tokens::ArcColors,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> gpui_kit::AnyElement {
    let (node_fill, accent) = (colors.border_strong, colors.accent);
    let to_bounds = |b: Bounds<Pixels>, r: &Rect| Bounds {
        origin: gpui_kit::point(b.origin.x + px(r.min.x), b.origin.y + px(r.min.y)),
        size: size(px(r.width().max(1.0)), px(r.height().max(1.0))),
    };
    div()
        .id(id)
        .test_support()
        .role(Role::Group)
        .aria_label(SharedString::from("Minimap"))
        .absolute()
        .left(px(origin.x))
        .top(px(origin.y))
        .w(px(MINIMAP_WIDTH))
        .h(px(MINIMAP_HEIGHT))
        .rounded(Radii::CONTROL)
        .overflow_hidden()
        .bg(colors.surface_raised)
        .border_1()
        .border_color(colors.border)
        .on_mouse_down(MouseButton::Left, on_down)
        .child(
            canvas(
                |_, _, _| {},
                move |b, _, window, _| {
                    for (r, selected) in &rects {
                        let fill = if *selected { accent } else { node_fill };
                        window.paint_quad(gpui_kit::fill(to_bounds(b, r), fill));
                    }
                    window.paint_quad(quad(
                        to_bounds(b, &view_rect),
                        Corners::default(),
                        accent.opacity(MINIMAP_VIEW_FILL_ALPHA),
                        Edges::all(px(1.0)),
                        accent,
                        BorderStyle::Solid,
                    ));
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        AnyElement, Entity, Modifiers, PlatformInput, TestAppContext, TouchPhase,
        VisualTestContext, point, test::TestWindowExt as _,
    };

    const SZ: Size2 = Size2 { w: 160.0, h: 64.0 };

    struct Host {
        canvas: Entity<FlowCanvas>,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(800.0)).h(px(600.0)).child(self.canvas.clone())
        }
    }

    /// 节点内带可聚焦控件的渲染器（模拟输入框）。
    struct FieldRenderer {
        focus: FocusHandle,
    }

    impl NodeRenderer for FieldRenderer {
        fn render(
            &self,
            _: &arc_flow_core::Node,
            _: &NodeRenderCtx,
            _: &mut Window,
            _: &mut App,
        ) -> AnyElement {
            let focus = self.focus.clone();
            div()
                .size_full()
                .child(
                    div()
                        .id("in-node-field")
                        .track_focus(&self.focus)
                        .size(px(40.0))
                        // 等价于 xyflow 的 nodrag：控件自己处理指针，不触发节点拖拽。
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.focus(&focus, cx);
                            cx.stop_propagation();
                        }),
                )
                .into_any_element()
        }
    }

    /// start(0,0)→llm(260,0)→end(520,120)；src(0,200) 与 sink(260,200) 未连；field(520,300)；far 远处。
    fn sample_graph() -> Graph {
        let mut g = Graph::new();
        let (_, _, a) = g.add_node_with("start", Vec2::new(0.0, 0.0), SZ, 0, 1);
        let (_, b_in, b_out) = g.add_node_with("llm", Vec2::new(260.0, 0.0), SZ, 1, 1);
        let (_, c_in, _) = g.add_node_with("end", Vec2::new(520.0, 120.0), SZ, 1, 0);
        let e = g.connect(a[0], b_in[0]).unwrap();
        g.connect(b_out[0], c_in[0]).unwrap();
        let mut edge = g.edge(e).unwrap().clone();
        edge.shape = EdgeShape::SmoothStep {
            radius: 8.0,
            offset: 20.0,
        };
        edge.label = Some("ok".into());
        g.apply(GraphOp::SetEdge { edge }).unwrap();
        g.add_node_with("src", Vec2::new(0.0, 200.0), SZ, 0, 1);
        g.add_node_with("sink", Vec2::new(260.0, 200.0), SZ, 1, 0);
        g.add_node_with("field", Vec2::new(520.0, 300.0), SZ, 0, 0);
        g.add_node_with("far", Vec2::new(20_000.0, 20_000.0), SZ, 0, 0);
        g
    }

    fn id_of(c: &FlowCanvas, kind: &str) -> NodeId {
        c.graph()
            .nodes()
            .find(|n| &*n.kind == kind)
            .map(|n| n.id)
            .unwrap()
    }

    /// 交互测试默认开启 reduced motion，位移与视口变化即时生效；F6 测试用 `setup_with(.., false)`。
    fn setup(cx: &mut TestAppContext) -> (Entity<FlowCanvas>, FocusHandle, &mut VisualTestContext) {
        setup_with(cx, true)
    }

    fn setup_with(
        cx: &mut TestAppContext,
        reduced: bool,
    ) -> (Entity<FlowCanvas>, FocusHandle, &mut VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Blue, cx);
            arc_motion::set_reduced_motion(
                if reduced {
                    arc_motion::ReducedMotionChoice::Reduce
                } else {
                    arc_motion::ReducedMotionChoice::Allow
                },
                cx,
            );
        });
        let mut canvas = None;
        let mut field = None;
        let (_, vcx) = cx.add_window_view(|_, cx| {
            let f = cx.focus_handle();
            field = Some(f.clone());
            let c = cx.new(|cx| {
                FlowCanvas::new("flow", sample_graph(), cx)
                    .renderer("field", FieldRenderer { focus: f })
            });
            canvas = Some(c.clone());
            Host { canvas: c }
        });
        vcx.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
        });
        (canvas.unwrap(), field.unwrap(), vcx)
    }

    fn p(x: f32, y: f32) -> gpui_kit::Point<Pixels> {
        point(px(x), px(y))
    }

    /// 带修饰键的拖拽（测试工具的 `drag` 不带修饰键）。
    fn drag_with(
        window: &mut Window,
        from: gpui_kit::Point<Pixels>,
        to: gpui_kit::Point<Pixels>,
        modifiers: Modifiers,
        cx: &mut App,
    ) {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position: from,
                modifiers,
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        window.render_frame(cx);
        for step in 1..=4 {
            let t = step as f32 / 4.0;
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position: point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t),
                    pressed_button: Some(MouseButton::Left),
                    modifiers,
                }),
                cx,
            );
            window.render_frame(cx);
        }
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: to,
                modifiers,
                click_count: 1,
            }),
            cx,
        );
        window.render_frame(cx);
    }

    fn anchor(
        c: &Entity<FlowCanvas>,
        cx: &mut VisualTestContext,
        kind: &str,
        input: bool,
    ) -> gpui_kit::Point<Pixels> {
        c.read_with(cx, |c, _| {
            let n = c.graph().node(id_of(c, kind)).unwrap();
            let port = if input { n.inputs[0] } else { n.outputs[0] };
            let a = port_anchor(c.graph(), port).unwrap().0;
            let s = c.viewport().world_to_screen(a);
            p(s.x, s.y)
        })
    }

    // ---------- F2：视口 ----------

    #[gpui_kit::test]
    fn renders_layers_and_culls_offscreen_nodes(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        cx.update(|window, _| {
            let root = window.find("flow");
            assert_eq!(root.role(), Some(Role::Application));
            assert_eq!(root.bounds().size, size(px(800.0), px(600.0)));
            let start = window.find(ElementId::NamedInteger("flow".into(), 1));
            assert_eq!(start.role(), Some(Role::Group));
            assert_eq!(start.bounds().size, size(px(160.0), px(64.0)));
        });
        assert_eq!(canvas.read_with(cx, |c, _| c.rendered_counts()), (6, 2));
    }

    #[gpui_kit::test]
    fn background_drag_pans_and_wheel_zooms_about_cursor(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        cx.update(|window, cx| window.drag(p(700.0, 500.0), p(760.0, 470.0), cx));
        let vp = canvas.read_with(cx, |c, _| c.viewport());
        assert!(
            (vp.offset.x - 60.0).abs() < 0.5 && (vp.offset.y + 30.0).abs() < 0.5,
            "{vp:?}"
        );

        cx.update(|window, cx| {
            window.scroll("flow", ScrollDelta::Pixels(point(px(-15.0), px(-25.0))), cx)
        });
        let vp = canvas.read_with(cx, |c, _| c.viewport());
        assert_eq!(vp.offset, Vec2::new(45.0, -55.0));

        let world_before = vp.screen_to_world(Vec2::new(300.0, 200.0));
        cx.update(|window, cx| {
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
        let vp = canvas.read_with(cx, |c, _| c.viewport());
        assert!(vp.zoom > 1.0);
        assert!(
            vp.world_to_screen(world_before)
                .distance(Vec2::new(300.0, 200.0))
                < 0.01
        );
    }

    #[gpui_kit::test]
    fn pinch_zooms_and_keyboard_fits(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::Pinch(PinchEvent {
                    position: p(400.0, 300.0),
                    delta: -0.5,
                    modifiers: Modifiers::default(),
                    phase: TouchPhase::Moved,
                }),
                cx,
            );
        });
        assert!((canvas.read_with(cx, |c, _| c.viewport()).zoom - 0.5).abs() < 1e-5);

        // 远处节点让内容超出最小缩放的容纳范围：适配视图钳制到 min_zoom，内容中心对准视图中心。
        cx.update(|window, cx| {
            window.drag(p(700.0, 550.0), p(700.0, 551.0), cx);
            window.press("shift-1", cx);
            window.render_frame(cx);
        });
        let vp = canvas.read_with(cx, |c, _| c.viewport());
        assert_eq!(vp.zoom, vp.min_zoom, "{vp:?}");
        let world = canvas.read_with(cx, |c, _| c.graph().bounds().unwrap());
        assert!(
            vp.world_to_screen(world.center())
                .distance(Vec2::new(400.0, 300.0))
                < 0.5
        );

        cx.update(|window, cx| window.press("ctrl-0", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.viewport()).zoom, 1.0);
    }

    // ---------- F3：交互 ----------

    #[gpui_kit::test]
    fn click_selects_drag_moves_with_snap_and_undo(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        canvas.update(cx, |c, _| c.snap_grid = Some(20.0));
        let llm = canvas.read_with(cx, |c, _| id_of(c, "llm"));
        cx.update(|window, cx| window.drag(p(340.0, 30.0), p(397.0, 71.0), cx));
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.selection(), &HashSet::from([llm]));
            // 260+57=317 → 320；0+41=41 → 40。
            assert_eq!(c.graph().node(llm).unwrap().pos, Vec2::new(320.0, 40.0));
            assert_eq!(c.history().undo_label(), Some("移动节点"));
        });
        cx.update(|window, cx| window.press("ctrl-z", cx));
        assert_eq!(
            canvas.read_with(cx, |c, _| c.graph().node(llm).unwrap().pos),
            Vec2::new(260.0, 0.0)
        );
        cx.update(|window, cx| window.press("ctrl-shift-z", cx));
        assert_eq!(
            canvas.read_with(cx, |c, _| c.graph().node(llm).unwrap().pos),
            Vec2::new(320.0, 40.0)
        );

        // 点击空白清空选择；Shift 点击叠加选择。
        cx.update(|window, cx| window.drag(p(700.0, 500.0), p(700.0, 500.0), cx));
        assert!(canvas.read_with(cx, |c, _| c.selection().is_empty()));
    }

    #[gpui_kit::test]
    fn shift_drag_marquee_selects_and_moves_group(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let shift = Modifiers {
            shift: true,
            ..Default::default()
        };
        cx.update(|window, cx| {
            drag_with(window, p(-5.0 + 10.0, 190.0), p(430.0, 280.0), shift, cx)
        });
        let (src, sink) = canvas.read_with(cx, |c, _| (id_of(c, "src"), id_of(c, "sink")));
        // 左边缘从 x=5 开始，src(0..160) 未被完全包住，只选中 sink。
        assert_eq!(
            canvas.read_with(cx, |c, _| c.selection().clone()),
            HashSet::from([sink])
        );
        cx.update(|window, cx| drag_with(window, p(-1.0 + 1.0, 195.0), p(430.0, 280.0), shift, cx));
        // 叠加：再框一次（起点 x=0）包含 src 与 sink。
        assert_eq!(
            canvas.read_with(cx, |c, _| c.selection().clone()),
            HashSet::from([src, sink])
        );

        cx.update(|window, cx| {
            drag_with(
                window,
                p(80.0, 230.0),
                p(80.0, 330.0),
                Modifiers::default(),
                cx,
            )
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().node(src).unwrap().pos, Vec2::new(0.0, 300.0));
            assert_eq!(c.graph().node(sink).unwrap().pos, Vec2::new(260.0, 300.0));
        });
        // 方向键微移合并为一步撤销。
        cx.update(|window, cx| {
            window.press("right", cx);
            window.press("shift-right", cx);
        });
        assert_eq!(
            canvas.read_with(cx, |c, _| c.graph().node(src).unwrap().pos),
            Vec2::new(11.0, 300.0)
        );
        cx.update(|window, cx| window.press("ctrl-z", cx));
        assert_eq!(
            canvas.read_with(cx, |c, _| c.graph().node(src).unwrap().pos),
            Vec2::new(0.0, 300.0)
        );
    }

    #[gpui_kit::test]
    fn drag_from_port_connects_with_snap_and_validation(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let from = anchor(&canvas, cx, "src", false);
        let to = anchor(&canvas, cx, "sink", true);
        // 松手点离输入端 15 px，仍吸附。
        cx.update(|window, cx| {
            window.drag(from, p(f32::from(to.x) + 12.0, f32::from(to.y) + 9.0), cx)
        });
        assert_eq!(canvas.read_with(cx, |c, _| c.graph().edge_count()), 3);
        assert_eq!(
            canvas.read_with(cx, |c, _| c.history().undo_label()),
            Some("连线")
        );

        // llm 的输入端已占用：从 src 连过去被拒，记录 PortFull。
        let llm_in = anchor(&canvas, cx, "llm", true);
        let src_out = anchor(&canvas, cx, "src", false);
        cx.update(|window, cx| window.drag(src_out, llm_in, cx));
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().edge_count(), 3);
            assert_eq!(
                c.last_connect_error().map(|e| e.code),
                Some(arc_flow_core::ConnectErrorCode::PortFull)
            );
        });
    }

    #[gpui_kit::test]
    fn dragging_occupied_input_reconnects_or_detaches(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let (llm, sink) = canvas.read_with(cx, |c, _| (id_of(c, "llm"), id_of(c, "sink")));
        let llm_in = anchor(&canvas, cx, "llm", true);
        let sink_in = anchor(&canvas, cx, "sink", true);
        // 把 start→llm 的末端拖到 sink。
        cx.update(|window, cx| window.drag(llm_in, sink_in, cx));
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().edge_count(), 2);
            let sink_port = c.graph().node(sink).unwrap().inputs[0];
            let llm_port = c.graph().node(llm).unwrap().inputs[0];
            assert_eq!(c.graph().edges_of_port(sink_port).len(), 1);
            assert!(c.graph().edges_of_port(llm_port).is_empty());
            assert_eq!(c.history().undo_label(), Some("重新连接"));
        });
        // 再从 sink 拖到空白处 = 断开。
        cx.update(|window, cx| window.drag(sink_in, p(700.0, 560.0), cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.graph().edge_count()), 1);
        cx.update(|window, cx| {
            window.press("ctrl-z", cx);
            window.press("ctrl-z", cx);
        });
        let llm_port = canvas.read_with(cx, |c, _| c.graph().node(llm).unwrap().inputs[0]);
        assert_eq!(
            canvas.read_with(cx, |c, _| c.graph().edges_of_port(llm_port).len()),
            1
        );
    }

    #[gpui_kit::test]
    fn delete_copy_paste_duplicate_and_select_all(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let llm = canvas.read_with(cx, |c, _| id_of(c, "llm"));
        cx.update(|window, cx| {
            window.drag(p(340.0, 30.0), p(340.0, 30.0), cx);
            window.press("backspace", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert!(c.graph().node(llm).is_none());
            assert_eq!(c.graph().edge_count(), 0);
            assert!(c.selection().is_empty());
        });
        cx.update(|window, cx| window.press("ctrl-z", cx));
        assert_eq!(
            canvas.read_with(cx, |c, _| (c.graph().node_count(), c.graph().edge_count())),
            (7, 2)
        );

        // 复制 start + llm，粘贴两次逐次偏移；内部连线跟随。
        let start = canvas.read_with(cx, |c, _| id_of(c, "start"));
        canvas.update(cx, |c, cx| c.select([start, llm], cx));
        cx.update(|window, cx| {
            window.drag(p(340.0, 30.0), p(340.0, 30.0), cx);
            window.press("ctrl-c", cx);
            window.press("ctrl-v", cx);
            window.press("ctrl-v", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!((c.graph().node_count(), c.graph().edge_count()), (11, 4));
            assert_eq!(c.selection().len(), 2);
            let min_x = c
                .selection()
                .iter()
                .map(|id| c.graph().node(*id).unwrap().pos.x)
                .fold(f32::MAX, f32::min);
            assert_eq!(min_x, 2.0 * PASTE_OFFSET);
        });
        cx.update(|window, cx| window.press("ctrl-d", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.graph().node_count()), 13);
        cx.update(|window, cx| window.press("ctrl-a", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.selection().len()), 13);
        cx.update(|window, cx| window.press("escape", cx));
        assert!(canvas.read_with(cx, |c, _| c.selection().is_empty()));
    }

    #[gpui_kit::test]
    fn in_node_control_keeps_focus_and_keys(cx: &mut TestAppContext) {
        let (canvas, field, cx) = setup(cx);
        let node = canvas.read_with(cx, |c, _| id_of(c, "field"));
        cx.update(|window, cx| {
            // 在节点内控件上拖动：控件拿到焦点，节点不动、不被选中。
            window.drag(p(540.0, 320.0), p(600.0, 380.0), cx);
            assert!(field.is_focused(window));
            window.press("backspace", cx);
            window.press("ctrl-a", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().node(node).unwrap().pos, Vec2::new(520.0, 300.0));
            assert!(c.selection().is_empty());
            assert_eq!(c.graph().node_count(), 7);
        });
        // 点节点的非控件区域：画布拿回焦点并选中节点。
        cx.update(|window, cx| window.drag(p(650.0, 350.0), p(650.0, 350.0), cx));
        canvas.read_with(cx, |c, _| assert_eq!(c.selection(), &HashSet::from([node])));
    }

    // ---------- F4：边 ----------

    #[gpui_kit::test]
    fn click_edge_selects_and_delete_removes_only_edge(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let start_llm = canvas.read_with(cx, |c, _| {
            let out = c.graph().node(id_of(c, "start")).unwrap().outputs[0];
            c.graph().edges_of_port(out)[0]
        });
        // start→llm 是 y=32 的水平线；偏离 4 px 仍命中。
        cx.update(|window, cx| window.drag(p(210.0, 36.0), p(210.0, 36.0), cx));
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.edge_selection(), &HashSet::from([start_llm]));
            assert!(c.selection().is_empty());
        });
        // 偏离 12 px 不命中：点空白清空。
        cx.update(|window, cx| window.drag(p(210.0, 44.0), p(210.0, 44.0), cx));
        assert!(canvas.read_with(cx, |c, _| c.edge_selection().is_empty()));

        cx.update(|window, cx| {
            window.drag(p(210.0, 32.0), p(210.0, 32.0), cx);
            window.press("delete", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!((c.graph().node_count(), c.graph().edge_count()), (7, 1));
            assert!(c.edge_selection().is_empty());
        });
        cx.update(|window, cx| window.press("ctrl-z", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.graph().edge_count()), 2);

        // 全选包含边；Shift 点击边切换。
        cx.update(|window, cx| window.press("ctrl-a", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.edge_selection().len()), 2);
        cx.update(|window, cx| window.press("escape", cx));
        assert!(canvas.read_with(cx, |c, _| c.edge_selection().is_empty()));
    }

    #[gpui_kit::test]
    fn selected_edge_source_handle_reconnects_source(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let (llm, src, end) = canvas.read_with(cx, |c, _| {
            (id_of(c, "llm"), id_of(c, "src"), id_of(c, "end"))
        });
        let llm_out = anchor(&canvas, cx, "llm", false);
        let src_out = anchor(&canvas, cx, "src", false);
        // 未选中边时，从 llm 输出端拖动 = 新建连线（拖到空白什么都不做）。
        cx.update(|window, cx| window.drag(llm_out, p(700.0, 560.0), cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.graph().edge_count()), 2);

        // 选中 llm→end（取其几何中点），再拖源端把手到 src 输出端。
        let mid = canvas.read_with(cx, |c, _| {
            let out = c.graph().node(llm).unwrap().outputs[0];
            let e = c.graph().edge(c.graph().edges_of_port(out)[0]).unwrap();
            let g = arc_flow_core::edge_geometry(c.graph(), e).unwrap();
            let s = c.viewport().world_to_screen(g.points[g.points.len() / 2]);
            p(s.x, s.y)
        });
        cx.update(|window, cx| {
            window.drag(mid, mid, cx);
            window.drag(llm_out, src_out, cx);
        });
        canvas.read_with(cx, |c, _| {
            let g = c.graph();
            let end_in = g.node(end).unwrap().inputs[0];
            let e = g.edge(g.edges_of_port(end_in)[0]).unwrap();
            assert_eq!(e.from, g.node(src).unwrap().outputs[0]);
            assert!(g.edges_of_port(g.node(llm).unwrap().outputs[0]).is_empty());
            assert_eq!(c.history().undo_label(), Some("重新连接"));
        });
    }

    // ---------- F5：外围 ----------

    fn mouse(window: &mut Window, ev: PlatformInput, cx: &mut App) {
        window.dispatch_event(ev, cx);
        window.render_frame(cx);
    }

    fn down(button: MouseButton, at: gpui_kit::Point<Pixels>) -> PlatformInput {
        PlatformInput::MouseDown(MouseDownEvent {
            button,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        })
    }

    fn moved(at: gpui_kit::Point<Pixels>) -> PlatformInput {
        PlatformInput::MouseMove(MouseMoveEvent {
            position: at,
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::default(),
        })
    }

    fn up(at: gpui_kit::Point<Pixels>) -> PlatformInput {
        PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
        })
    }

    #[gpui_kit::test]
    fn dragging_aligns_to_neighbours_and_shows_guides(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let sink = canvas.read_with(cx, |c, _| id_of(c, "sink"));
        // sink(260,200) 上移 75 → y=125，距 end 的上边 120 只差 5 px，吸附过去；
        // x 与 llm 左边 260 重合，画一条竖线。
        cx.update(|window, cx| {
            mouse(window, down(MouseButton::Left, p(340.0, 232.0)), cx);
            mouse(window, moved(p(340.0, 200.0)), cx);
            mouse(window, moved(p(340.0, 157.0)), cx);
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().node(sink).unwrap().pos, Vec2::new(260.0, 120.0));
            assert_eq!(c.guides().len(), 2);
            assert!(
                c.guides()
                    .iter()
                    .any(|g| g.from.x == 260.0 && g.to.x == 260.0)
            );
            assert!(
                c.guides()
                    .iter()
                    .any(|g| g.from.y == 120.0 && g.to.y == 120.0)
            );
        });
        cx.update(|window, cx| mouse(window, up(p(340.0, 157.0)), cx));
        canvas.read_with(cx, |c, _| {
            assert!(c.guides().is_empty());
            assert_eq!(c.graph().node(sink).unwrap().pos, Vec2::new(260.0, 120.0));
        });

        // 关闭后按指针原样移动。
        canvas.update(cx, |c, _| c.align_guides = false);
        cx.update(|window, cx| window.press("ctrl-z", cx));
        cx.update(|window, cx| window.drag(p(340.0, 232.0), p(340.0, 157.0), cx));
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().node(sink).unwrap().pos, Vec2::new(260.0, 125.0));
            assert!(c.guides().is_empty());
        });
    }

    #[gpui_kit::test]
    fn minimap_click_recentres_without_touching_selection(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        canvas.update(cx, |c, cx| {
            c.show_minimap = true;
            // 去掉远处节点，小地图比例更直观。
            let far = id_of(c, "far");
            c.commit(c.graph.delete_ops(&[far], &[]), "删除", cx)
                .unwrap();
            let llm = id_of(c, "llm");
            c.select([llm], cx);
        });
        cx.update(|window, cx| window.render_frame(cx));
        let (t, origin) = canvas.read_with(cx, |c, _| c.minimap_transform().unwrap());
        // 点小地图框内的 (50, 40)。
        let local = origin.plus(Vec2::new(50.0, 40.0));
        let target = t.to_world(Vec2::new(50.0, 40.0));
        cx.update(|window, cx| window.drag(p(local.x, local.y), p(local.x, local.y), cx));
        canvas.read_with(cx, |c, _| {
            let centre = c.viewport().screen_to_world(c.view_center());
            assert!(centre.distance(target) < 0.5, "{centre:?} vs {target:?}");
            assert_eq!(c.selection().len(), 1);
        });
    }

    #[gpui_kit::test]
    fn controls_zoom_fit_and_lock(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        canvas.update(cx, |c, _| c.show_controls = true);
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click("flow-zoom-in", cx);
        });
        let z = canvas.read_with(cx, |c, _| c.viewport().zoom);
        assert!((z - KEY_ZOOM_STEP).abs() < 1e-4);
        cx.update(|window, cx| window.click("flow-zoom-out", cx));
        assert!((canvas.read_with(cx, |c, _| c.viewport().zoom) - 1.0).abs() < 1e-4);

        cx.update(|window, cx| window.click("flow-lock", cx));
        let llm = canvas.read_with(cx, |c, _| {
            assert!(!c.interactive());
            id_of(c, "llm")
        });
        // 锁定后：拖节点变成平移，节点位置不变；Delete 无效。
        cx.update(|window, cx| {
            window.drag(p(340.0, 32.0), p(400.0, 32.0), cx);
            window.press("delete", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().node(llm).unwrap().pos, Vec2::new(260.0, 0.0));
            assert_eq!(c.graph().node_count(), 7);
            assert!(c.viewport().offset.distance(Vec2::new(60.0, 0.0)) < 1e-3);
        });
        cx.update(|window, cx| {
            window.click("flow-lock", cx);
            window.click("flow-fit", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert!(c.interactive());
            assert!(c.viewport().zoom < 1.0, "fit 包含远处节点，必然缩小");
        });
    }

    #[gpui_kit::test]
    fn right_click_reports_target_and_selects_it(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let hits: Rc<std::cell::RefCell<Vec<ContextTarget>>> = Rc::default();
        let sink = hits.clone();
        canvas.update(cx, |c, _| {
            c.on_context_menu = Some(Rc::new(move |t, _, _, _| sink.borrow_mut().push(*t)));
        });
        cx.update(|window, cx| {
            mouse(window, down(MouseButton::Right, p(340.0, 32.0)), cx);
            mouse(window, down(MouseButton::Right, p(210.0, 32.0)), cx);
            mouse(window, down(MouseButton::Right, p(700.0, 560.0)), cx);
        });
        canvas.read_with(cx, |c, _| {
            let llm = id_of(c, "llm");
            let out = c.graph().node(id_of(c, "start")).unwrap().outputs[0];
            let edge = c.graph().edges_of_port(out)[0];
            assert_eq!(
                *hits.borrow(),
                vec![
                    ContextTarget::Node(llm),
                    ContextTarget::Edge(edge),
                    ContextTarget::Pane
                ]
            );
            // 最后一次右键空白不清空选择（右键边时已改为选中该边）。
            assert!(c.selection().is_empty());
            assert_eq!(c.edge_selection(), &HashSet::from([edge]));
        });
    }

    // ---------- F6：动效 ----------

    fn advance(cx: &mut VisualTestContext, ms: u64) {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(ms));
        cx.update(|window, cx| window.render_frame(cx));
    }

    #[gpui_kit::test]
    fn release_springs_into_grid_slot(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup_with(cx, false);
        canvas.update(cx, |c, _| {
            c.snap_grid = Some(20.0);
            c.align_guides = false;
        });
        let llm = canvas.read_with(cx, |c, _| id_of(c, "llm"));
        // 拖 47 px：模型吸附到 +40，显示跟手在 +47。
        cx.update(|window, cx| {
            mouse(window, down(MouseButton::Left, p(340.0, 32.0)), cx);
            mouse(window, moved(p(387.0, 32.0)), cx);
        });
        canvas.read_with(cx, |c, _| {
            assert_eq!(c.graph().node(llm).unwrap().pos, Vec2::new(300.0, 0.0));
            assert_eq!(c.motion().own_offset(llm, 0.0), Vec2::new(7.0, 0.0));
        });
        cx.update(|window, cx| mouse(window, up(p(387.0, 32.0)), cx));
        advance(cx, 16);
        let mid = canvas.read_with(cx, |c, _| c.motion().has_offsets());
        assert!(mid, "松手后仍在弹簧落位");
        advance(cx, 1500);
        canvas.read_with(cx, |c, _| {
            assert!(!c.motion().has_offsets());
            assert_eq!(c.graph().node(llm).unwrap().pos, Vec2::new(300.0, 0.0));
        });
    }

    #[gpui_kit::test]
    fn zoom_and_fit_animate_viewport(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup_with(cx, false);
        cx.update(|window, cx| {
            // 先点一下空白处让画布获得焦点。
            window.drag(p(700.0, 560.0), p(700.0, 560.0), cx);
            window.press("ctrl-=", cx);
        });
        canvas.read_with(cx, |c, _| {
            assert!((c.target_viewport().zoom - KEY_ZOOM_STEP).abs() < 1e-4);
            assert!(c.viewport().zoom < KEY_ZOOM_STEP);
            assert!(c.motion().view_animating());
        });
        // 连按：终点在上一个终点上累加。
        cx.update(|window, cx| window.press("ctrl-=", cx));
        let want = KEY_ZOOM_STEP * KEY_ZOOM_STEP;
        assert!((canvas.read_with(cx, |c, _| c.target_viewport().zoom) - want).abs() < 1e-4);
        advance(cx, 120);
        let z = canvas.read_with(cx, |c, _| c.viewport().zoom);
        assert!(z > 1.0 && z < want, "{z}");
        advance(cx, 1500);
        canvas.read_with(cx, |c, _| {
            assert!((c.viewport().zoom - want).abs() < 1e-3);
            assert!(!c.motion().view_animating());
        });
        // 滚轮打断动画，立即生效。
        cx.update(|window, cx| window.press("shift-1", cx));
        canvas.read_with(cx, |c, _| assert!(c.motion().view_animating()));
        cx.update(|window, cx| {
            window.scroll("flow", ScrollDelta::Pixels(point(px(0.0), px(-10.0))), cx)
        });
        canvas.read_with(cx, |c, _| assert!(!c.motion().view_animating()));
    }

    #[gpui_kit::test]
    fn nodes_fade_in_and_out_and_new_edges_draw_in(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup_with(cx, false);
        let llm = canvas.read_with(cx, |c, _| id_of(c, "llm"));
        cx.update(|window, cx| {
            window.drag(p(340.0, 32.0), p(340.0, 32.0), cx);
            window.press("delete", cx);
            window.render_frame(cx);
        });
        canvas.read_with(cx, |c, _| {
            assert!(c.graph().node(llm).is_none());
            assert_eq!(c.motion().ghosts(0.0).count(), 1);
        });
        // 撤销：节点回来，残影撤掉，节点重新进场，连线重新绘入。
        cx.update(|window, cx| {
            window.press("ctrl-z", cx);
            window.render_frame(cx);
        });
        let edge = canvas.read_with(cx, |c, _| {
            let out = c.graph().node(llm).unwrap().outputs[0];
            c.graph().edges_of_port(out)[0]
        });
        canvas.update(cx, |c, cx| {
            let now = motion_now(cx);
            assert_eq!(c.motion().ghosts(now).count(), 0);
            assert!(c.motion().enter_sample(llm, now).opacity < 1.0);
            assert!(c.motion().draw_progress(edge, now) < 1.0);
        });
        advance(cx, 400);
        canvas.update(cx, |c, cx| {
            let now = motion_now(cx);
            assert_eq!(c.motion().enter_sample(llm, now), Appear::FULL);
            assert_eq!(c.motion().draw_progress(edge, now), 1.0);
        });
    }

    #[gpui_kit::test]
    fn invalid_target_shakes(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup_with(cx, false);
        canvas.update(cx, |c, _| c.validator = Rc::new(DefaultValidator::dag()));
        // 从 llm 输出拖到 llm 自己的输入：SameNode，非法。
        let from = anchor(&canvas, cx, "llm", false);
        let to = anchor(&canvas, cx, "llm", true);
        cx.update(|window, cx| window.drag(from, to, cx));
        canvas.update(cx, |c, cx| {
            let now = motion_now(cx);
            assert!(c.last_connect_error().is_some());
            assert!(c.motion().shake(now).is_some());
        });
    }

    // ---------- F8：LOD 与性能 ----------

    /// cols × rows 网格；先连横向，再按行连纵向，直到边数达到 `edges`。
    fn grid_graph(cols: usize, rows: usize, edges: usize) -> Graph {
        let mut g = Graph::new();
        let mut ports = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let (_, i, o) =
                    g.add_node_with("n", Vec2::new(c as f32 * 220.0, r as f32 * 110.0), SZ, 2, 2);
                ports.push((i, o));
            }
        }
        let mut n = 0;
        'h: for r in 0..rows {
            for c in 0..cols.saturating_sub(1) {
                if n == edges {
                    break 'h;
                }
                let _ = g.connect(ports[r * cols + c].1[0], ports[r * cols + c + 1].0[0]);
                n += 1;
            }
        }
        'v: for r in 0..rows.saturating_sub(1) {
            for c in 0..cols {
                if n == edges {
                    break 'v;
                }
                let _ = g.connect(ports[r * cols + c].1[1], ports[(r + 1) * cols + c].0[1]);
                n += 1;
            }
        }
        g
    }

    fn load(canvas: &Entity<FlowCanvas>, cx: &mut VisualTestContext, graph: Graph) {
        canvas.update(cx, |c, _| {
            c.graph = graph;
            c.cache = DerivedCache::empty();
            c.visible_cache = None;
            c.presence_revision = None;
            c.selection.clear();
            c.edge_selection.clear();
        });
        cx.update(|window, cx| window.render_frame(cx));
    }

    fn set_zoom(canvas: &Entity<FlowCanvas>, cx: &mut VisualTestContext, zoom: f32) {
        canvas.update(cx, |c, _| {
            c.viewport.zoom = zoom;
            c.viewport.offset = Vec2::new(10.0, 10.0);
        });
        cx.update(|window, cx| window.render_frame(cx));
    }

    #[gpui_kit::test]
    fn lod_switches_between_full_shell_and_dot(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        load(&canvas, cx, grid_graph(30, 20, 600));
        set_zoom(&canvas, cx, 1.0);
        let (full, shell, dot) = canvas.read_with(cx, |c, _| c.rendered_lod());
        assert!(full > 0 && shell == 0 && dot == 0);
        // ≥500 节点且缩放 ≤0.2：整体外壳，不建节点元素。
        set_zoom(&canvas, cx, 0.15);
        let (full, shell, dot) = canvas.read_with(cx, |c, _| c.rendered_lod());
        assert_eq!((full, dot), (0, 0));
        assert!(shell > 100, "{shell}");
        // 节点在屏幕上不足 4 px：只画点。
        set_zoom(&canvas, cx, 0.05);
        let (full, shell, dot) = canvas.read_with(cx, |c, _| c.rendered_lod());
        assert_eq!((full, shell), (0, 0));
        assert_eq!(dot, 600);
        // 小图即使缩到 0.15 也保留完整渲染（节点 64 × 0.15 < 12 px 时按单个节点降级）。
        load(&canvas, cx, sample_graph());
        set_zoom(&canvas, cx, 0.3);
        let (full, shell, _) = canvas.read_with(cx, |c, _| c.rendered_lod());
        assert!(full > 0 && shell == 0);
    }

    #[gpui_kit::test]
    fn moving_one_node_only_recomputes_its_edges(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let (llm, untouched, touched) = canvas.read_with(cx, |c, _| {
            let llm = id_of(c, "llm");
            let start_out = c.graph().node(id_of(c, "start")).unwrap().outputs[0];
            let touched = c.graph().edges_of_port(start_out)[0];
            (llm, c.cache.edge_lookup.clone(), touched)
        });
        canvas.update(cx, |c, cx| {
            c.update_graph(cx, |g| {
                let _ = g.apply(GraphOp::MoveNodes {
                    moves: vec![(llm, Vec2::new(260.0, 40.0))],
                });
            })
        });
        cx.update(|window, cx| window.render_frame(cx));
        canvas.read_with(cx, |c, _| {
            for (id, old) in &untouched {
                let new = &c.cache.edge_lookup[id];
                let llm_edge = {
                    let e = c.graph().edge(*id).unwrap();
                    [e.from, e.to]
                        .iter()
                        .any(|p| c.graph().port(*p).unwrap().node == llm)
                };
                assert_eq!(Rc::ptr_eq(old, new), !llm_edge, "{id:?}");
            }
            assert!(!Rc::ptr_eq(
                &untouched[&touched],
                &c.cache.edge_lookup[&touched]
            ));
        });
    }

    /// 无窗口帧耗时基准（布局 + 场景构建，不含 GPU 光栅化）。
    /// `cargo test -p arc-flow --release -- --ignored --nocapture bench_frame_times`
    #[gpui_kit::test]
    #[ignore]
    fn bench_frame_times(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let report = |name: &str,
                      cx: &mut VisualTestContext,
                      frames: usize,
                      step: &dyn Fn(&mut FlowCanvas, usize)| {
            // 预热
            cx.update(|window, cx| window.render_frame(cx));
            let mut times = Vec::with_capacity(frames);
            for i in 0..frames {
                canvas.update(cx, |c, _| step(c, i));
                let t = std::time::Instant::now();
                cx.update(|window, cx| window.render_frame(cx));
                times.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            times.sort_by(f64::total_cmp);
            let avg = times.iter().sum::<f64>() / times.len() as f64;
            let p95 = times[(times.len() * 95 / 100).min(times.len() - 1)];
            let (n, e) = canvas.read_with(cx, |c, _| c.rendered_counts());
            let lod = canvas.read_with(cx, |c, _| c.rendered_lod());
            println!(
                "BENCH {name:<34} avg {avg:6.2} ms  p95 {p95:6.2} ms  drawn {n} nodes / {e} edges  lod {lod:?}"
            );
        };
        let pan = |c: &mut FlowCanvas, i: usize| {
            c.viewport.offset.x += if i.is_multiple_of(2) { 3.0 } else { -3.0 };
        };

        load(&canvas, cx, grid_graph(40, 25, 975));
        set_zoom(&canvas, cx, 1.0);
        report("1000 nodes pan @1.0", cx, 60, &pan);
        canvas.update(cx, |c, _| {
            let b = c.graph.bounds().unwrap();
            c.viewport.fit(&b, c.view_size().unwrap(), FIT_PADDING);
        });
        report("1000 nodes pan @fit", cx, 60, &pan);

        load(&canvas, cx, grid_graph(100, 50, 8000));
        set_zoom(&canvas, cx, 1.0);
        report("5000 nodes / 8000 edges pan @1.0", cx, 60, &pan);
        set_zoom(&canvas, cx, 0.4);
        report("5000 / 8000 pan @0.4", cx, 60, &pan);
        canvas.update(cx, |c, _| {
            let b = c.graph.bounds().unwrap();
            c.viewport.fit(&b, c.view_size().unwrap(), FIT_PADDING);
        });
        report("5000 / 8000 pan @fit (LOD)", cx, 60, &pan);
        report("5000 / 8000 zoom @fit (LOD)", cx, 60, &|c, i| {
            let k = if i.is_multiple_of(2) {
                1.02
            } else {
                1.0 / 1.02
            };
            c.viewport.zoom_by_at(k, Vec2::new(400.0, 300.0));
        });

        // 对照：同样 5,000 节点但没有边，区分节点外壳与边路径各自的开销。
        load(&canvas, cx, grid_graph(100, 50, 0));
        canvas.update(cx, |c, _| {
            let b = c.graph.bounds().unwrap();
            c.viewport.fit(&b, c.view_size().unwrap(), FIT_PADDING);
        });
        report("5000 / 0 edges pan @fit (LOD)", cx, 60, &pan);
        load(&canvas, cx, grid_graph(100, 50, 8000));

        // 拖动 200 个选中节点：直接施加 MoveNodes（与拖拽路径相同的重建开销）。
        set_zoom(&canvas, cx, 0.5);
        let ids: Vec<NodeId> = canvas.read_with(cx, |c, _| c.graph.node_ids()[..200].to_vec());
        let origins: Vec<(NodeId, Vec2)> = canvas.read_with(cx, |c, _| {
            ids.iter()
                .map(|id| (*id, c.graph.node(*id).unwrap().pos))
                .collect()
        });
        report("drag 200 of 5000 nodes @0.5", cx, 60, &|c, i| {
            let d = Vec2::new(i as f32 * 2.0, 0.0);
            let moves = origins.iter().map(|(id, p)| (*id, p.plus(d))).collect();
            let _ = c.graph.apply(GraphOp::MoveNodes { moves });
        });
    }

    // ---------- F9：无障碍 ----------

    #[gpui_kit::test]
    fn tab_walks_reading_order_and_scrolls_to_far_nodes(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let order = canvas.read_with(cx, |c, _| crate::a11y::reading_order(c.graph()));
        cx.update(|window, cx| {
            // 点空白处获得焦点（不选中任何节点）。
            window.drag(p(700.0, 560.0), p(700.0, 560.0), cx);
            window.press("tab", cx);
        });
        assert_eq!(canvas.read_with(cx, |c, _| c.active_node()), Some(order[0]));
        cx.update(|window, cx| window.press("shift-tab", cx));
        assert_eq!(
            canvas.read_with(cx, |c, _| c.active_node()),
            Some(order[0]).map(|_| *order.last().unwrap())
        );
        // 走一圈：每个节点都会成为当前节点，并且都在视口内。
        for want in &order {
            cx.update(|window, cx| window.press("tab", cx));
            canvas.read_with(cx, |c, _| {
                assert_eq!(c.active_node(), Some(*want));
                let rect = c.graph().world_rect(*want).unwrap();
                let view = c.viewport().visible_world_rect(c.view_size().unwrap());
                assert!(view.contains_rect(&rect), "{want:?} 不在视口内");
            });
        }
    }

    #[gpui_kit::test]
    fn alt_arrows_follow_edges_and_nodes_describe_themselves(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        let (start, llm, end) = canvas.read_with(cx, |c, _| {
            (id_of(c, "start"), id_of(c, "llm"), id_of(c, "end"))
        });
        cx.update(|window, cx| {
            window.drag(p(40.0, 32.0), p(40.0, 32.0), cx);
            window.press("alt-right", cx);
        });
        assert_eq!(canvas.read_with(cx, |c, _| c.active_node()), Some(llm));
        cx.update(|window, cx| window.press("alt-right", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.active_node()), Some(end));
        cx.update(|window, cx| window.press("alt-left", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.active_node()), Some(llm));
        cx.update(|window, cx| window.press("alt-left", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.active_node()), Some(start));
        // 只有一个相邻节点时 Alt+↓ 停在原地。
        cx.update(|window, cx| window.press("alt-down", cx));
        assert_eq!(canvas.read_with(cx, |c, _| c.active_node()), Some(start));

        cx.update(|window, cx| window.render_frame(cx));
        let node =
            cx.update(|window, _| window.find(ElementId::NamedInteger("flow".into(), start.0)));
        assert_eq!(node.role(), Some(Role::Group));
        assert_eq!(node.selected(), Some(true));
        let want = canvas.read_with(cx, |c, cx| {
            crate::a11y::describe_node(c.graph(), start, cx.arc_locale())
        });
        assert_eq!(node.description(), Some(want.as_str()));
        assert!(want.contains("llm") || want.contains("LLM"), "{want}");
        let root = cx.update(|window, _| window.find("flow"));
        assert!(root.description().unwrap().contains("Tab"));
    }

    #[gpui_kit::test]
    fn navigation_works_when_locked(cx: &mut TestAppContext) {
        let (canvas, _, cx) = setup(cx);
        cx.update(|window, cx| {
            window.drag(p(700.0, 560.0), p(700.0, 560.0), cx);
            canvas.update(cx, |c, cx| c.set_interactive(false, cx));
            window.press("tab", cx);
        });
        assert!(canvas.read_with(cx, |c, _| c.active_node()).is_some());
    }
}
