//! 后台布局线程（方案 §4「布局在后台线程跑，不卡 UI」）。
//!
//! # 视图层使用方法（G3/G4/G5 照此接入）
//!
//! 布局在进程内独立线程逐步迭代，**每帧只拷贝坐标快照到信箱**：
//! UI 每帧非阻塞地取走最新快照（没有就沿用上一张，绝不等待）；
//! 布局线程 panic 不带崩界面（`Poisoned` 消息 + `restart`）。
//!
//! ```
//! use arc_graph_core::{GraphPayload, KnowledgeGraph, LayoutCommand,
//!     LayoutConfig, LayoutWorker2D};
//!
//! // 1. 从模型图取槽位快照，启动后台布局线程（纯进程内线程，无任何后端服务）。
//! let mut g = KnowledgeGraph::new();
//! let a = g.add_node("A", None);
//! let b = g.add_node("B", None);
//! g.add_edge(a, b, 1.0, None).unwrap();
//! let mut worker = LayoutWorker2D::spawn(LayoutConfig::default(), GraphPayload::from_graph(&g));
//!
//! // 2. UI 每帧：非阻塞取最新快照；冷却前每帧都会拿到更新的坐标。
//! let mut latest = None;
//! for _ in 0..200 {
//!     if let Some(snapshot) = worker.try_snapshot() {
//!         latest = Some(snapshot); // snapshot.positions 与 GraphPayload.node_ids 槽位对齐
//!     }
//!     if latest.as_ref().is_some_and(|s| s.cooled) {
//!         break;
//!     }
//!     std::thread::sleep(std::time::Duration::from_millis(4)); // 真实 UI 是等下一帧
//! }
//! assert!(latest.is_some());
//!
//! // 3. 交互期改图 / 固定节点：发命令，布局在后台继续跑。
//! worker.send(LayoutCommand::SetPinned(a, true));
//! worker.send(LayoutCommand::SetPinned(a, false));
//!
//! // 4. 丢弃 worker 即停线程；线程 panic 后用 worker.restart() 重启。
//! drop(worker);
//! ```

use crate::ids::NodeId;
use crate::layout::{GraphPayload, LayoutConfig, LayoutSim, LayoutSnapshot};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// 发给布局线程的命令。
#[derive(Clone, Debug)]
pub enum LayoutCommand<P: Copy> {
    /// 全量重建（丢弃旧位置，按种子重新铺开）。
    Rebuild(Arc<GraphPayload>),
    /// 增量并入：已有节点保留位置，新节点落在邻居附近。
    Incremental(Arc<GraphPayload>),
    /// 固定 / 解除固定节点。
    SetPinned(NodeId, bool),
    /// 直接设置节点位置（拖动节点用）：清除速度，并唤醒已冷却的仿真。
    MoveNode(NodeId, P),
    /// 暂停迭代（可 `Wake` 恢复）。
    Cancel,
    /// 恢复迭代。
    Wake,
}

/// 布局线程回给 UI 的消息。`Poisoned` 表示线程 panic（UI 不受影响，可 `restart`）。
#[derive(Clone, Debug)]
pub enum LayoutMessage<P: Copy> {
    Frame(LayoutSnapshot<P>),
    Poisoned,
}

/// 单槽信箱：布局线程覆盖写，UI 取走读。「最新帧必达」由覆盖语义天然保证。
type Mailbox<P> = Mutex<Option<LayoutMessage<P>>>;

enum Flow {
    Running,
    Paused,
}

fn post<P: Copy>(mailbox: &Arc<Mailbox<P>>, msg: LayoutMessage<P>) {
    if let Ok(mut slot) = mailbox.lock() {
        *slot = Some(msg); // 旧帧直接被覆盖丢弃——UI 只需要最新一张
    }
}

/// 后台布局线程句柄。泛型驱动 [`LayoutSim`]，视图层用别名
/// [`LayoutWorker2D`] / [`LayoutWorker3D`]。
pub struct LayoutWorker<S: LayoutSim> {
    cmd_tx: Option<Sender<LayoutCommand<S::Pos>>>,
    mailbox: Arc<Mailbox<S::Pos>>,
    poisoned: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    initial: Option<Arc<GraphPayload>>,
    config: LayoutConfig,
}

