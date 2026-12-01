//! GPU 快路径对照面板（G7）：`arc-graph-gpu` 离屏渲染 → `RenderImage` 上屏。
//!
//! 与左侧 `Graph2D`（GPUI `PathBuilder` + CPU 分箱路径）的对照：
//! - 边/节点实例缓冲只在内容变化时重写（本面板为静态图，构建一次）；
//! - 平移/缩放只改写 32 字节相机 uniform，每帧 CPU 主要是
//!   「实例化提交 + readback + BGRA 转换 + 图集上传」；
//! - `paint_image` 是 gpui-pre 0.3.14 在 Windows/Linux 上唯一的公开
//!   GPU 结果上屏通道（`paint_surface` 仅限 Apple 平台）。

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};

use arc_graph_gpu::{Camera, EdgeInstance, GraphGpuSnapshot, NodeInstance, Vec4};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _};
use gpui_kit::{
    App, Bounds, Context, ElementId, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Render, RenderImage, ScrollDelta, ScrollEvent,
    SharedString, Styled, Window, canvas, div, prelude::*, px,
};

/// 无 GPU 时的占位文案（双语）。
fn locale_text(cx: &Context<GpuGraphPanel>) -> &'static str {
    cx.arc_locale().text(
        "本机无可用 GPU adapter，GPU 快路径不可用",
        "No GPU adapter available; the GPU fast path is disabled",
    )
}

/// 滚轮缩放灵敏度（与 arc-graph 的 WHEEL_ZOOM_SPEED 同量级）。
const WHEEL_ZOOM_SPEED: f32 = 0.015;

/// 节点调色板（与 arc-graph 的类型色近似，直通 alpha）。
const PALETTE: [[f32; 4]; 3] = [
    [0.31, 0.52, 0.90, 1.0],
    [0.30, 0.75, 0.55, 1.0],
    [0.95, 0.61, 0.22, 1.0],
];

/// 相机与离屏渲染器的共享状态：实体监听器与 paint 闭包各持一把锁。
struct GpuFrameState {
    snapshot: Option<GraphGpuSnapshot>,
    attempted: bool,
    frames: arc_ui::render_cache::ImageFrameCache<(u32, u32, [u32; 3])>,
    zoom: f32,
    pan: [f32; 2],
    /// 首帧按画布尺寸与图幅适配（适配前 zoom/pan 无意义）。
    fitted: bool,
}

/// GPU 快路径画布：静态图 + 平移缩放（GPU 渲染走快照信箱，实例数据仅一次性送入渲染器）。
pub struct GpuGraphPanel {
    id: SharedString,
    state: Arc<Mutex<GpuFrameState>>,
    world_min: [f32; 2],
    world_max: [f32; 2],
    /// 首次显示时才上传到 GPU，构造期不创建设备。
    node_instances: Vec<NodeInstance>,
    edge_instances: Vec<EdgeInstance>,
    /// 上一次 paint 的 CPU 耗时（微秒），仅 UI 线程写。
    last_frame_us: Arc<AtomicU64>,
    /// 拖拽平移时的上一次光标位置（窗口坐标）。
    drag_last: Option<Point<Pixels>>,
    /// paint 期间记录的画布 bounds，供监听器做窗口坐标 → 画布局部坐标换算。
    bounds_cell: Arc<Mutex<Option<Bounds<Pixels>>>>,
}

impl GpuGraphPanel {
    /// 构建静态压力图（确定性网格布局 + 确定性伪随机边）。
    ///
    /// `n` 节点、`m` 边；GPU 快照推迟到首次显示时才创建，避免拖慢应用启动。
    pub fn new(id: &str, n: usize, m: usize) -> Self {
        let (node_instances, edge_instances, world_min, world_max) = build_data(n, m);
        Self {
            id: SharedString::from(id.to_string()),
            state: Arc::new(Mutex::new(GpuFrameState {
                snapshot: None,
                attempted: false,
                frames: Default::default(),
                zoom: 1.0,
                pan: [0.0, 0.0],
                fitted: false,
            })),
            world_min,
            world_max,
            node_instances,
            edge_instances,
            last_frame_us: Arc::new(AtomicU64::new(0)),
            drag_last: None,
            bounds_cell: Arc::new(Mutex::new(None)),
        }
    }

