//! 边模型（形状取自 xyflow / gpui-flow，状态用于运行动画）。

use crate::ids::{EdgeId, PortId};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum EdgeShape {
    /// 三次贝塞尔；`curvature` 仅在目标位于源“背后”时生效（xyflow 默认 0.25）。
    Bezier {
        curvature: f32,
    },
    /// 圆角正交折线。
    SmoothStep {
        radius: f32,
        offset: f32,
    },
    /// 直角正交折线（`SmoothStep` 半径为 0）。
    Step {
        offset: f32,
    },
    Straight,
}

impl Default for EdgeShape {
    fn default() -> Self {
        EdgeShape::Bezier { curvature: 0.25 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Marker {
    None,
    #[default]
    Arrow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeState {
    #[default]
    Idle,
    /// 运行中：视图层画流动虚线。
    Active,
    Error,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub id: EdgeId,
    /// 输出端口。
    pub from: PortId,
    /// 输入端口。
    pub to: PortId,
    #[serde(default)]
    pub shape: EdgeShape,
    pub label: Option<Arc<str>>,
    #[serde(default)]
    pub marker_end: Marker,
    #[serde(default)]
    pub state: EdgeState,
}

impl Edge {
    pub fn new(id: EdgeId, from: PortId, to: PortId) -> Self {
        Self {
            id,
            from,
            to,
            shape: EdgeShape::default(),
            label: None,
            marker_end: Marker::Arrow,
            state: EdgeState::Idle,
        }
    }
}