impl<S: LayoutSim> LayoutWorker<S> {
    /// 启动后台布局线程。
    pub fn spawn(config: LayoutConfig, payload: GraphPayload) -> Self {
        let initial = Arc::new(payload);
        let (cmd_tx, cmd_rx) = mpsc::channel::<LayoutCommand<S::Pos>>();
        let mailbox: Arc<Mailbox<S::Pos>> = Arc::new(Mutex::new(None));
        let poisoned = Arc::new(AtomicBool::new(false));
        let thread_config = config.clone();
        let handle = {
            let initial = initial.clone();
            let mailbox = mailbox.clone();
            let poisoned = poisoned.clone();
            std::thread::Builder::new()
                .name("arc-graph-layout".into())
                .spawn(move || {
                    // 方案 §7：布局线程 panic 不带崩 UI，只发 Poisoned。
                    let run_mailbox = mailbox.clone();
                    let result =
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                            Self::run(cmd_rx, &run_mailbox, thread_config, &initial);
                        }));
                    if result.is_err() {
                        poisoned.store(true, Ordering::SeqCst);
                        post(&mailbox, LayoutMessage::Poisoned);
                    }
                })
                .expect("spawn layout thread")
        };
        Self {
            cmd_tx: Some(cmd_tx),
            mailbox,
            poisoned,
            handle: Some(handle),
            initial: Some(initial),
            config,
        }
    }

    fn run(
        cmd_rx: Receiver<LayoutCommand<S::Pos>>,
        mailbox: &Arc<Mailbox<S::Pos>>,
        config: LayoutConfig,
        initial: &Arc<GraphPayload>,
    ) {
        let mut sim = S::new(config);
        sim.rebuild(initial);
        let mut flow = Flow::Running;
        // 计算与发布解耦：迭代可以连续跑（冷启动尽快收敛），但快照最多按显示节拍交给
        // UI。若把计算也压到每帧一步，600 步上限会被摊成数秒，且逐步触发整窗重绘，
        // 实测整机 CPU 反而成倍上升。
        let publish_interval = std::time::Duration::from_secs_f64(1.0 / 60.0);
        let mut next_publish = std::time::Instant::now();
        loop {
            match flow {
                Flow::Running => {
                    // 排水命令：通道关闭立即退出，不等待高成本仿真自然冷却。
                    let mut cancelled = false;
                    loop {
                        match cmd_rx.try_recv() {
                            Ok(cmd) => {
                                match cmd {
                                    LayoutCommand::Rebuild(p) => sim.rebuild(&p),
                                    LayoutCommand::Incremental(p) => sim.incremental(&p),
                                    LayoutCommand::SetPinned(id, pinned) => {
                                        sim.set_pinned(id, pinned)
                                    }
                                    LayoutCommand::MoveNode(id, pos) => sim.move_node(id, pos),
                                    LayoutCommand::Cancel => {
                                        cancelled = true;
                                        break;
                                    }
                                    LayoutCommand::Wake => {}
                                }
                                // 图被改动：下一步立刻发布，别等节拍窗口。
                                next_publish = std::time::Instant::now();
                            }
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => return,
                        }
                    }
                    if cancelled {
                        flow = Flow::Paused;
                        continue;
                    }
                    if sim.is_cooled() {
                        post(mailbox, LayoutMessage::Frame(sim.snapshot()));
                        flow = Flow::Paused;
                        continue;
                    }
                    sim.step();
                    let now = std::time::Instant::now();
                    if now >= next_publish {
                        post(mailbox, LayoutMessage::Frame(sim.snapshot()));
                        next_publish = now + publish_interval;
                    }
                }
                Flow::Paused => {
                    // 阻塞等命令；通道关闭（UI 丢弃句柄）则退出线程。
                    match cmd_rx.recv() {
                        Ok(LayoutCommand::Rebuild(p)) => {
                            sim.rebuild(&p);
                            flow = Flow::Running;
                        }
                        Ok(LayoutCommand::Incremental(p)) => {
                            sim.incremental(&p);
                            flow = Flow::Running;
                        }
                        Ok(LayoutCommand::SetPinned(id, pinned)) => {
                            sim.set_pinned(id, pinned);
                            post(mailbox, LayoutMessage::Frame(sim.snapshot()));
                        }
                        Ok(LayoutCommand::MoveNode(id, pos)) => {
                            // 拖动节点：落位后唤醒仿真，让邻居围绕新位置松弛。
                            sim.move_node(id, pos);
                            flow = Flow::Running;
                        }
                        Ok(LayoutCommand::Cancel) => {}
                        Ok(LayoutCommand::Wake) => flow = Flow::Running,
                        Err(_) => return, // UI 丢弃句柄：线程收尾退出
                    }
                }
            }
        }
    }

    /// 发送命令（通道关闭时静默丢弃——worker 已停）。
    pub fn send(&self, cmd: LayoutCommand<S::Pos>) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(cmd);
        }
    }

    /// 非阻塞取走一条消息（信箱是单槽，UI 每帧调用一次即可）。
    /// `Poisoned` 表示布局线程 panic，用 [`Self::restart`] 重启。
    pub fn try_message(&mut self) -> Option<LayoutMessage<S::Pos>> {
        self.mailbox.lock().ok()?.take()
    }

    /// 每帧取最新快照的便捷方法；线程中毒返回 `None`（配合 [`Self::is_poisoned`]）。
    pub fn try_snapshot(&mut self) -> Option<LayoutSnapshot<S::Pos>> {
        match self.try_message()? {
            LayoutMessage::Frame(s) => Some(s),
            LayoutMessage::Poisoned => None,
        }
    }

    /// 布局线程是否已 panic（可 [`Self::restart`]）。
    pub fn is_poisoned(&self) -> bool {
        self.poisoned.load(Ordering::SeqCst)
    }

    /// 重启布局线程（panic 后或需要彻底重跑时）。沿用当前配置与初始图数据。
    pub fn restart(&mut self) {
        self.join_thread();
        let payload = self.initial.clone().unwrap_or_default();
        let worker = Self::spawn(self.config.clone(), (*payload).clone());
        *self = worker;
    }

    /// 彻底重跑：换配置 / 换图数据并重启线程。
    pub fn rerun(&mut self, config: LayoutConfig, payload: GraphPayload) {
        self.join_thread();
        let worker = Self::spawn(config, payload);
        *self = worker;
    }

    fn join_thread(&mut self) {
        self.cmd_tx = None;
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl<S: LayoutSim> Drop for LayoutWorker<S> {
    fn drop(&mut self) {
        // 关闭命令通道 → Running/Paused 都在当前 step 完成后退出。
        // Drop 不 join，避免 UI 线程等待一次高成本布局迭代。
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(LayoutCommand::Cancel);
        }
        self.cmd_tx = None;
    }
}

