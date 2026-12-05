//! Arc 3D 图形引擎：离屏绘制、视口快照与场景拾取。
//!
//! 这一层只负责 3D 场景数据与 GPU 绘制，不依赖 GPUI。UI 控件、模型查看器和
//! 交互层后续可以建立在它上面；`arc-motion` 仍然负责 UI 动效与时间插值。
//!
//! 当前能力：透视相机、带法线网格、实例化模型、方向光 Lambert 着色、深度测试，
//! 离屏渲染、相机射线、最近三角形拾取、包围盒取景、OBJ 几何子集和多网格场景。
//! 场景查询走按网格缓存的三角形 BVH 与世界 AABB 宽相，绘制按网格合批并做视锥剔除。
//! OBJ 支持三角形/凸共面四边形、分组和法线，不应用 MTL/纹理。暂不承诺完整 PBR、
//! 骨骼动画、glTF 或刚体物理。

pub mod projected_image;
pub use projected_image::{ProjectedImageParams, ProjectedImageRenderer};
pub mod reflective;
pub use reflective::{ReflectiveParams, ReflectiveRenderer, ReflectiveTexture};
mod bvh;
mod obj;
mod renderer;
mod scene;
pub use bvh::{Bvh3d, BvhHit3d};
pub use obj::{ObjError3d, ObjPart3d, parse_obj};
pub use scene::{Object3d, Scene3d, pick_objects};
pub mod viewport;

pub use renderer::{
    Bounds3d, Camera3d, DirectionalLight, Frustum3d, Instance3d, Material3d, Mesh3d, PickHit3d,
    Plane3d, Ray3d, Renderer3d, Vertex3d, capture_rgba, normal_matrix, pick_mesh, trs_matrix,
};
pub use viewport::Viewport3d;
