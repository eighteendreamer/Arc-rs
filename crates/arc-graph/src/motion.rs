//! G4 Arc 动效（方案 §6；复用 arc-flow F6 的纯状态机套路，见 `docs/graph/knowledge-graph-plan.md`）。
//!
//! 画布用 canvas 批量绘制，挂不了 GPUI 的 `with_transition`，所以每个场景做成以时间为
//! 输入的纯状态机：视图每帧用 [`arc_motion::motion_now`] 取样，有动画在跑就请求下一帧。
//! 时长、缓动、弹簧全部取自 `arc-tokens`，求解器来自 `arc-motion`。
//!
//! | 场景 | 实现 |
//! |---|---|
//! | 搜索定位 / 双击聚焦 | 视口以 `spring.smooth` 过渡：中心线性插值、缩放按对数插值 |
//! | 悬停高亮 | 非邻居整体淡出：全局透明度渐变（`duration.standard` / `ease.standard`） |
//! | 双击展开 / 筛选揭示 | 新节点进场：缩放 0.96→1 + 透明度，`ease.enter` / `duration.standard` |
//! | 类型筛选隐藏 | 节点退场：缩放 1→0.96 + 透明度，`ease.exit` / `duration.standard` |
//!
//! reduced motion：相机立即跳转；进退场与高亮只保留 `duration.instant` 的透明度。

use std::collections::HashMap;

use arc_flow_core::Viewport;
use arc_flow_core::geometry::Vec2;
use arc_graph_core::NodeId;
use arc_motion::SpringSolver;
use arc_tokens::{ArcMotionTokens, SpringSpec};

const T: ArcMotionTokens = ArcMotionTokens::DEFAULT;

/// 节点进场起始缩放（与 arc-flow F6 一致）。
pub const NODE_ENTER_SCALE: f32 = 0.96;
/// 悬停时非邻居的淡出强度（1.0 = 全隐；实际用 0.75 保留上下文）。
pub const DIM_STRENGTH: f32 = 0.75;

#[derive(Clone, Copy, Debug)]
struct Tween {
    start: f64,
    dur: f64,
    ease: arc_motion::CubicBezier,
}

impl Tween {
    fn new(start: f64, dur: std::time::Duration, ease: arc_tokens::CubicBezierSpec) -> Self {
        Self {
            start,
            dur: dur.as_secs_f64(),
            ease: ease.into(),
        }
    }

    fn linear_t(&self, now: f64) -> f32 {
        if self.dur <= 0.0 {
            return 1.0;
        }
        ((now - self.start) / self.dur).clamp(0.0, 1.0) as f32
    }

    fn progress(&self, now: f64) -> f32 {
        self.ease.sample(self.linear_t(now))
    }

    fn done(&self, now: f64) -> bool {
        now - self.start >= self.dur
    }
}

#[derive(Clone, Copy, Debug)]
struct Spring {
    solver: SpringSolver,
    start: f64,
}

impl Spring {
    fn new(spec: SpringSpec, from: f32, to: f32, now: f64) -> Self {
        Self {
            solver: SpringSolver::new(spec, f64::from(from), f64::from(to), 0.0),
            start: now,
        }
    }

    fn sample(&self, now: f64) -> (f32, bool) {
        let s = self.solver.sample(now - self.start);
        (s.value, s.settled)
    }
}

#[derive(Clone, Copy, Debug)]
struct ViewAnim {
    from_center: Vec2,
    from_zoom: f32,
    to_center: Vec2,
    to_zoom: f32,
    spring: Spring,
}

/// 进场取样：缩放与不透明度。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appear {
    pub scale: f32,
    pub opacity: f32,
}

impl Appear {
    pub const FULL: Self = Self {
        scale: 1.0,
        opacity: 1.0,
    };
}