/// 2D 便捷别名。
pub type LayoutWorker2D = LayoutWorker<crate::layout::ForceLayout2D>;
/// 3D 便捷别名。
pub type LayoutWorker3D = LayoutWorker<crate::layout::ForceLayout3D>;

#[cfg(test)]
mod tests {
    use super::*;

    // panic 隔离：用自定义 LayoutSim 在 step 里引爆，UI 侧只收到 Poisoned。
    struct PanicSim;

    impl LayoutSim for PanicSim {
        type Pos = arc_flow_core::geometry::Vec2;
        fn new(_config: LayoutConfig) -> Self {
            Self
        }
        fn rebuild(&mut self, _p: &GraphPayload) {}
        fn incremental(&mut self, _p: &GraphPayload) {}
        fn set_pinned(&mut self, _id: NodeId, _p: bool) {}
        fn move_node(&mut self, _id: NodeId, _pos: Self::Pos) {}
        fn step(&mut self) {
            panic!("layout thread explodes");
        }
        fn is_cooled(&self) -> bool {
            false
        }
        fn snapshot(&self) -> LayoutSnapshot<Self::Pos> {
            LayoutSnapshot {
                positions: Arc::new(Vec::new()),
                iteration: 0,
                alpha: 1.0,
                cooled: false,
            }
        }
    }

