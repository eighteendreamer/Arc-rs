//! 邻接索引：一度邻居、入射边、度数。增量维护，读路径 O(1)。
//!
//! 与 arc-flow-core 的 `SpatialGrid`（G3/G5 裁剪与命中复用）分工：这里管拓扑，
//! 空间网格管几何。
//! - 无向图：每条边在两端各登记一条**出边**记录（对称）。
//! - 有向图：源端记出边、目标端记入边；`neighbors` 合并两个方向，
//!   供高亮一度邻居与 Alt+方向键反向导航（方案 §6）。

use crate::ids::{EdgeId, NodeId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 单个节点的邻接记录。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Adjacency {
    /// 出边（无向图即全部关联边）：相邻节点 → 边 ID。并行重边用 Vec 保留。
    pub outgoing: Vec<(NodeId, EdgeId)>,
    /// 入边，仅有向图使用：来源节点 → 边 ID。
    pub incoming: Vec<(NodeId, EdgeId)>,
}

/// 图的邻接索引。由 [`KnowledgeGraph`](crate::KnowledgeGraph) 维护，外部只读。
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AdjacencyIndex {
    map: BTreeMap<NodeId, Adjacency>,
}

impl AdjacencyIndex {
    /// 预登记顶点（暂无边），保证孤立节点也参与遍历。
    pub fn add_vertex(&mut self, id: NodeId) {
        self.map.entry(id).or_default();
    }

    pub fn remove_vertex(&mut self, id: NodeId) {
        self.map.remove(&id);
    }

    pub fn has_vertex(&self, id: NodeId) -> bool {
        self.map.contains_key(&id)
    }

    /// 登记一条边。`directed=false` 时两端对称登记为出边。
    pub fn add_edge(&mut self, source: NodeId, target: NodeId, edge: EdgeId, directed: bool) {
        self.add_vertex(source);
        self.add_vertex(target);
        self.map
            .entry(source)
            .or_default()
            .outgoing
            .push((target, edge));
        if source != target {
            if directed {
                self.map
                    .entry(target)
                    .or_default()
                    .incoming
                    .push((source, edge));
            } else {
                self.map
                    .entry(target)
                    .or_default()
                    .outgoing
                    .push((source, edge));
            }
        }
    }

    /// 注销一条边（删边或删节点级联）。`directed` 口径必须与登记一致。
    pub fn remove_edge(&mut self, source: NodeId, target: NodeId, edge: EdgeId, directed: bool) {
        if let Some(a) = self.map.get_mut(&source) {
            a.outgoing.retain(|&(_, e)| e != edge);
        }
        if source != target {
            if directed {
                if let Some(b) = self.map.get_mut(&target) {
                    b.incoming.retain(|&(_, e)| e != edge);
                }
            } else if let Some(b) = self.map.get_mut(&target) {
                b.outgoing.retain(|&(_, e)| e != edge);
            }
        }
    }

    /// 一度邻居（含去重）：有向图合并出边与入边两个方向。
    pub fn neighbors(&self, id: NodeId) -> Vec<NodeId> {
        let mut out: Vec<NodeId> = Vec::new();
        if let Some(a) = self.map.get(&id) {
            out.extend(a.outgoing.iter().map(|&(n, _)| n));
            out.extend(a.incoming.iter().map(|&(n, _)| n));
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// 某节点的全部入射边（按边 ID 去重）。
    pub fn incident_edges(&self, id: NodeId) -> Vec<EdgeId> {
        let mut edges: Vec<EdgeId> = Vec::new();
        if let Some(a) = self.map.get(&id) {
            edges.extend(a.outgoing.iter().map(|&(_, e)| e));
            edges.extend(a.incoming.iter().map(|&(_, e)| e));
        }
        edges.sort_unstable();
        edges.dedup();
        edges
    }

    /// 度数（并行重边计入；有向图 = 出度 + 入度）。
    pub fn degree(&self, id: NodeId) -> usize {
        self.map
            .get(&id)
            .map_or(0, |a| a.outgoing.len() + a.incoming.len())
    }

    /// 已登记顶点数。
    pub fn vertex_count(&self) -> usize {
        self.map.len()
    }
}
