//! arc-flow-core — 本地设计（Arc 无对应 registry 条目）。
//!
//! 节点 / 工作流编辑器的纯数据层，不依赖 GPUI，可在无窗口 CI 中完整测试，
//! 也可被 DeepAgent 后端直接用来描述工作流。设计参考：
//! - ferrum-flow (Apache-2.0) © tu6ge：类型化端口、作用域、嵌套节点、可逆操作。
//! - gpui-flow (MIT) © 2026 Adib：边几何（移植自 xyflow，MIT）、图查询 API。
//!
//! 分层约定：`arc-flow-core` → `arc-flow`（GPUI 视图，后续阶段）→ `arc-gallery`。

pub mod align;
pub mod clipboard;
pub mod edge;
pub mod edge_path;
pub mod geometry;
pub mod graph;
pub mod history;
pub mod ids;
pub mod minimap;
pub mod node;
pub mod op;
pub mod polyline;
pub mod port;
pub mod spatial;
pub mod validate;
pub mod viewport;

pub use align::{AlignSnap, Guide, align_snap};
pub use clipboard::Clip;
pub use edge::{Edge, EdgeShape, EdgeState, Marker};
pub use edge_path::{EdgeGeometry, edge_geometry, port_anchor};
pub use geometry::{Rect, Size2, Vec2};
pub use graph::{Graph, GraphError};
pub use history::History;
pub use ids::{EdgeId, NodeId, PortId};
pub use minimap::MinimapTransform;
pub use node::{Node, NodeStatus};
pub use op::GraphOp;
pub use polyline::{dash_polyline, polyline_length, trim_polyline};
pub use port::{Port, PortDirection, PortScope, PortType, Side};
pub use spatial::SpatialGrid;
pub use validate::{ConnectError, ConnectErrorCode, ConnectionValidator, DefaultValidator};
pub use viewport::Viewport;

/// 序列化格式版本；破坏性变更时递增。
pub const FORMAT_VERSION: u32 = 1;