/// 图谱画布动效状态机。所有取样都是纯函数：`now` 来自 `motion_now(cx)`。
#[derive(Debug, Default)]
pub struct GraphMotion {
    reduced: bool,
    enter: HashMap<NodeId, Tween>,
    exit: HashMap<NodeId, Tween>,
    view: Option<ViewAnim>,
    /// 淡出渐变保留中断时的值，避免快速移入移出时跳变。
    dim: Option<(Tween, f32, bool)>,
}

impl GraphMotion {
    pub fn set_reduced(&mut self, reduced: bool) {
        self.reduced = reduced;
    }

    pub fn reduced(&self) -> bool {
        self.reduced
    }

    // ---------- 进场 ----------

    pub fn node_entered(&mut self, id: NodeId, now: f64) {
        let tw = if self.reduced {
            Tween::new(now, T.duration.instant, T.ease.standard)
        } else {
            Tween::new(now, T.duration.standard, T.ease.enter)
        };
        self.exit.remove(&id);
        self.enter.insert(id, tw);
    }

    /// 逻辑上立即隐藏；绘制层保留到退场渐变结束。
    pub fn node_exited(&mut self, id: NodeId, now: f64) {
        self.enter.remove(&id);
        let dur = if self.reduced {
            T.duration.instant
        } else {
            T.duration.standard
        };
        self.exit.insert(id, Tween::new(now, dur, T.ease.exit));
    }

    pub fn is_exiting(&self, id: NodeId, now: f64) -> bool {
        self.exit.get(&id).is_some_and(|tw| !tw.done(now))
    }

    pub fn exit_sample(&self, id: NodeId, now: f64) -> Appear {
        let Some(tw) = self.exit.get(&id) else {
            return Appear::FULL;
        };
        let p = tw.progress(now);
        Appear {
            scale: if self.reduced {
                1.0
            } else {
                1.0 - (1.0 - NODE_ENTER_SCALE) * p
            },
            opacity: 1.0 - p,
        }
    }

    pub fn prune(&mut self, now: f64) {
        self.enter.retain(|_, tw| !tw.done(now));
        self.exit.retain(|_, tw| !tw.done(now));
    }

    pub fn animating(&self, now: f64) -> bool {
        self.has_entering(now)
            || self.exit.values().any(|tw| !tw.done(now))
            || self.dim_animating(now)
            || self.view_animating()
    }

    pub fn enter_sample(&self, id: NodeId, now: f64) -> Appear {
        let Some(tw) = self.enter.get(&id) else {
            return Appear::FULL;
        };
        let p = tw.progress(now);
        Appear {
            scale: if self.reduced {
                1.0
            } else {
                NODE_ENTER_SCALE + (1.0 - NODE_ENTER_SCALE) * p
            },
            opacity: p,
        }
    }

    pub fn has_entering(&self, now: f64) -> bool {
        self.enter.values().any(|tw| !tw.done(now))
    }

    pub fn drop_enter(&mut self, id: NodeId) {
        self.enter.remove(&id);
    }

    // ---------- 悬停淡出 ----------

    /// 设置淡出目标（`true` = 有悬停，非邻居淡出）。状态不变时不动。
    pub fn set_dim(&mut self, target: bool, now: f64) {
        if self.dim.as_ref().is_some_and(|(_, _, t)| *t == target) {
            return;
        }
        let tw = if self.reduced {
            Tween::new(now, T.duration.instant, T.ease.standard)
        } else {
            Tween::new(now, T.duration.standard, T.ease.standard)
        };
        self.dim = Some((tw, self.dim_factor(now), target));
    }

    /// 当前淡出强度 0..=1（0 = 无淡出）。取样结束后收敛为终值。
    pub fn dim_factor(&self, now: f64) -> f32 {
        let Some((tw, from, target)) = self.dim else {
            return 0.0;
        };
        let p = tw.progress(now);
        from + (if target { 1.0 } else { 0.0 } - from) * p
    }

    pub fn dim_animating(&self, now: f64) -> bool {
        self.dim.as_ref().is_some_and(|(tw, _, _)| !tw.done(now))
    }

