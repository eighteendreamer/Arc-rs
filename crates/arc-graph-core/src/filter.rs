//! 按类型 / 搜索词 / 度数筛选节点，并求诱导子图边集。
//!
//! 筛选是纯查询：不改图，只产出可见集（方案 §1「按类型筛选」与
//! §6「搜索定位并飞到节点」共用这一层）。

use crate::ids::{EdgeId, KindId, NodeId};
use crate::model::KnowledgeGraph;
use std::collections::HashSet;

/// 筛选条件。全部字段可选，`None` / 空表示不限制；条件之间取交集。
#[derive(Clone, Debug, Default)]
pub struct NodeFilter {
    /// 只显示这些类型；空集表示不限。
    pub kinds: HashSet<KindId>,
    /// 搜索词：对 label 做 ASCII 大小写不敏感的子串匹配。
    pub search: String,
    /// 最小度数（含）；`None` 表示不限。
    pub min_degree: Option<usize>,
}

impl NodeFilter {
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty() && self.search.trim().is_empty() && self.min_degree.is_none()
    }
}

/// 筛选结果：可见节点集 + 诱导边集（两端都可见的边）。
#[derive(Clone, Debug, Default)]
pub struct FilterResult {
    pub nodes: Vec<NodeId>,
    pub edges: Vec<EdgeId>,
}

impl FilterResult {
    pub fn contains_node(&self, id: NodeId) -> bool {
        self.nodes_binary_search(id).is_ok()
    }

    pub fn contains_edge(&self, id: EdgeId) -> bool {
        self.edges_binary_search(id).is_ok()
    }

    fn nodes_binary_search(&self, id: NodeId) -> Result<usize, usize> {
        self.nodes.binary_search(&id)
    }

    fn edges_binary_search(&self, id: EdgeId) -> Result<usize, usize> {
        self.edges.binary_search(&id)
    }
}

fn matches_search(label: &str, query_lower: &str) -> bool {
    label.to_lowercase().contains(query_lower)
}

/// 执行筛选。结果按 ID 升序（二分查找可用，遍历顺序可复现）。
pub fn filter_nodes(graph: &KnowledgeGraph, filter: &NodeFilter) -> FilterResult {
    let query_lower = filter.search.trim().to_lowercase();
    let mut nodes: Vec<NodeId> = graph
        .nodes()
        .filter(|n| {
            if !filter.kinds.is_empty() {
                match n.kind {
                    Some(k) if filter.kinds.contains(&k) => {}
                    _ => return false,
                }
            }
            if !query_lower.is_empty() && !matches_search(&n.label, &query_lower) {
                return false;
            }
            if let Some(min) = filter.min_degree
                && graph.adjacency().degree(n.id) < min
            {
                return false;
            }
            true
        })
        .map(|n| n.id)
        .collect();
    nodes.sort_unstable();

    let node_set: HashSet<NodeId> = nodes.iter().copied().collect();
    let mut edges: Vec<EdgeId> = graph
        .edges()
        .filter(|e| node_set.contains(&e.source) && node_set.contains(&e.target))
        .map(|e| e.id)
        .collect();
    edges.sort_unstable();

    FilterResult { nodes, edges }
}

/// 双击 / 搜索展开用的更大邻域：从种子出发的一度邻居（含种子）。
pub fn one_hop(graph: &KnowledgeGraph, seed: NodeId) -> Vec<NodeId> {
    let mut out = vec![seed];
    out.extend(graph.adjacency().neighbors(seed));
    out.sort_unstable();
    out.dedup();
    out
}
