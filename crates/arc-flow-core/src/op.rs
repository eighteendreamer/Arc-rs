//! 可逆图操作。每个操作应用后返回其逆操作，撤销、重做、协作同步与持久化回放共用这一条路径
//! （思路参考 ferrum-flow `GraphOp` / `command_interop`，Apache-2.0，已改写）。

use crate::edge::Edge;
use crate::geometry::{Size2, Vec2};
use crate::graph::{Graph, GraphError};
use crate::ids::{EdgeId, NodeId};
use crate::node::Node;
use crate::port::Port;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GraphOp {
    /// `index` 为绘制顺序中的位置；`None` 表示置于最上层。
    AddNode {
        node: Node,
        ports: Vec<Port>,
        #[serde(default)]
        index: Option<usize>,
    },
    /// 节点必须已无连线、无子节点；需要级联时用 [`Graph::delete_ops`]。
    RemoveNode {
        id: NodeId,
    },
    /// 设置局部坐标（批量，拖拽一次提交一条）。
    MoveNodes {
        moves: Vec<(NodeId, Vec2)>,
    },
    ResizeNode {
        id: NodeId,
        size: Size2,
    },
    /// 改父节点，`pos` 为新父节点下的局部坐标。
    Reparent {
        id: NodeId,
        parent: Option<NodeId>,
        pos: Vec2,
    },
    SetNodeLabel {
        id: NodeId,
        label: Arc<str>,
    },
    SetNodeData {
        id: NodeId,
        data: serde_json::Value,
    },
    AddEdge {
        edge: Edge,
    },
    RemoveEdge {
        id: EdgeId,
    },
    /// 替换同 ID 边的属性（形状、标签、端点）。
    SetEdge {
        edge: Edge,
    },
    Batch(Vec<GraphOp>),
}

impl GraphOp {
    pub fn is_empty(&self) -> bool {
        matches!(self, GraphOp::Batch(ops) if ops.iter().all(GraphOp::is_empty))
            || matches!(self, GraphOp::MoveNodes { moves } if moves.is_empty())
    }
}

impl Graph {
    /// 应用操作并返回逆操作。`Batch` 为原子操作：中途失败会回滚已应用的部分。
    pub fn apply(&mut self, op: GraphOp) -> Result<GraphOp, GraphError> {
        match op {
            GraphOp::AddNode { node, ports, index } => {
                let id = node.id;
                self.insert_node(node, ports)?;
                if let Some(i) = index {
                    self.move_in_order(id, i);
                }
                Ok(GraphOp::RemoveNode { id })
            }
            GraphOp::RemoveNode { id } => {
                let index = self.node_ids().iter().position(|n| *n == id);
                let (node, ports) = self.take_node(id)?;
                Ok(GraphOp::AddNode { node, ports, index })
            }
            GraphOp::MoveNodes { moves } => {
                for (id, _) in &moves {
                    self.node(*id).ok_or(GraphError::MissingNode(*id))?;
                }
                let mut inverse = Vec::with_capacity(moves.len());
                for (id, pos) in moves {
                    let n = self.node_mut(id)?;
                    inverse.push((id, n.pos));
                    n.pos = pos;
                }
                self.bump();
                Ok(GraphOp::MoveNodes { moves: inverse })
            }
            GraphOp::ResizeNode { id, size } => {
                let n = self.node_mut(id)?;
                let old = std::mem::replace(&mut n.size, size);
                self.bump();
                Ok(GraphOp::ResizeNode { id, size: old })
            }
            GraphOp::Reparent { id, parent, pos } => {
                let (old_parent, old_pos) = {
                    let n = self.node(id).ok_or(GraphError::MissingNode(id))?;
                    (n.parent, n.pos)
                };
                self.set_parent(id, parent)?;
                self.node_mut(id)?.pos = pos;
                self.bump();
                Ok(GraphOp::Reparent {
                    id,
                    parent: old_parent,
                    pos: old_pos,
                })
            }
            GraphOp::SetNodeLabel { id, label } => {
                let n = self.node_mut(id)?;
                let old = std::mem::replace(&mut n.label, label);
                self.bump();
                Ok(GraphOp::SetNodeLabel { id, label: old })
            }
            GraphOp::SetNodeData { id, data } => {
                let n = self.node_mut(id)?;
                let old = std::mem::replace(&mut n.data, data);
                self.bump();
                Ok(GraphOp::SetNodeData { id, data: old })
            }
            GraphOp::AddEdge { edge } => {
                let id = edge.id;
                self.insert_edge(edge)?;
                Ok(GraphOp::RemoveEdge { id })
            }
            GraphOp::RemoveEdge { id } => {
                let edge = self.take_edge(id)?;
                Ok(GraphOp::AddEdge { edge })
            }
            GraphOp::SetEdge { edge } => {
                let old = self.take_edge(edge.id)?;
                if let Err(e) = self.insert_edge(edge) {
                    self.insert_edge(old).expect("restore edge");
                    return Err(e);
                }
                Ok(GraphOp::SetEdge { edge: old })
            }
            GraphOp::Batch(ops) => {
                let mut inverses = Vec::with_capacity(ops.len());
                for op in ops {
                    match self.apply(op) {
                        Ok(inv) => inverses.push(inv),
                        Err(e) => {
                            for inv in inverses.into_iter().rev() {
                                self.apply(inv).expect("rollback of applied op");
                            }
                            return Err(e);
                        }
                    }
                }
                inverses.reverse();
                Ok(GraphOp::Batch(inverses))
            }
        }
    }