    // ---------- 视口过渡 ----------

    /// 从 `from` 平滑过渡到 `to`（中心 + 缩放）；reduced motion 返回 false 表示立即跳转。
    pub fn animate_view(&mut self, from: &Viewport, to: &Viewport, center: Vec2, now: f64) -> bool {
        if self.reduced {
            self.view = None;
            return false;
        }
        self.view = Some(ViewAnim {
            from_center: from.screen_to_world(center),
            from_zoom: from.zoom,
            to_center: to.screen_to_world(center),
            to_zoom: to.zoom,
            spring: Spring::new(T.spring.smooth, 0.0, 1.0, now),
        });
        true
    }

    pub fn cancel_view(&mut self) {
        self.view = None;
    }

    pub fn view_animating(&self) -> bool {
        self.view.is_some()
    }

    /// 视口取样；结束时返回 `(终点视口, true)`。
    pub fn view_sample(&self, base: &Viewport, center: Vec2, now: f64) -> Option<(Viewport, bool)> {
        let a = self.view?;
        let (p, settled) = a.spring.sample(now);
        let p = if settled { 1.0 } else { p };
        let zoom = (a.from_zoom.ln() + (a.to_zoom.ln() - a.from_zoom.ln()) * p).exp();
        let world = a.from_center.lerp(a.to_center, p);
        let mut vp = *base;
        vp.zoom = zoom;
        vp.offset = center.minus(world.scale(zoom));
        Some((vp, settled))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight_reversal_is_continuous() {
        let mut motion = GraphMotion::default();
        motion.set_dim(true, 0.0);
        let now = T.duration.standard.as_secs_f64() * 0.4;
        let before = motion.dim_factor(now);
        motion.set_dim(false, now);
        assert!((before - motion.dim_factor(now)).abs() < 1e-5);
        assert_eq!(motion.dim_factor(10.0), 0.0);
    }

    #[test]
    fn enter_exit_finish_and_are_pruned() {
        let mut motion = GraphMotion::default();
        let id = NodeId(1);
        motion.node_entered(id, 0.0);
        assert_eq!(motion.enter_sample(id, 0.0).opacity, 0.0);
        assert_eq!(motion.enter_sample(id, 10.0), Appear::FULL);
        motion.node_exited(id, 10.0);
        assert!(motion.is_exiting(id, 10.0));
        assert_eq!(motion.exit_sample(id, 20.0).opacity, 0.0);
        motion.prune(20.0);
        assert!(motion.enter.is_empty() && motion.exit.is_empty());
        assert!(!motion.animating(20.0));
    }

    #[test]
    fn reduced_motion_never_scales_or_flies() {
        let mut motion = GraphMotion::default();
        motion.set_reduced(true);
        motion.node_entered(NodeId(1), 0.0);
        motion.node_exited(NodeId(2), 0.0);
        assert_eq!(motion.enter_sample(NodeId(1), 0.0).scale, 1.0);
        assert_eq!(motion.exit_sample(NodeId(2), 0.0).scale, 1.0);
        assert!(!motion.animate_view(&Viewport::default(), &Viewport::default(), Vec2::ZERO, 0.0));
    }

    #[test]
    fn spring_reaches_target_and_can_be_cancelled() {
        let mut motion = GraphMotion::default();
        let from = Viewport::default();
        let to = Viewport {
            zoom: 2.0,
            offset: Vec2::new(70.0, 90.0),
            ..from
        };
        assert!(motion.animate_view(&from, &to, Vec2::new(400.0, 300.0), 0.0));
        let (end, done) = motion
            .view_sample(&from, Vec2::new(400.0, 300.0), 20.0)
            .unwrap();
        assert!(done);
        assert!((end.zoom - to.zoom).abs() < 1e-5);
        assert!(end.offset.distance(to.offset) < 1e-3);
        motion.cancel_view();
        assert!(!motion.view_animating());
    }
}
