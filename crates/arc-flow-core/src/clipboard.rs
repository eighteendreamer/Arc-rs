//! 剪贴板：复制选中节点（含子树、端口与内部连线），粘贴时分配新 ID 并整体偏移。

use crate::edge::Edge;
use crate::geometry::Vec2;
use crate::graph::Graph;
use crate::ids::{NodeId, PortId};
use crate::node::Node;
use crate::op::GraphOp;
use crate::port::Port;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// 与图无关的片段；可序列化，便于跨窗口或写入系统剪贴板。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub nodes: Vec<(Node, Vec<Port>)>,
    pub edges: Vec<Edge>,
}

impl Clip {
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

impl Graph {
    /// 复制节点及其子树；只保留两端都在片段内的边。片段根节点的 `parent` 被清空。
    pub fn copy_nodes(&self, ids: &[NodeId]) -> Clip {
        let mut order: Vec<NodeId> = Vec::new();
        let mut seen = HashSet::new();
        for id in ids {
            for n in self.subtree(*id) {
                if seen.insert(n) {
                    order.push(n);
                }
            }
        }
        let mut clip = Clip::default();
        let mut ports_in: HashSet<PortId> = HashSet::new();
        for id in &order {
            let Some(node) = self.node(*id) else { continue };
            let mut node = node.clone();
            if node.parent.is_some_and(|p| !seen.contains(&p)) {
                // 根：转成世界坐标，粘贴后落在顶层。
                node.pos = self.world_pos(*id).unwrap_or(node.pos);
                node.parent = None;
            }
            let ports: Vec<Port> = self.ports_of(*id).cloned().collect();
            ports_in.extend(ports.iter().map(|p| p.id));
            clip.nodes.push((node, ports));
        }
        let mut edges: Vec<Edge> = self
            .edges()
            .filter(|e| ports_in.contains(&e.from) && ports_in.contains(&e.to))
            .cloned()
            .collect();
        edges.sort_by_key(|e| e.id);
        clip.edges = edges;
        clip
    }

    /// 生成粘贴操作：所有 ID 重新分配，根节点平移 `offset`。返回操作与新的根节点 ID。
    pub fn paste_op(&mut self, clip: &Clip, offset: Vec2) -> (GraphOp, Vec<NodeId>) {
        let mut node_map: HashMap<NodeId, NodeId> = HashMap::new();
        let mut port_map: HashMap<PortId, PortId> = HashMap::new();
        for (node, ports) in &clip.nodes {
            node_map.insert(node.id, self.alloc_node_id());
            for p in ports {
                port_map.insert(p.id, self.alloc_port_id());
            }
        }
        let mut ops = Vec::with_capacity(clip.nodes.len() + clip.edges.len());
        let mut roots = Vec::new();
        for (node, ports) in &clip.nodes {
            let mut n = node.clone();
            n.id = node_map[&node.id];
            n.parent = node.parent.and_then(|p| node_map.get(&p).copied());
            if n.parent.is_none() {
                n.pos = n.pos.plus(offset);
                roots.push(n.id);
            }
            n.inputs = n
                .inputs
                .iter()
                .filter_map(|p| port_map.get(p).copied())
                .collect();
            n.outputs = n
                .outputs
                .iter()
                .filter_map(|p| port_map.get(p).copied())
                .collect();
            n.status = Default::default();
            let ports = ports
                .iter()
                .map(|p| {
                    let mut q = p.clone();
                    q.id = port_map[&p.id];
                    q.node = n.id;
                    q
                })
                .collect();
            ops.push(GraphOp::AddNode {
                node: n,
                ports,
                index: None,
            });
        }
        for e in &clip.edges {
            let mut edge = e.clone();
            edge.id = self.alloc_edge_id();
            edge.from = port_map[&e.from];
            edge.to = port_map[&e.to];
            edge.state = Default::default();
            ops.push(GraphOp::AddEdge { edge });
        }
        (GraphOp::Batch(ops), roots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size2;

    #[test]
    fn copy_paste_remaps_ids_and_keeps_internal_edges() {
        let mut g = Graph::new();
        let sz = Size2::new(100.0, 40.0);
        let (a, _, ao) = g.add_node_with("t", Vec2::new(0.0, 0.0), sz, 0, 1);
        let (b, bi, _) = g.add_node_with("t", Vec2::new(200.0, 0.0), sz, 1, 0);
        let (_, ci, _) = g.add_node_with("t", Vec2::new(400.0, 0.0), sz, 1, 0);
        g.connect(ao[0], bi[0]).unwrap();
        g.connect(ao[0], ci[0]).unwrap();
        let clip = g.copy_nodes(&[a, b]);
        assert_eq!((clip.nodes.len(), clip.edges.len()), (2, 1));
        let (op, roots) = g.paste_op(&clip, Vec2::new(0.0, 100.0));
        g.apply(op).unwrap();
        assert_eq!((g.node_count(), g.edge_count()), (5, 3));
        assert_eq!(roots.len(), 2);
        assert!(!roots.contains(&a) && !roots.contains(&b));
        assert_eq!(g.node(roots[0]).unwrap().pos, Vec2::new(0.0, 100.0));
        let new_out = g.node(roots[0]).unwrap().outputs[0];
        assert_ne!(new_out, ao[0]);
        assert_eq!(g.edges_of_port(new_out).len(), 1);
    }
}