    /// 首次需要显示时创建 GPU 快照并一次性上传实例数据。
    fn ensure_gpu(&self) {
        let Ok(mut state) = self.state.lock() else {
            return;
        };
        if state.attempted {
            return;
        }
        state.attempted = true;
        let mut snapshot = GraphGpuSnapshot::new(
            640,
            480,
            self.edge_instances.len().max(1),
            self.node_instances.len().max(1),
        );
        if let Some(snap) = snapshot.as_mut() {
            snap.update_instances(&self.edge_instances, &self.node_instances);
        }
        state.snapshot = snapshot;
    }

    /// 面板是否成功拿到 GPU 渲染器；首次调用时才真正创建。
    pub fn gpu_available(&self) -> bool {
        self.ensure_gpu();
        self.state
            .lock()
            .map(|s| s.snapshot.is_some())
            .unwrap_or(false)
    }

    /// 离开页面释放设备与图集，保留相机和 CPU 实例供再次进入使用。
    pub fn release_gpu(&mut self, window: &mut Window) {
        if let Ok(mut state) = self.state.lock() {
            let _ = state.frames.clear(window);
            state.snapshot = None;
            state.attempted = false;
        }
    }

    fn local(&self, position: Point<Pixels>) -> [f32; 2] {
        let b = self.bounds_cell.lock().ok().and_then(|g| *g);
        match b {
            Some(bounds) => [
                f32::from(position.x - bounds.origin.x),
                f32::from(position.y - bounds.origin.y),
            ],
            None => [0.0, 0.0],
        }
    }

    fn on_scroll(&mut self, ev: &ScrollEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let delta = ev.delta.pixel_delta(px(12.0));
        let dy = f32::from(delta.y);
        let dy = match ev.delta {
            ScrollDelta::Lines(_) => dy * 2.0,
            ScrollDelta::Pixels(_) => dy,
        };
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        let factor = (dy * WHEEL_ZOOM_SPEED).exp();
        // 以光标为锚缩放：光标下的世界坐标保持不动。
        let local = self.local(ev.position);
        let w = st.snapshot.as_ref().map(|s| s.size()).unwrap_or((640, 480));
        let center = [w.0 as f32 / 2.0, w.1 as f32 / 2.0];
        let world = [
            (local[0] - center[0]) / st.zoom + st.pan[0],
            (local[1] - center[1]) / st.zoom + st.pan[1],
        ];
        st.zoom = (st.zoom * factor).clamp(0.02, 32.0);
        st.pan = [
            world[0] - (local[0] - center[0]) / st.zoom,
            world[1] - (local[1] - center[1]) / st.zoom,
        ];
        cx.notify();
        cx.stop_propagation();
    }

    fn on_left_down(&mut self, ev: &MouseDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        self.drag_last = Some(ev.position);
        cx.stop_propagation();
    }

    fn on_mouse_move(&mut self, ev: &MouseMoveEvent, _w: &mut Window, cx: &mut Context<Self>) {
        let Some(last) = self.drag_last else {
            return;
        };
        let dx = f32::from(ev.position.x - last.x);
        let dy = f32::from(ev.position.y - last.y);
        self.drag_last = Some(ev.position);
        if let Ok(mut st) = self.state.lock() {
            st.pan[0] -= dx / st.zoom;
            st.pan[1] -= dy / st.zoom;
        }
        cx.notify();
        cx.stop_propagation();
    }

    fn on_mouse_up(&mut self, _ev: &MouseUpEvent, _w: &mut Window, cx: &mut Context<Self>) {
        if self.drag_last.take().is_some() {
            cx.notify();
        }
    }
}

