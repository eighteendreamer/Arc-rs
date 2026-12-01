//! KnowledgeGraph 图谱主体的 GPU 快速绘制原型。
//!
//! 目标：验证「实例化边/节点 + 相机 uniform 分离」的绘制路径能否把
//! 5,000 节点 / 10,000 边的 CPU 帧开销压到 20-30ms 以内（越快越好），
//! 以替代 arc-graph 当前的 `PathBuilder` + GPUI CPU 分箱路径。
//!
//! 设计要点（对应 PhotoCraft 的核心思路）：
//! - **内容与相机分离**：节点/边实例缓冲只在内容（布局）变化时更新；
//!   平移/缩放只改写 32 字节相机 uniform，然后照常提交一次绘制。
//! - **实例化绘制**：每条边 1 个实例（顶点着色器展开为 2 三角形带圆帽），
//!   每个节点 1 个实例（圆点 + 选中描边），GPU 批量绘制，CPU 零逐顶点工作。
//! - **离屏优先**：原型不建窗口，渲染到纹理；交互窗口留待与 GPUI surface 集成。

pub mod renderer;
pub mod snapshot;

pub use renderer::{Camera, EdgeInstance, GraphRenderer, NodeInstance, Vec4, capture_rgba};
pub use snapshot::GraphGpuSnapshot;
