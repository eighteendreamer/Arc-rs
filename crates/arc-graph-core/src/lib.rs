//! arc-graph-core — 本地设计（Arc 无对应 registry 条目，方案
//! `docs/graph/knowledge-graph-plan.md` §2）。
//!
//! 知识图谱的纯数据层，不依赖 gpui，可在无窗口 CI 中完整测试：
//! 模型（节点 / 关系 / 类型 / 权重）、邻接索引、筛选与搜索、JSON / CSV 导入。
//! 布局引擎（G2：Barnes–Hut 四叉树 / 八叉树 + 后台线程）与视图（`arc-graph`）
//! 按方案阶段后续接入。
//!
//! 分层约定：`arc-graph-core` → `arc-graph`（GPUI 视图）→ `arc-gpui` 导出。
//! 几何 / 空间索引复用 arc-flow-core（自 G2 起引入依赖）。

pub mod adjacency;
pub mod filter;
pub mod ids;
pub mod import;
pub mod model;

pub use adjacency::AdjacencyIndex;
pub use filter::{FilterResult, NodeFilter, filter_nodes, one_hop};
pub use ids::{EdgeId, KindId, NodeId};
pub use import::{
    ImportReport, import_auto, import_csv_edges, import_csv_nodes, import_json_lenient,
};
pub use model::{
    DEFAULT_EDGE_WEIGHT, DEFAULT_NODE_WEIGHT, Edge, GraphError, KnowledgeGraph, Node, NodeKind,
};

/// 序列化格式版本；破坏性变更时递增。
pub const FORMAT_VERSION: u32 = 1;
