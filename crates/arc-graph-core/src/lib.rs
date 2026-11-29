//! arc-graph-core — 本地设计（Arc 无对应 registry 条目，方案
//! `docs/graph/knowledge-graph-plan.md` §2）。
//!
//! 知识图谱的纯数据层，不依赖 gpui，可在无窗口 CI 中完整测试：
//! 模型（节点 / 关系 / 类型 / 权重）、邻接索引、筛选与搜索、JSON / CSV 导入、
//! Barnes–Hut 力导向布局（2D 四叉树 / 3D 八叉树）与后台布局线程。
//!
//! # 分层约定
//!
//! `arc-graph-core`（本 crate，布局 + 数据）→ `arc-graph`（GPUI 视图，G3 起）→
//! `arc-gpui` 导出。布局在进程内后台线程跑（[`worker::LayoutWorker`]），
//! 视图每帧只拷贝坐标快照渲染——这是纯 UI 展示组件，不需要任何后端服务。
//!
//! # 布局使用示例
//!
//! 同步逐步（测试 / 离线计算）：
//!
//! ```
//! use arc_graph_core::{ForceLayout2D, GraphPayload, KnowledgeGraph, LayoutConfig};
//!
//! let mut g = KnowledgeGraph::new();
//! let a = g.add_node("A", None);
//! let b = g.add_node("B", None);
//! g.add_edge(a, b, 1.0, None).unwrap();
//! let mut layout = ForceLayout2D::new(LayoutConfig::default());
//! layout.rebuild(&GraphPayload::from_graph(&g));
//! while !layout.is_cooled() {
//!     layout.step();
//! }
//! assert_eq!(layout.positions().len(), 2);
//! ```
//!
//! 后台线程（视图层真实用法）见 [`worker::LayoutWorker`] 的文档示例。

pub mod adjacency;
pub mod bh;
pub mod filter;
pub mod ids;
pub mod import;
pub mod layout;
pub mod model;
pub mod rng;
pub mod vec3;
pub mod worker;

pub use adjacency::AdjacencyIndex;
pub use bh::BhTree;
pub use filter::{FilterResult, NodeFilter, filter_nodes, one_hop};
pub use ids::{EdgeId, KindId, NodeId};
pub use import::{
    ImportReport, import_auto, import_csv_edges, import_csv_nodes, import_json_lenient,
};
pub use layout::{
    ForceLayout2D, ForceLayout3D, GraphPayload, LayoutConfig, LayoutSim, LayoutSnapshot,
};
pub use model::{
    DEFAULT_EDGE_WEIGHT, DEFAULT_NODE_WEIGHT, Edge, GraphError, KnowledgeGraph, Node, NodeKind,
};
pub use vec3::Vec3;
pub use worker::{LayoutCommand, LayoutMessage, LayoutWorker, LayoutWorker2D, LayoutWorker3D};

/// 序列化格式版本；破坏性变更时递增。
pub const FORMAT_VERSION: u32 = 1;