    #[test]
    fn panic_in_layout_thread_poisons_but_not_kills_ui() {
        let mut worker =
            LayoutWorker::<PanicSim>::spawn(LayoutConfig::default(), GraphPayload::default());
        let mut poisoned = false;
        for _ in 0..500 {
            if matches!(worker.try_message(), Some(LayoutMessage::Poisoned)) {
                poisoned = true;
            }
            if poisoned {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(poisoned, "UI 应收到 Poisoned 而不是崩掉");
        assert!(worker.is_poisoned());
        // restart 后线程恢复，可以正常收消息（PanicSim 空实现，直接冷却）。
        worker.restart();
        assert!(!worker.is_poisoned());
    }

    #[test]
    fn layout_compute_is_not_throttled_to_publish_rate() {
        // 300 步纯计算：若把计算也压到每帧一步，需要约 5 秒；解耦后应远小于 1 秒。
        struct CountSim {
            steps: u32,
        }
        impl LayoutSim for CountSim {
            type Pos = arc_flow_core::geometry::Vec2;
            fn new(_config: LayoutConfig) -> Self {
                Self { steps: 0 }
            }
            fn rebuild(&mut self, _p: &GraphPayload) {}
            fn incremental(&mut self, _p: &GraphPayload) {}
            fn set_pinned(&mut self, _id: NodeId, _p: bool) {}
            fn move_node(&mut self, _id: NodeId, _pos: Self::Pos) {}
            fn step(&mut self) {
                self.steps += 1;
            }
            fn is_cooled(&self) -> bool {
                self.steps >= 300
            }
            fn snapshot(&self) -> LayoutSnapshot<Self::Pos> {
                LayoutSnapshot {
                    positions: Arc::new(Vec::new()),
                    iteration: self.steps,
                    alpha: 0.0,
                    cooled: self.is_cooled(),
                }
            }
        }

        let mut worker =
            LayoutWorker::<CountSim>::spawn(LayoutConfig::default(), GraphPayload::default());
        let started = std::time::Instant::now();
        let mut cooled = false;
        while started.elapsed() < std::time::Duration::from_secs(5) {
            if let Some(snapshot) = worker.try_snapshot()
                && snapshot.cooled
            {
                cooled = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(cooled, "应收到冷却快照");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(1),
            "计算被发布节拍限速：300 步耗时 {:?}",
            started.elapsed()
        );
    }

    #[test]
    fn disconnected_running_worker_exits_before_any_step() {
        let (tx, rx) = mpsc::channel();
        drop(tx);
        let mailbox = Arc::new(Mutex::new(None));
        // PanicSim 永不冷却且 step 必 panic：关闭通道必须直接返回，不能再迭代。
        LayoutWorker::<PanicSim>::run(rx, &mailbox, LayoutConfig::default(), &Arc::default());
        assert!(mailbox.lock().unwrap().is_none());
    }

    #[test]
    fn cancel_then_wake_resumes() {
        let mut g = crate::model::KnowledgeGraph::new();
        let a = g.add_node("a", None);
        let b = g.add_node("b", None);
        g.add_edge(a, b, 1.0, None).unwrap();
        let mut worker = LayoutWorker2D::spawn(
            LayoutConfig {
                max_iterations: 5,
                ..LayoutConfig::default()
            },
            GraphPayload::from_graph(&g),
        );
        worker.send(LayoutCommand::Cancel);
        worker.send(LayoutCommand::Wake);
        let mut got = false;
        for _ in 0..1000 {
            if let Some(s) = worker.try_snapshot()
                && s.cooled
            {
                got = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(got, "取消后唤醒应能继续跑到冷却");
    }
}
