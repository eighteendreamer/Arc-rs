//! 节点模型。位置是相对父节点的局部坐标（无父节点时即世界坐标）。

use crate::geometry::{Size2, Vec2};
use crate::ids::{NodeId, PortId};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 运行状态，供执行高亮（arc-flow-exec）与 DeepAgent 运行图使用。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NodeStatus {
    #[default]
    Idle,
    Queued,
    Running,
    Done,
    Failed,
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    /// 渲染器路由键，例如 `"llm"`、`"tool"`、`"note"`。
    pub kind: Arc<str>,
    pub label: Arc<str>,
    pub pos: Vec2,
    pub size: Size2,
    pub parent: Option<NodeId>,
    pub inputs: Vec<PortId>,
    pub outputs: Vec<PortId>,
    #[serde(default)]
    pub data: serde_json::Value,
    #[serde(default)]
    pub status: NodeStatus,
}

impl Node {
    pub fn new(id: NodeId, kind: impl Into<Arc<str>>, pos: Vec2, size: Size2) -> Self {
        let kind = kind.into();
        Self {
            id,
            label: kind.clone(),
            kind,
            pos,
            size,
            parent: None,
            inputs: Vec::new(),
            outputs: Vec::new(),
            data: serde_json::Value::Null,
            status: NodeStatus::Idle,
        }
    }
}
