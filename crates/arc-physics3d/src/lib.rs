//! Arc 的最小 3D 刚体物理。
//!
//! 分层与主流引擎一致：
//! - **宽相**：AABB 扫描剪枝（PhysX `eSAP` 的简化版），只输出可能重叠的对象对；
//! - **窄相**：支撑映射 + GJK 求交 + EPA 求穿透，球/盒/凸包共用一套代码；
//! - **求解**：固定步长积分 + 顺序冲量，含恢复系数、库仑摩擦与穿透修正。
//!
//! 定位是「够用的第一版」：单接触点、无连续碰撞检测、无关节与休眠分组优化。
//! 这些边界在 README 与测试中明确写出，避免被误当成生产级求解器。

mod body;
mod gjk;
pub mod math;
mod narrow;
mod shape;
mod world;

pub use body::RigidBody;
pub use gjk::{Convex, Penetration, intersect, penetration};
pub use math::{Mat3, Quat, Vec3};
pub use narrow::contact;
pub use shape::Shape;
pub use world::{Contact, PhysicsWorld, StepStats};