    /// 删除节点（含全部后代）与边的级联操作：先删边，再自叶向根删节点。
    pub fn delete_ops(&self, nodes: &[NodeId], edges: &[EdgeId]) -> GraphOp {
        let mut node_set: Vec<NodeId> = Vec::new();
        let mut seen = HashSet::new();
        for n in nodes {
            for id in self.subtree(*n) {
                if seen.insert(id) {
                    node_set.push(id);
                }
            }
        }
        let mut edge_set: Vec<EdgeId> = edges
            .iter()
            .copied()
            .filter(|e| self.edge(*e).is_some())
            .collect();
        for n in &node_set {
            edge_set.extend(self.connected_edges(*n));
        }
        edge_set.sort();
        edge_set.dedup();
        let mut ops: Vec<GraphOp> = edge_set
            .into_iter()
            .map(|id| GraphOp::RemoveEdge { id })
            .collect();
        // 子树先序的逆序 = 先删叶子。
        ops.extend(
            node_set
                .into_iter()
                .rev()
                .map(|id| GraphOp::RemoveNode { id }),
        );
        GraphOp::Batch(ops)
    }

    /// 将节点移入 / 移出分组，保持其世界坐标不变。
    pub fn reparent_op(&self, id: NodeId, parent: Option<NodeId>) -> Option<GraphOp> {
        let world = self.world_pos(id)?;
        let pos = self.to_local(world, parent)?;
        Some(GraphOp::Reparent { id, parent, pos })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size2;

    fn sample() -> (Graph, NodeId, NodeId, EdgeId) {
        let mut g = Graph::new();
        let sz = Size2::new(80.0, 40.0);
        let (a, _, ao) = g.add_node_with("a", Vec2::ZERO, sz, 0, 1);
        let (b, bi, _) = g.add_node_with("b", Vec2::new(200.0, 0.0), sz, 1, 0);
        let e = g.connect(ao[0], bi[0]).unwrap();
        (g, a, b, e)
    }

    /// 执行 → 逆操作 → 再执行，文档必须逐字节一致（ferrum `command_interop` 的等价性要求）。
    fn assert_round_trip(g: &mut Graph, op: GraphOp) {
        let before = g.to_json();
        let inverse = g.apply(op.clone()).unwrap();
        let after = g.to_json();
        let redo = g.apply(inverse).unwrap();
        assert_eq!(g.to_json(), before, "undo restores");
        g.apply(redo).unwrap();
        assert_eq!(g.to_json(), after, "redo re-applies");
    }

    #[test]
    fn every_op_round_trips() {
        let (mut g, a, b, e) = sample();
        assert_round_trip(
            &mut g,
            GraphOp::MoveNodes {
                moves: vec![(a, Vec2::new(5.0, 6.0))],
            },
        );
        assert_round_trip(
            &mut g,
            GraphOp::ResizeNode {
                id: b,
                size: Size2::new(1.0, 2.0),
            },
        );
        assert_round_trip(
            &mut g,
            GraphOp::SetNodeLabel {
                id: a,
                label: "Start".into(),
            },
        );
        assert_round_trip(
            &mut g,
            GraphOp::SetNodeData {
                id: a,
                data: serde_json::json!({"k": 1}),
            },
        );
        let mut edge = g.edge(e).unwrap().clone();
        edge.label = Some("ok".into());
        assert_round_trip(&mut g, GraphOp::SetEdge { edge });
        let op = g.reparent_op(b, Some(a)).unwrap();
        assert_round_trip(&mut g, op);
        let op = g.delete_ops(&[a], &[]);
        assert_round_trip(&mut g, op);
    }

    #[test]
    fn reparent_keeps_world_position() {
        let (mut g, a, b, _) = sample();
        let world = g.world_pos(b).unwrap();
        let op = g.reparent_op(b, Some(a)).unwrap();
        g.apply(op).unwrap();
        assert_eq!(g.world_pos(b).unwrap(), world);
        assert_eq!(g.node(b).unwrap().parent, Some(a));
    }

    #[test]
    fn delete_cascades_edges_and_children() {
        let (mut g, a, b, _) = sample();
        let op = g.reparent_op(b, Some(a)).unwrap();
        g.apply(op).unwrap();
        let op = g.delete_ops(&[a], &[]);
        g.apply(op).unwrap();
        assert_eq!(g.node_count(), 0);
        assert_eq!(g.edge_count(), 0);
    }

    #[test]
    fn failed_batch_rolls_back() {
        let (mut g, a, _, _) = sample();
        let before = g.to_json();
        let op = GraphOp::Batch(vec![
            GraphOp::MoveNodes {
                moves: vec![(a, Vec2::new(9.0, 9.0))],
            },
            GraphOp::RemoveNode { id: NodeId(999) },
        ]);
        assert_eq!(g.apply(op), Err(GraphError::MissingNode(NodeId(999))));
        assert_eq!(g.to_json(), before);
    }
}