impl Render for GpuGraphPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.gpu_available() {
            let muted = cx.arc_theme().colors.text_muted;
            return div()
                .flex()
                .items_center()
                .justify_center()
                .size_full()
                .text_color(muted)
                .child(locale_text(cx))
                .into_any();
        }

        let state = self.state.clone();
        let frame_us = self.last_frame_us.clone();
        let bounds_cell = self.bounds_cell.clone();
        let (world_min, world_max) = (self.world_min, self.world_max);
        let id = ElementId::Name(self.id.clone());

        let paint = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| {
            if let Ok(mut b) = bounds_cell.lock() {
                *b = Some(bounds);
            }
            let Ok(mut st) = state.lock() else {
                return;
            };
            let w = (f32::from(bounds.size.width).max(1.0)) as u32;
            let h = (f32::from(bounds.size.height).max(1.0)) as u32;
            if !st.fitted {
                let ww = (world_max[0] - world_min[0]).max(1.0);
                let wh = (world_max[1] - world_min[1]).max(1.0);
                st.zoom = ((w as f32) / ww).min((h as f32) / wh) * 0.9;
                st.pan = [
                    (world_min[0] + world_max[0]) / 2.0,
                    (world_min[1] + world_max[1]) / 2.0,
                ];
                st.fitted = true;
            }
            let camera = Camera::new(st.pan, st.zoom);
            let key = (
                w,
                h,
                [st.pan[0].to_bits(), st.pan[1].to_bits(), st.zoom.to_bits()],
            );
            let GpuFrameState {
                snapshot, frames, ..
            } = &mut *st;
            let Some(snap) = snapshot.as_mut() else {
                return;
            };
            let _ = frames.paint(key, bounds, window, || {
                snap.resize(w, h);
                let t0 = Instant::now();
                // 事件驱动渲染必须取当前相机，不能把旧帧缓存成新相机结果。
                let (frame, _) = snap.render_bgra_frame_current(camera, None, None);
                frame_us.store(t0.elapsed().as_micros() as u64, Ordering::Relaxed);
                Arc::new(RenderImage::new(vec![frame]))
            });
        };

        div()
            .id(id)
            .relative()
            .size_full()
            .overflow_hidden()
            .on_scroll(cx.listener(Self::on_scroll))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_left_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .child(canvas(|_, _, _| (), paint))
            .into_any()
    }
}

/// 确定性静态图：`n` 个节点网格排布，`m` 条伪随机边（与 gallery
/// `stress_graph` 同族的哈希公式，无外部依赖）。
fn build_data(n: usize, m: usize) -> (Vec<NodeInstance>, Vec<EdgeInstance>, [f32; 2], [f32; 2]) {
    let cols = (n as f64).sqrt().ceil() as usize;
    let spacing = 60.0;
    let pad = spacing;
    let mut node_instances = Vec::with_capacity(n);
    for i in 0..n {
        let x = pad + (i % cols) as f32 * spacing;
        let y = pad + (i / cols) as f32 * spacing;
        node_instances.push(NodeInstance {
            pos: [x, y],
            radius_px: 5.0,
            selected: 0.0,
            color: Vec4(PALETTE[i % PALETTE.len()]),
            pad: [0.0; 4],
        });
    }
    let mut edge_instances = Vec::with_capacity(m);
    for k in 0..m * 2 {
        if edge_instances.len() >= m {
            break;
        }
        let s = (k * 7919) % n;
        let t = (k * 104_729) % n;
        if s == t {
            continue;
        }
        edge_instances.push(EdgeInstance {
            a: node_instances[s].pos,
            b: node_instances[t].pos,
            color: Vec4([0.62, 0.65, 0.70, 0.55]),
            width_px: 1.2,
            pad: [0.0; 3],
        });
    }
    let last_x = pad + (n.saturating_sub(1) % cols) as f32 * spacing;
    let last_y = pad + (n.saturating_sub(1) / cols) as f32 * spacing;
    let world_min = [pad - spacing / 2.0, pad - spacing / 2.0];
    let world_max = [last_x + spacing / 2.0, last_y + spacing / 2.0];
    (node_instances, edge_instances, world_min, world_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_data_is_deterministic() {
        let (nodes, edges, min, max) = build_data(1_000, 1_600);
        assert_eq!(nodes.len(), 1_000);
        assert_eq!(edges.len(), 1_600);
        assert!(min[0] < max[0] && min[1] < max[1]);
        let (nodes2, edges2, _, _) = build_data(1_000, 1_600);
        assert_eq!(nodes[7].pos, nodes2[7].pos);
        assert_eq!(edges[9].a, edges2[9].a);
    }
}
