//! 3D 视口演示面板：`arc-graphics3d` 离屏渲染 → `RenderImage` 上屏。
//!
//! 本地设计（非 Arc registry 复刻）：第四轮 OBJ 几何资源与多网格场景，复用快照通道。
//! - 单击拾取最近可见三角形，空白取消，选中替换金色材质（不是轮廓线）；
//! - 左键移动超过 4 逻辑像素后进入轨道旋转，滚轮推拉；
//! - 按钮编辑 TRS、重置、聚焦对象或适配场景；不包含三轴 Gizmo、撤销或物理。
//!
//! 四个立方体包含非均匀缩放薄板，延续第二轮逆转置法线矩阵光照。

use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

use arc_graphics3d::{
    Camera3d, DirectionalLight, Instance3d, Mesh3d, Object3d, Scene3d, Viewport3d, parse_obj,
};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant};
use gpui_kit::TestSupportExt;
use gpui_kit::{
    App, Bounds, Context, ElementId, Entity, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, Render, RenderImage, ScrollDelta,
    ScrollEvent, SharedString, Styled, Window, canvas, div, prelude::*, px,
};

/// 滚轮视距灵敏度。
const WHEEL_DOLLY_SPEED: f32 = 0.012;
/// 拖拽角速度（弧度 / 像素）。
const DRAG_ORBIT_SPEED: f32 = 0.008;
/// 俯仰夹取（±77°），避免越顶翻转。
const PITCH_LIMIT: f32 = 1.35;

type FrameKey = (u32, u32, Camera3d, u64);

/// 轨道相机 + 场景实例的共享状态；设备和首帧在后台准备。
struct ViewportState {
    viewport: Option<Viewport3d>,
    attempted: bool,
    loading: bool,
    gpu_generation: u64,
    prepared_frame: Option<(FrameKey, Arc<RenderImage>)>,
    frames: arc_ui::render_cache::ImageFrameCache<FrameKey>,
    scene_revision: u64,
    yaw: f32,
    pitch: f32,
    distance: f32,
    target: [f32; 3],
    objects: Vec<SceneObject>,
    meshes: Vec<Mesh3d>,
    mesh_indices: Vec<usize>,
    names: Vec<String>,
    originals: Vec<SceneObject>,
    model_scene: bool,
    /// 显式加载的本地预览模型名；不内嵌或分发第三方模型。
    resource_name: Option<String>,
    resource_error: Option<String>,
    selected: Option<usize>,
    dirty: bool,
    /// 正在拖拽的对象；`None` 表示按下时没命中模型（走轨道旋转）。
    object_drag: Option<ObjectDrag>,
}

/// 对象拖拽的抓取信息：在过抓取点、垂直于视线的平面上移动，保证跟手。
#[derive(Clone, Copy, Debug)]
struct ObjectDrag {
    index: usize,
    /// 拾取点到对象原点的世界偏移。
    grab_offset: [f32; 3],
    /// 拖拽平面法线（相机前向）。
    plane_normal: [f32; 3],
}

/// 本地演示场景的可编辑 TRS；不从矩阵反解欧拉角，避免多次编辑积累误差。
#[derive(Clone, Copy)]
struct SceneObject {
    position: [f32; 3],
    yaw: f32,
    pitch: f32,
    scale: [f32; 3],
    color: [f32; 4],
}

#[derive(Clone, Copy)]
enum Edit3d {
    Move(usize, f32),
    Rotate(f32),
    Scale(f32),
    Reset,
    Focus,
    FrameAll,
}

impl SceneObject {
    fn instance(self) -> Instance3d {
        Instance3d::trs(self.position, self.yaw, self.pitch, self.scale, self.color)
    }
}

impl ViewportState {
    fn camera(&self) -> Camera3d {
        Camera3d::orbit(self.target, self.yaw, self.pitch, self.distance)
    }

    fn instances(&self, highlight: bool) -> Vec<Instance3d> {
        self.objects
            .iter()
            .enumerate()
            .map(|(i, object)| {
                let mut instance = object.instance();
                // 选中材质是明确的演示色，取消后完全恢复原始色，不改几何和拾取范围。
                if highlight && self.selected == Some(i) {
                    instance.color = [1.0, 0.82, 0.20, 1.0];
                }
                instance
            })
            .collect()
    }

    fn scene(&self, highlight: bool) -> Scene3d {
        Scene3d {
            meshes: self.meshes.clone(),
            objects: self.scene_objects(highlight),
        }
    }

    fn scene_objects(&self, highlight: bool) -> Vec<Object3d> {
        self.instances(highlight)
            .into_iter()
            .enumerate()
            .map(|(i, instance)| Object3d {
                name: self.names[i].clone(),
                mesh_index: self.mesh_indices[i],
                instance,
            })
            .collect()
    }

    fn switch_scene(&mut self, aspect: f32) {
        let result = if self.model_scene {
            Ok((
                vec![Mesh3d::cube()],
                vec![0; 4],
                (1..=4).map(|i| format!("Cube {i}")).collect(),
                scene_objects(),
            ))
        } else {
            parse_obj(include_str!("../../assets/demo-model.obj"))
                .map(|parts| {
                    let names: Vec<String> = parts.iter().map(|p| p.name.clone()).collect();
                    let meshes = parts.into_iter().map(|p| p.mesh).collect();
                    let objects = vec![
                        SceneObject {
                            position: [-1.0, 0.3, 0.0],
                            yaw: 0.3,
                            pitch: 0.0,
                            scale: [1.0; 3],
                            color: [0.22, 0.5, 0.94, 1.0],
                        },
                        SceneObject {
                            position: [1.0, 0.3, 0.0],
                            yaw: 0.3,
                            pitch: 0.0,
                            scale: [0.85, 1.2, 0.85],
                            color: [0.3, 0.75, 0.55, 1.0],
                        },
                    ];
                    (meshes, vec![0, 1], names, objects)
                })
                .map_err(|e| e.to_string())
        };
        let (meshes, mesh_indices, names, objects) = match result {
            Ok(data) => data,
            Err(error) => {
                self.resource_error = Some(error);
                return;
            }
        };
        let scene = Scene3d {
            meshes: meshes.clone(),
            objects: objects
                .iter()
                .enumerate()
                .map(|(i, o)| Object3d {
                    name: names[i].clone(),
                    mesh_index: mesh_indices[i],
                    instance: o.instance(),
                })
                .collect(),
        };
        if let Some(viewport) = &mut self.viewport
            && let Err(error) = viewport.set_scene(&scene)
        {
            self.resource_error = Some(error);
            return;
        }
        self.meshes = meshes;
        self.mesh_indices = mesh_indices;
        self.names = names;
        self.originals = objects.clone();
        self.objects = objects;
        self.model_scene = !self.model_scene;
        self.resource_name = None;
        self.resource_error = None;
        self.object_drag = None;
        self.selected = None;
        self.dirty = true;
        self.edit(Edit3d::FrameAll, aspect);
    }

    fn pick(&mut self, position: [f32; 2], size: [f32; 2]) {
        let objects = self.scene_objects(false);
        self.selected = self
            .camera()
            .screen_ray(position, size)
            // 借用形式拾取：网格自带 BVH 缓存，不再为一次点击克隆整份几何。
            .and_then(|ray| arc_graphics3d::pick_objects(&self.meshes, &objects, ray))
            .map(|hit| hit.instance_index);
        self.dirty = true;
    }

    /// 按下时命中模型则开始对象拖拽：选中并记录抓取点，返回是否进入拖拽。
    fn begin_object_drag(&mut self, position: [f32; 2], size: [f32; 2]) -> bool {
        let objects = self.scene_objects(false);
        let camera = self.camera();
        let forward = [
            camera.target[0] - camera.eye[0],
            camera.target[1] - camera.eye[1],
            camera.target[2] - camera.eye[2],
        ];
        let Some(hit) = camera
            .screen_ray(position, size)
            .and_then(|ray| arc_graphics3d::pick_objects(&self.meshes, &objects, ray))
        else {
            return false;
        };
        let Some(object) = self.objects.get(hit.instance_index) else {
            return false;
        };
        let grab_offset = [
            hit.position[0] - object.position[0],
            hit.position[1] - object.position[1],
            hit.position[2] - object.position[2],
        ];
        self.selected = Some(hit.instance_index);
        self.object_drag = Some(ObjectDrag {
            index: hit.instance_index,
            grab_offset,
            plane_normal: forward,
        });
        self.dirty = true;
        true
    }

    /// 把光标射线投到抓取平面上，按抓取偏移反推对象新位置。
    fn drag_object(&mut self, position: [f32; 2], size: [f32; 2]) -> bool {
        let Some(drag) = self.object_drag else {
            return false;
        };
        let Some(ray) = self.camera().screen_ray(position, size) else {
            return false;
        };
        let Some(object) = self.objects.get(drag.index) else {
            return false;
        };
        // 平面过抓取点，法线为视线方向：屏幕上怎么拖，模型就怎么走。
        let plane_point = [
            object.position[0] + drag.grab_offset[0],
            object.position[1] + drag.grab_offset[1],
            object.position[2] + drag.grab_offset[2],
        ];
        let denominator = ray.direction[0] * drag.plane_normal[0]
            + ray.direction[1] * drag.plane_normal[1]
            + ray.direction[2] * drag.plane_normal[2];
        if denominator.abs() < 1e-5 {
            return false;
        }
        let distance = ((plane_point[0] - ray.origin[0]) * drag.plane_normal[0]
            + (plane_point[1] - ray.origin[1]) * drag.plane_normal[1]
            + (plane_point[2] - ray.origin[2]) * drag.plane_normal[2])
            / denominator;
        if !distance.is_finite() || distance <= 0.0 {
            return false;
        }
        let world = [
            ray.origin[0] + ray.direction[0] * distance,
            ray.origin[1] + ray.direction[1] * distance,
            ray.origin[2] + ray.direction[2] * distance,
        ];
        let object = &mut self.objects[drag.index];
        // 与按钮微调共用同一夹取范围，避免拖出可编辑区域。
        object.position[0] = (world[0] - drag.grab_offset[0]).clamp(-10.0, 10.0);
        object.position[1] = (world[1] - drag.grab_offset[1]).clamp(-10.0, 10.0);
        object.position[2] = (world[2] - drag.grab_offset[2]).clamp(-10.0, 10.0);
        self.dirty = true;
        true
    }

    fn end_object_drag(&mut self) {
        self.object_drag = None;
    }

    fn edit(&mut self, edit: Edit3d, aspect: f32) {
        if matches!(edit, Edit3d::FrameAll | Edit3d::Focus) {
            let index = if matches!(edit, Edit3d::Focus) {
                let Some(index) = self.selected else { return };
                Some(index)
            } else {
                None
            };
            if let Some(camera) = self
                .scene(false)
                .bounds(index)
                .and_then(|bounds| self.camera().frame_bounds(bounds, aspect))
            {
                self.target = camera.target;
                self.distance = camera
                    .eye
                    .iter()
                    .zip(camera.target)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt()
                    .clamp(0.5, 80.0);
            }
            return;
        }
        let Some(index) = self.selected else {
            return;
        };
        let object = &mut self.objects[index];
        match edit {
            Edit3d::Move(axis, delta) => {
                object.position[axis] = (object.position[axis] + delta).clamp(-10.0, 10.0)
            }
            Edit3d::Rotate(delta) => {
                object.yaw = (object.yaw + delta).rem_euclid(std::f32::consts::TAU)
            }
            Edit3d::Scale(factor) => {
                // 限制同一个倍率，保留非均匀比例，不逐轴裁剪使薄板变形。
                let lower = object.scale.iter().map(|v| 0.1 / v).fold(0.0, f32::max);
                let upper = object
                    .scale
                    .iter()
                    .map(|v| 4.0 / v)
                    .fold(f32::INFINITY, f32::min);
                let factor = factor.clamp(lower, upper);
                object.scale = object.scale.map(|v| v * factor);
            }
            Edit3d::Reset => *object = self.originals[index],
            Edit3d::Focus | Edit3d::FrameAll => unreachable!(),
        }
        self.dirty = true;
    }
}

impl ViewportState {
    fn new() -> Self {
        // 只准备数据，不在构造期创建 wgpu 设备：应用启动时不必为未打开的页面付出几百毫秒。
        Self {
            viewport: None,
            attempted: false,
            loading: false,
            gpu_generation: 0,
            prepared_frame: None,
            frames: Default::default(),
            scene_revision: 0,
            yaw: INITIAL_YAW,
            pitch: INITIAL_PITCH,
            distance: INITIAL_DISTANCE,
            target: [0.0, 0.3, 0.0],
            objects: scene_objects(),
            meshes: vec![Mesh3d::cube()],
            mesh_indices: vec![0; 4],
            names: (1..=4).map(|i| format!("Cube {i}")).collect(),
            originals: scene_objects(),
            model_scene: false,
            resource_name: None,
            resource_error: None,
            selected: None,
            dirty: true,
            object_drag: None,
        }
    }

    /// 外部模型使用统一显示尺度，避免扫描模型的米制尺寸与编辑步长不匹配。
    /// 仅做整体居中和等比缩放，不减面、不改法线和拓扑。
    fn load_obj_source(&mut self, source: &str, name: String, aspect: f32) -> Result<(), String> {
        let parts = parse_obj(source).map_err(|error| error.to_string())?;
        let bounds = parts
            .iter()
            .filter_map(|part| part.mesh.local_bounds())
            .reduce(|a, b| a.union(b))
            .ok_or("模型没有有效包围盒")?;
        let center = bounds.center();
        let extent = (0..3)
            .map(|axis| bounds.max[axis] - bounds.min[axis])
            .fold(0.0, f32::max);
        if !extent.is_finite() || extent <= 0.0 {
            return Err("模型尺寸无效".into());
        }
        let scale = 2.5 / extent;
        let mut names = Vec::new();
        let meshes: Vec<_> = parts
            .into_iter()
            .map(|part| {
                names.push(part.name);
                let vertices = part
                    .mesh
                    .vertices
                    .into_iter()
                    .map(|mut vertex| {
                        vertex.position = std::array::from_fn(|axis| {
                            (vertex.position[axis] - center[axis]) * scale
                        });
                        vertex
                    })
                    .collect();
                Mesh3d::indexed(vertices, part.mesh.indices)
            })
            .collect();
        let objects = vec![
            SceneObject {
                position: [0.0; 3],
                yaw: 0.0,
                pitch: 0.0,
                scale: [1.0; 3],
                color: [0.72, 0.78, 0.88, 1.0],
            };
            meshes.len()
        ];
        let scene = Scene3d {
            objects: objects
                .iter()
                .enumerate()
                .map(|(index, object)| Object3d {
                    name: names[index].clone(),
                    mesh_index: index,
                    instance: object.instance(),
                })
                .collect(),
            meshes,
        };
        scene.validate()?;
        if let Some(viewport) = &mut self.viewport {
            viewport.set_scene(&scene)?;
        }
        self.mesh_indices = (0..scene.meshes.len()).collect();
        self.meshes = scene.meshes;
        self.names = names;
        self.originals = objects.clone();
        self.objects = objects;
        self.model_scene = true;
        self.resource_name = Some(name);
        self.resource_error = None;
        self.selected = None;
        self.object_drag = None;
        self.yaw = 0.0;
        self.pitch = 0.15;
        self.dirty = true;
        self.edit(Edit3d::FrameAll, aspect);
        Ok(())
    }

    /// 离页使后台结果失效，重新进入时可发起新一轮准备。
    fn invalidate_gpu(&mut self) {
        self.gpu_generation = self.gpu_generation.wrapping_add(1);
        self.viewport = None;
        self.prepared_frame = None;
        self.loading = false;
        self.attempted = false;
    }
}

const INITIAL_YAW: f32 = 0.6;
const INITIAL_PITCH: f32 = 0.42;
const INITIAL_DISTANCE: f32 = 6.5;

/// 四个立方体：三原色系 + 一个非均匀缩放的「薄板」，展示深度与光照。
fn scene_objects() -> Vec<SceneObject> {
    use std::f32::consts::PI;
    vec![
        SceneObject {
            position: [0.0, 0.3, 0.0],
            yaw: 0.3,
            pitch: 0.0,
            scale: [1.0; 3],
            color: [0.22, 0.50, 0.94, 1.0],
        },
        SceneObject {
            position: [-1.6, 0.5, -1.0],
            yaw: PI * 0.15,
            pitch: 0.0,
            scale: [0.7, 1.8, 0.7],
            color: [0.30, 0.75, 0.55, 1.0],
        },
        SceneObject {
            position: [1.5, 0.15, 0.9],
            yaw: PI * 0.35,
            pitch: 0.12,
            scale: [1.8, 0.5, 1.0],
            color: [0.95, 0.61, 0.22, 1.0],
        },
        SceneObject {
            position: [-0.9, 0.25, 1.6],
            yaw: PI * 0.6,
            pitch: 0.0,
            scale: [0.6; 3],
            color: [0.95, 0.55, 0.38, 1.0],
        },
    ]
}

#[cfg(any(debug_assertions, test))]
fn build_scene() -> Vec<Instance3d> {
    scene_objects()
        .into_iter()
        .map(SceneObject::instance)
        .collect()
}

/// 3D 视口演示页：说明文字 + 画布面板。
pub struct Viewport3dStory {
    panel: Entity<Viewport3dPanel>,
    #[cfg(debug_assertions)]
    smoke_started: bool,
}

impl Viewport3dStory {
    pub fn release_gpu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.panel.update(cx, |panel, _| {
            let mut state = panel.state.lock().unwrap();
            let _ = state.frames.clear(window);
            state.invalidate_gpu();
        });
    }

    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            panel: cx.new(|_| {
                let panel = Viewport3dPanel::new("viewport3d-panel");
                // 仅显式指定路径时加载；默认启动行为不变，不把模型编译进应用。
                if let Some(path) = std::env::var_os("ARC_GALLERY_OBJ_PATH") {
                    let path = std::path::PathBuf::from(path);
                    let result = (|| -> Result<(), String> {
                        if std::fs::metadata(&path).map_err(|e| e.to_string())?.len()
                            > 16 * 1024 * 1024
                        {
                            return Err("OBJ 输入超过 16MiB".into());
                        }
                        let source = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                        let name = path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned();
                        panel
                            .state
                            .lock()
                            .unwrap()
                            .load_obj_source(&source, name, 1.5)
                    })();
                    if let Err(error) = result {
                        panel.state.lock().unwrap().resource_error = Some(error);
                    }
                }
                panel
            }),
            #[cfg(debug_assertions)]
            smoke_started: false,
        }
    }
}

impl Render for Viewport3dStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        if !self.smoke_started
            && let Ok(directory) = std::env::var("ARC_GALLERY_3D_SMOKE_DIR")
        {
            self.smoke_started = true;
            start_native_smoke(self.panel.clone(), directory.into(), _window, cx);
        }
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        div()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(div().text_size(Typography::TEXT_XS).text_color(colors.text_secondary).child(
                locale.text(
                    "3D 模型资源：下方可加载内建 OBJ（金字塔与八面体），各网格均支持精确拾取、位移/旋转/缩放、重置与取景。单击选择，空白取消；按住模型拖动可平移该模型，在空白处拖动旋转视角，滚轮推拉；当前仅导入几何，不含材质纹理。",
                    "3D model resources: load the bundled OBJ pyramid/octahedron below. Each mesh supports precise picking, TRS, reset and framing. Click to select, empty-click to clear, drag a mesh to move it, drag empty space to orbit, wheel to dolly. Geometry only, no material textures.",
                ),
            ))
            .child(
                div()
                    .h(px(600.0))
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .overflow_hidden()
                    .relative()
                    .child(self.panel.clone()),
            )
    }
}

/// 3D 视口画布。
pub struct Viewport3dPanel {
    id: SharedString,
    state: Arc<Mutex<ViewportState>>,
    /// 拖拽旋转时的上一次光标位置（窗口坐标）。
    drag_last: Option<Point<Pixels>>,
    drag_origin: Option<Point<Pixels>>,
    dragged: bool,
    /// 本次按下是否命中模型：命中则拖拽模型，否则拖拽相机。
    object_drag: bool,
    /// paint 期间记录的画布 bounds，供监听器做窗口坐标 → 画布局部坐标换算。
    bounds_cell: Arc<Mutex<Option<Bounds<Pixels>>>>,
    /// 上一次 paint 的 CPU 耗时（微秒），仅 UI 线程写。
    last_frame_us: Arc<std::sync::atomic::AtomicU64>,
    /// 调试验收与布局回归读取真实按钮边界，不使用固定屏幕坐标。
    control_bounds: Arc<Mutex<std::collections::BTreeMap<&'static str, Bounds<Pixels>>>>,
}

impl Viewport3dPanel {
    pub fn new(id: &str) -> Self {
        Self {
            id: SharedString::from(id.to_string()),
            state: Arc::new(Mutex::new(ViewportState::new())),
            drag_last: None,
            drag_origin: None,
            dragged: false,
            object_drag: false,
            bounds_cell: Arc::new(Mutex::new(None)),
            last_frame_us: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            control_bounds: Arc::new(Mutex::new(std::collections::BTreeMap::new())),
        }
    }

    /// 只查询状态，绝不能在 render 或测试查询中同步创建设备。
    pub fn gpu_available(&self) -> bool {
        self.state
            .lock()
            .is_ok_and(|state| state.viewport.is_some())
    }

    fn prepare_gpu(
        &mut self,
        width: u32,
        height: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (generation, scene, camera, revision) = {
            let mut state = self.state.lock().unwrap();
            if state.attempted {
                return;
            }
            state.attempted = true;
            state.loading = true;
            (
                state.gpu_generation,
                state.scene(true),
                state.camera(),
                state.scene_revision.wrapping_add(u64::from(state.dirty)),
            )
        };
        let weak = cx.entity().downgrade();
        window.spawn(cx, async move |cx| {
            let result = cx.background_executor().spawn(async move {
                let start = Instant::now();
                let mut viewport = Viewport3d::new(width, height, &scene.meshes[0], scene.objects.len())
                    .ok_or_else(|| "本机无可用 GPU adapter / device".to_string())?;
                let device_ms = start.elapsed().as_secs_f64() * 1000.0;
                viewport.set_scene(&scene)?;
                let frame = viewport.render_bgra_frame(camera, DirectionalLight::default(), None);
                if std::env::var_os("ARC_GALLERY_3D_DEBUG").is_some() {
                    eprintln!("viewport3d background device_ms={device_ms:.2} first_frame_total_ms={:.2}", start.elapsed().as_secs_f64() * 1000.0);
                }
                Ok::<_, String>((viewport, Arc::new(RenderImage::new(vec![frame]))))
            }).await;
            let _ = cx.update(|window, cx| {
                let Some(panel) = weak.upgrade() else { return; };
                panel.update(cx, |panel, cx| {
                    panel.apply_gpu_result(
                        generation,
                        result,
                        (width, height, camera, revision),
                        window,
                        cx,
                    );
                });
            });
        }).detach();
    }

    /// 后台准备结果的唯一写入口：generation 不匹配就丢弃，保证离页后旧任务不会污染新页面。
    fn apply_gpu_result(
        &mut self,
        generation: u64,
        result: Result<(Viewport3d, Arc<RenderImage>), String>,
        key: FrameKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut state = self.state.lock().unwrap();
        if state.gpu_generation != generation {
            return;
        }
        state.loading = false;
        match result {
            Ok((viewport, frame)) => {
                state.viewport = Some(viewport);
                state.prepared_frame = Some((key, frame));
            }
            Err(error) => state.resource_error = Some(error),
        }
        cx.notify();
        window.refresh();
    }

    fn on_scroll(&mut self, ev: &ScrollEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let delta = ev.delta.pixel_delta(px(12.0));
        let dy = f32::from(delta.y);
        let dy = match ev.delta {
            ScrollDelta::Lines(_) => dy * 2.0,
            ScrollDelta::Pixels(_) => dy,
        };
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        st.distance = (st.distance * (dy * WHEEL_DOLLY_SPEED).exp()).clamp(0.5, 80.0);
        cx.notify();
        cx.stop_propagation();
    }

    fn on_left_down(&mut self, ev: &MouseDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        self.drag_last = Some(ev.position);
        self.drag_origin = Some(ev.position);
        self.dragged = false;
        // 按下即判定：命中模型 → 拖模型；空白处 → 拖相机。
        self.object_drag = self
            .canvas_position(ev.position)
            .is_some_and(|(position, size)| {
                self.state
                    .lock()
                    .map(|mut state| state.begin_object_drag(position, size))
                    .unwrap_or(false)
            });
        if self.object_drag {
            // 选中色需要立刻出现，不等鼠标抬起。
            cx.notify();
        }
        cx.stop_propagation();
    }

    /// 窗口坐标 → 画布局部坐标与尺寸；画布外返回 `None`。
    fn canvas_position(&self, position: Point<Pixels>) -> Option<([f32; 2], [f32; 2])> {
        let bounds = (*self.bounds_cell.lock().ok()?)?;
        bounds.contains(&position).then(|| {
            (
                [
                    f32::from(position.x - bounds.origin.x),
                    f32::from(position.y - bounds.origin.y),
                ],
                [f32::from(bounds.size.width), f32::from(bounds.size.height)],
            )
        })
    }

    fn on_mouse_move(&mut self, ev: &MouseMoveEvent, _w: &mut Window, cx: &mut Context<Self>) {
        let Some(last) = self.drag_last else {
            return;
        };
        if ev.pressed_button != Some(MouseButton::Left) {
            self.drag_last = None;
            self.drag_origin = None;
            self.object_drag = false;
            if let Ok(mut state) = self.state.lock() {
                state.end_object_drag();
            }
            return;
        }
        if self.object_drag {
            // 拖模型：不设位移阈值，抓起来就能跟手移动。
            let moved = self
                .canvas_position(ev.position)
                .is_some_and(|(position, size)| {
                    self.state
                        .lock()
                        .map(|mut state| state.drag_object(position, size))
                        .unwrap_or(false)
                });
            self.drag_last = Some(ev.position);
            self.dragged = true;
            if moved {
                cx.notify();
            }
            cx.stop_propagation();
            return;
        }
        if !self.dragged {
            let origin = self.drag_origin.unwrap_or(last);
            let dx = f32::from(ev.position.x - origin.x);
            let dy = f32::from(ev.position.y - origin.y);
            if dx * dx + dy * dy < 16.0 {
                return;
            }
            self.dragged = true;
        }
        let dx = f32::from(ev.position.x - last.x);
        let dy = f32::from(ev.position.y - last.y);
        self.drag_last = Some(ev.position);
        if let Ok(mut st) = self.state.lock() {
            st.yaw += dx * DRAG_ORBIT_SPEED;
            st.pitch = (st.pitch + dy * DRAG_ORBIT_SPEED).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        }
        cx.notify();
        cx.stop_propagation();
    }

    fn on_mouse_up(&mut self, ev: &MouseUpEvent, _w: &mut Window, cx: &mut Context<Self>) {
        if self.object_drag {
            self.object_drag = false;
            if let Ok(mut state) = self.state.lock() {
                state.end_object_drag();
            }
        }
        let origin = self.drag_origin.take();
        if self.drag_last.take().is_none() {
            return;
        }
        let moved = origin.is_some_and(|p| {
            let dx = f32::from(ev.position.x - p.x);
            let dy = f32::from(ev.position.y - p.y);
            dx * dx + dy * dy >= 16.0
        });
        if !self.dragged
            && !moved
            && let Some(bounds) = *self.bounds_cell.lock().unwrap()
            && bounds.contains(&ev.position)
            && let Ok(mut state) = self.state.lock()
        {
            state.pick(
                [
                    f32::from(ev.position.x - bounds.origin.x),
                    f32::from(ev.position.y - bounds.origin.y),
                ],
                [f32::from(bounds.size.width), f32::from(bounds.size.height)],
            );
        }
        self.dragged = false;
        cx.notify();
        cx.stop_propagation();
    }

    fn edit(&mut self, edit: Edit3d, cx: &mut Context<Self>) {
        let aspect = self
            .bounds_cell
            .lock()
            .unwrap()
            .map(|b| f32::from(b.size.width) / f32::from(b.size.height).max(1.0))
            .unwrap_or(1.0);
        if let Ok(mut state) = self.state.lock() {
            state.edit(edit, aspect);
        }
        cx.notify();
    }
}

impl Render for Viewport3dPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = self.gpu_available();
        let preparing = {
            let state = self.state.lock().unwrap();
            !state.attempted || state.loading
        };
        let weak = cx.entity().downgrade();
        let state = self.state.clone();
        let frame_us = self.last_frame_us.clone();
        let bounds_cell = self.bounds_cell.clone();
        let id = ElementId::Name(self.id.clone());

        let paint = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, cx: &mut App| {
            if let Ok(mut b) = bounds_cell.lock() {
                *b = Some(bounds);
            }
            let w = f32::from(bounds.size.width).max(1.0) as u32;
            let h = f32::from(bounds.size.height).max(1.0) as u32;
            if let Some(panel) = weak.upgrade() {
                panel.update(cx, |panel, cx| panel.prepare_gpu(w, h, window, cx));
            }
            let Ok(mut st) = state.lock() else {
                return;
            };
            if st.viewport.is_none() {
                return;
            }
            let camera = st.camera();
            let objects = st.dirty.then(|| st.scene_objects(true));
            if st.dirty {
                st.scene_revision = st.scene_revision.wrapping_add(1);
            }
            st.dirty = false;
            let key = (w, h, camera, st.scene_revision);
            let prepared = st
                .prepared_frame
                .take()
                .filter(|(previous, _)| *previous == key)
                .map(|(_, frame)| frame);
            let ViewportState {
                viewport, frames, ..
            } = &mut *st;
            let Some(vp) = viewport.as_mut() else { return };
            let painted = frames.paint(key, bounds, window, || {
                if let Some(frame) = prepared {
                    return frame;
                }
                vp.resize(w, h);
                let t0 = Instant::now();
                if let Some(objects) = objects {
                    vp.update_scene_objects(&objects).expect("场景对象引用有效");
                }
                let frame = vp.render_bgra_frame(camera, DirectionalLight::default(), None);
                frame_us.store(
                    t0.elapsed().as_micros() as u64,
                    std::sync::atomic::Ordering::Relaxed,
                );
                Arc::new(RenderImage::new(vec![frame]))
            });
            if std::env::var("ARC_GALLERY_3D_DEBUG").is_ok() {
                eprintln!(
                    "viewport3d paint: bounds {:?}x{:?} painted={painted:?}",
                    bounds.size.width, bounds.size.height
                );
            }
        };

        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let state = self.state.lock().unwrap();
        let selected = state.selected;
        let status = selected
            .map(|i| {
                let object = state.objects[i];
                format!(
                    "{} · XYZ ({:.2}, {:.2}, {:.2}) · Y {:.0}° · S ({:.2}, {:.2}, {:.2})",
                    state.names[i],
                    object.position[0],
                    object.position[1],
                    object.position[2],
                    object.yaw.to_degrees(),
                    object.scale[0],
                    object.scale[1],
                    object.scale[2]
                )
            })
            .unwrap_or_else(|| {
                locale
                    .text(
                        "未选中 · 点击物体开始编辑",
                        "No selection · click an object",
                    )
                    .to_string()
            });
        let model_scene = state.model_scene;
        let resource_status = state.resource_error.clone().unwrap_or_else(|| {
            format!(
                "{} · {} {} · {} {} · {} {}{}",
                if model_scene {
                    state.resource_name.as_deref().unwrap_or("demo-model.obj")
                } else {
                    locale.text("内建立方体", "Built-in cubes")
                },
                state.meshes.len(),
                locale.text("网格", "meshes"),
                state.objects.len(),
                locale.text("对象", "objects"),
                state
                    .meshes
                    .iter()
                    .map(Mesh3d::triangle_count)
                    .sum::<usize>(),
                locale.text("三角形", "triangles"),
                if model_scene {
                    locale.text(" · 仅几何，无材质纹理", " · geometry only, no textures")
                } else {
                    ""
                },
            )
        });
        drop(state);
        let model_measured = self.control_bounds.clone();
        let mut controls = div().flex().flex_wrap().gap(Spacing::S1);
        for (key, zh, en, edit) in [
            ("x-minus", "X−", "X−", Edit3d::Move(0, -0.2)),
            ("x-plus", "X+", "X+", Edit3d::Move(0, 0.2)),
            ("y-minus", "Y−", "Y−", Edit3d::Move(1, -0.2)),
            ("y-plus", "Y+", "Y+", Edit3d::Move(1, 0.2)),
            ("z-minus", "Z−", "Z−", Edit3d::Move(2, -0.2)),
            ("z-plus", "Z+", "Z+", Edit3d::Move(2, 0.2)),
            (
                "rotate-minus",
                "旋转−",
                "Rotate−",
                Edit3d::Rotate(-std::f32::consts::PI / 12.0),
            ),
            (
                "rotate-plus",
                "旋转+",
                "Rotate+",
                Edit3d::Rotate(std::f32::consts::PI / 12.0),
            ),
            ("scale-minus", "缩小", "Smaller", Edit3d::Scale(1.0 / 1.1)),
            ("scale-plus", "放大", "Larger", Edit3d::Scale(1.1)),
            ("reset", "重置", "Reset", Edit3d::Reset),
            ("focus", "聚焦", "Focus", Edit3d::Focus),
            ("frame-all", "全部入镜", "Frame all", Edit3d::FrameAll),
        ] {
            let measured = self.control_bounds.clone();
            controls = controls.child(
                div()
                    .relative()
                    // 测量层放在按钮前面：canvas 只记录真实布局边界，不能盖住按钮的点击命中区域。
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                measured.lock().unwrap().insert(key, bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(
                        Button::new(format!("viewport3d-{key}"))
                            .label(locale.text(zh, en))
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .disabled(
                                !ready || (selected.is_none() && !matches!(edit, Edit3d::FrameAll)),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| this.edit(edit, cx))),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .id(id)
                    .test_support()
                    .relative()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .on_scroll(cx.listener(Self::on_scroll))
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::on_left_down))
                    .on_mouse_move(cx.listener(Self::on_mouse_move))
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
                    .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
                    // canvas 本身必须撑满，避免 auto 高度塌缩。
                    .child(canvas(|_, _, _| (), paint).size_full())
                    .when(!ready, |el| {
                        el.child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_muted)
                                .child(if preparing {
                                    locale.text("正在准备三维视口…", "Preparing 3D viewport…")
                                } else {
                                    locale.text(
                                        "三维视口初始化失败",
                                        "3D viewport initialization failed",
                                    )
                                }),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(Spacing::S2)
                    .p(Spacing::S3)
                    .bg(colors.surface_raised)
                    .border_t_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .id("viewport3d-status")
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_secondary)
                            .child(status),
                    )
                    .child(controls)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .flex_none()
                                    .relative()
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                model_measured
                                                    .lock()
                                                    .unwrap()
                                                    .insert("model-toggle", bounds);
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .size_full(),
                                    )
                                    .child(
                                        Button::new("viewport3d-model-toggle")
                                            .label(locale.text(
                                                if model_scene {
                                                    "返回立方体"
                                                } else {
                                                    "加载 OBJ 示例"
                                                },
                                                if model_scene {
                                                    "Back to cubes"
                                                } else {
                                                    "Load OBJ demo"
                                                },
                                            ))
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Secondary)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                let aspect = this
                                                    .bounds_cell
                                                    .lock()
                                                    .unwrap()
                                                    .map(|b| {
                                                        f32::from(b.size.width)
                                                            / f32::from(b.size.height).max(1.0)
                                                    })
                                                    .unwrap_or(1.0);
                                                this.state.lock().unwrap().switch_scene(aspect);
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(resource_status),
                            ),
                    ),
            )
            .into_any()
    }
}

/// 显式环境变量启用的原生冒烟验收。只向本窗口派发输入，不注入系统键鼠。
/// 截图沿用仓库 PrintWindow 脚本；每步截图前等待应用重绘，结束后退出本测试进程。
#[cfg(debug_assertions)]
fn start_native_smoke(
    panel: Entity<Viewport3dPanel>,
    directory: std::path::PathBuf,
    window: &Window,
    cx: &App,
) {
    use gpui_kit::{PlatformInput, point};
    window
        .spawn(cx, async move |cx| {
            let mut records = Vec::new();
            for (step, name) in [
                "initial",
                "selected",
                "moved",
                "rotated",
                "scaled",
                "reset",
                "orbit",
                "focus",
                "frame-all",
                "dark",
                "light",
                "cleared",
                "dolly",
                "obj-loaded",
                "obj-selected",
                "obj-moved",
                "obj-focus",
                "obj-reset",
                "obj-frame-all",
                "obj-second",
                "cubes-restored",
                "obj-reloaded",
                "obj-dark",
                "obj-light",
            ]
            .into_iter()
            .enumerate()
            {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(350))
                    .await;
                let result = cx.update(|window, cx| -> Result<serde_json::Value, String> {
                    let (bounds, selected, previous_distance, buttons) = {
                        let p = panel.read(cx);
                        let bounds = p.bounds_cell.lock().unwrap().ok_or("画布尚未绘制")?;
                        let state = p.state.lock().unwrap();
                        let buttons = p.control_bounds.lock().unwrap().clone();
                        (bounds, state.selected, state.distance, buttons)
                    };
                    let center = point(
                        bounds.origin.x + bounds.size.width / 2.0,
                        bounds.origin.y + bounds.size.height / 2.0,
                    );
                    let click = |position, window: &mut Window, cx: &mut App| {
                        window.dispatch_event(
                            PlatformInput::MouseDown(MouseDownEvent {
                                position,
                                button: MouseButton::Left,
                                click_count: 1,
                                ..Default::default()
                            }),
                            cx,
                        );
                        window.dispatch_event(
                            PlatformInput::MouseUp(MouseUpEvent {
                                position,
                                button: MouseButton::Left,
                                ..Default::default()
                            }),
                            cx,
                        );
                    };
                    let key = match step {
                        2 => Some("x-plus"),
                        3 => Some("rotate-plus"),
                        4 => Some("scale-plus"),
                        5 => Some("reset"),
                        7 => Some("focus"),
                        8 => Some("frame-all"),
                        13 | 20 | 21 => Some("model-toggle"),
                        15 => Some("x-plus"),
                        16 => Some("focus"),
                        17 => Some("reset"),
                        18 => Some("frame-all"),
                        _ => None,
                    };
                    if let Some(key) = key {
                        let b = buttons.get(key).ok_or("缺少按钮布局")?;
                        let position = point(
                            b.origin.x + b.size.width / 2.0,
                            b.origin.y + b.size.height / 2.0,
                        );
                        if position.y > window.viewport_size().height {
                            return Err(format!("按钮被裁剪：{key}"));
                        }
                        click(position, window, cx);
                    } else {
                        match step {
                            1 => click(center, window, cx),
                            14 | 19 => {
                                // 从实际几何求可点击位置，再派发本窗口真实坐标事件。
                                let position = {
                                    let p = panel.read(cx);
                                    let state = p.state.lock().unwrap();
                                    let scene = state.scene(false);
                                    let target = if step == 14 { 0 } else { 1 };
                                    let size = [f32::from(bounds.size.width), f32::from(bounds.size.height)];
                                    (8..size[1] as u32).step_by(5).find_map(|y| {
                                        (8..size[0] as u32).step_by(5).find_map(|x| {
                                            let hit = scene.pick(state.camera().screen_ray([x as f32, y as f32], size)?);
                                            hit.filter(|h| h.instance_index == target).map(|_| point(bounds.origin.x + px(x as f32), bounds.origin.y + px(y as f32)))
                                        })
                                    }).ok_or("模型未出现在可拾取画面中")?
                                };
                                click(position, window, cx);
                            }
                            6 => {
                                let end = point(center.x + px(45.0), center.y + px(20.0));
                                window.dispatch_event(
                                    PlatformInput::MouseDown(MouseDownEvent {
                                        position: center,
                                        button: MouseButton::Left,
                                        click_count: 1,
                                        ..Default::default()
                                    }),
                                    cx,
                                );
                                window.dispatch_event(
                                    PlatformInput::MouseMove(MouseMoveEvent {
                                        position: end,
                                        pressed_button: Some(MouseButton::Left),
                                        ..Default::default()
                                    }),
                                    cx,
                                );
                                window.dispatch_event(
                                    PlatformInput::MouseUp(MouseUpEvent {
                                        position: end,
                                        button: MouseButton::Left,
                                        ..Default::default()
                                    }),
                                    cx,
                                );
                            }
                            9 | 10 | 22 | 23 => {
                                // 通过 Gallery 的正式入口切换，避免只修改全局主题却留下旧的工具栏/状态文案。
                                let root = window
                                    .root::<gpui_kit::base::Root>()
                                    .flatten()
                                    .ok_or("缺少窗口根视图")?;
                                let gallery = root
                                    .read(cx)
                                    .view()
                                    .clone()
                                    .downcast::<crate::app::GalleryApp>()
                                    .map_err(|_| "根视图不是 Gallery")?;
                                gallery.update(cx, |gallery, cx| {
                                    gallery.set_mode(
                                        if step == 9 || step == 22 {
                                            arc_tokens::ThemeMode::Dark
                                        } else {
                                            arc_tokens::ThemeMode::Light
                                        },
                                        cx,
                                    )
                                });
                            }
                            11 => click(
                                point(bounds.origin.x + px(4.0), bounds.origin.y + px(4.0)),
                                window,
                                cx,
                            ),
                            12 => {
                                window.dispatch_event(
                                    PlatformInput::Scroll(ScrollEvent {
                                        position: center,
                                        delta: ScrollDelta::Pixels(point(px(0.0), px(20.0))),
                                        ..Default::default()
                                    }),
                                    cx,
                                );
                            }
                            _ => {}
                        }
                    }
                    let p = panel.read(cx);
                    let state = p.state.lock().unwrap();
                    if (1..=10).contains(&step) && state.selected != Some(0) {
                        return Err(format!("选择失效：{name}"));
                    }
                    if ((11..=13).contains(&step) || step == 20) && state.selected.is_some() {
                        return Err("空白未取消".into());
                    }
                    if step == 2 && (state.objects[0].position[0] - 0.2).abs() > 1e-5 {
                        return Err("位移按钮未生效".into());
                    }
                    if step == 3 && state.objects[0].yaw <= 0.3 {
                        return Err("旋转按钮未生效".into());
                    }
                    if step == 4 && state.objects[0].scale[0] <= 1.0 {
                        return Err("缩放按钮未生效".into());
                    }
                    if step == 5 && state.objects[0].instance().model != build_scene()[0].model {
                        return Err("重置未完整恢复 TRS".into());
                    }
                    if step == 7 && state.distance >= previous_distance {
                        return Err("聚焦未拉近选中对象".into());
                    }
                    if step == 8 && state.distance <= previous_distance {
                        return Err("全部入镜未扩大取景范围".into());
                    }
                    if step == 12 && state.distance <= previous_distance {
                        return Err("滚轮推拉未生效".into());
                    }
                    if step == 6 && (state.yaw == INITIAL_YAW || state.selected != selected) {
                        return Err("轨道旋转或选择保持失败".into());
                    }
                    if ((13..=19).contains(&step) || step >= 21) && (!state.model_scene || state.meshes.len() != 2 || state.resource_error.is_some()) { return Err("OBJ 多网格场景切换失败".into()); }
                    if (14..=18).contains(&step) && state.selected != Some(0) { return Err("OBJ 选择保持失败".into()); }
                    if step == 15 && (state.objects[0].position[0] + 0.8).abs() > 1e-5 { return Err("OBJ 位移失败".into()); }
                    if step == 17 && state.objects[0].instance().model != state.originals[0].instance().model { return Err("OBJ 重置失败".into()); }
                    if step == 19 && state.selected != Some(1) { return Err("第二网格拾取失败".into()); }
                    if step == 20 && (state.model_scene || state.objects.len() != 4) { return Err("立方体回切失败".into()); }
                    window.refresh();
                    Ok(serde_json::json!({"meshes": state.meshes.len(), "objects": state.objects.len(), "model_scene": state.model_scene, "step": name, "selected": state.selected,
                    "position": state.objects[0].position, "scale": state.objects[0].scale,
                    "object_yaw": state.objects[0].yaw,
                    "yaw": state.yaw, "target": state.target, "distance": state.distance,
                    "canvas": [f32::from(bounds.size.width), f32::from(bounds.size.height)]}))
                });
                let record = match result {
                    Ok(Ok(record)) => record,
                    other => {
                        records.push(serde_json::json!({"error": format!("{other:?}")}));
                        break;
                    }
                };
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(350))
                    .await;
                let path = directory.join(format!("p4-{name}.png"));
                let capture = cx
                    .background_executor()
                    .spawn(async move {
                        std::process::Command::new("python")
                            .arg(
                                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                                    .join("../../.workbuddy/shots/shot.py"),
                            )
                            .arg(path)
                            .output()
                    })
                    .await;
                let screenshot_ok = capture.as_ref().is_ok_and(|o| o.status.success());
                records.push(serde_json::json!({"state": record, "screenshot_ok": screenshot_ok}));
                if !screenshot_ok {
                    break;
                }
            }
            let _ = std::fs::write(
                directory.join("p4-native-results.json"),
                serde_json::to_string_pretty(&records).expect("诊断记录可序列化"),
            );
            let _ = cx.update(|_, cx| cx.quit());
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 后台 GPU 准备完成后再绘制一帧；不同测试对 VisualTestContext 的命名不一致，用宏内联。
    macro_rules! wait_for_gpu {
        ($cx:expr) => {{
            $cx.run_until_parked();
            $cx.update(|window, cx| window.render_frame(cx));
        }};
    }

    /// 入场只发起后台准备；快速离页后，旧 generation 的结果不得写回。
    #[gpui_kit::test]
    fn viewport_entry_defers_gpu_work_and_discards_stale_result(cx: &mut gpui_kit::TestAppContext) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::test::TestWindowExt as _;

        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());

        vcx.update(|window, cx| window.render_frame(cx));
        assert!(
            panel.read_with(vcx, |p, _| p.state.lock().unwrap().attempted),
            "首帧必须发起后台准备"
        );

        // 离页使 generation 递增；随后用旧 generation 直接调用结果写入口，
        // 不依赖后台线程时序即可验证过期结果被丢弃。
        vcx.update(|window, cx| story.update(cx, |s, cx| s.release_gpu(window, cx)));
        let (stale_generation, generation) = panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert!(!state.attempted && !state.loading && state.viewport.is_none());
            (state.gpu_generation.wrapping_sub(1), state.gpu_generation)
        });

        vcx.update(|window, cx| {
            let camera = panel.read_with(cx, |p, _| p.state.lock().unwrap().camera());
            panel.update(cx, |p, cx| {
                p.apply_gpu_result(
                    stale_generation,
                    Err("过期任务的错误".into()),
                    (640, 480, camera, 1),
                    window,
                    cx,
                );
            });
        });
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert!(state.resource_error.is_none(), "过期错误不得写回新配置");
            assert!(state.viewport.is_none(), "过期 GPU 结果不得写回新配置");
            assert!(!state.loading, "过期任务不得改变新的加载状态");
            assert_eq!(state.gpu_generation, generation);
        });
    }

    #[test]
    fn external_obj_preview_normalizes_frames_and_preserves_scene_on_error() {
        let mut state = ViewportState::new();
        state
            .load_obj_source(
                "v 10 20 30\nv 10.1 20 30\nv 10 20.1 30\nf 1 2 3",
                "external.obj".into(),
                1.5,
            )
            .unwrap();
        assert!(state.model_scene);
        assert_eq!(state.resource_name.as_deref(), Some("external.obj"));
        assert_eq!(state.meshes[0].triangle_count(), 1);
        let bounds = state.scene(false).bounds(None).unwrap();
        assert!(bounds.center().iter().all(|value| value.abs() < 1e-4));
        assert!((bounds.max[0] - bounds.min[0] - 2.5).abs() < 1e-3);
        assert!(state.distance > 1.0);
        assert!(
            state
                .load_obj_source("broken", "bad.obj".into(), 1.5)
                .is_err()
        );
        assert_eq!(state.resource_name.as_deref(), Some("external.obj"));
        assert_eq!(state.meshes[0].triangle_count(), 1);
        state.switch_scene(1.5);
        assert!(!state.model_scene);
        assert!(state.resource_name.is_none());
        assert_eq!(state.objects.len(), 4);
    }

    #[gpui_kit::test]
    fn viewport_canvas_fills_panel_instead_of_collapsing(cx: &mut gpui_kit::TestAppContext) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::test::TestWindowExt as _;

        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, cx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        cx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(cx);
        cx.update(|_, cx| {
            let panel = story.read(cx).panel.read(cx);
            if !panel.gpu_available() {
                eprintln!("跳过画布绘制验收：无可用 GPU 适配器");
                return;
            }
            let bounds = panel.bounds_cell.lock().unwrap().expect("画布必须参与绘制");
            assert!(bounds.size.width > px(0.0));
            // 600px 面板扣除控制条和边框后仍应有确定高度，不能回归到 auto=0。
            assert!(bounds.size.height > px(470.0), "实际画布边界：{bounds:?}");
        });
    }

    #[gpui_kit::test]
    fn viewport_click_drag_clear_and_transform_controls(cx: &mut gpui_kit::TestAppContext) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::{PlatformInput, point, test::TestWindowExt as _};
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());
        vcx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(vcx);
        if !panel.read_with(vcx, |p, _| p.gpu_available()) {
            return;
        }
        let bounds = panel.read_with(vcx, |p, _| p.bounds_cell.lock().unwrap().unwrap());
        let center = point(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height / 2.0,
        );
        let click = |position, window: &mut Window, cx: &mut App| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    button: MouseButton::Left,
                    position,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position,
                    ..Default::default()
                }),
                cx,
            );
            window.render_frame(cx);
        };
        vcx.update(|window, cx| click(center, window, cx));
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert_eq!(state.selected, Some(0));
            assert_eq!(state.yaw, INITIAL_YAW, "单击不能改变相机");
            assert_eq!(state.instances(true)[0].color, [1.0, 0.82, 0.20, 1.0]);
        });
        let move_button = panel.read_with(vcx, |p, _| p.control_bounds.lock().unwrap()["x-plus"]);
        vcx.update(|window, cx| {
            // 按实际窗口坐标点击，覆盖测量层遮挡按钮的原生命中回归。
            click(
                point(
                    move_button.origin.x + move_button.size.width / 2.0,
                    move_button.origin.y + move_button.size.height / 2.0,
                ),
                window,
                cx,
            );
        });
        panel.read_with(vcx, |p, _| {
            assert!((p.state.lock().unwrap().objects[0].position[0] - 0.2).abs() < 1e-5)
        });
        vcx.update(|window, cx| {
            window.click("viewport3d-reset", cx);
            window.render_frame(cx);
            // 从空白处拖拽：仍然旋转相机，模型不动。
            window.drag(
                point(bounds.origin.x + px(10.0), bounds.origin.y + px(10.0)),
                point(bounds.origin.x + px(50.0), bounds.origin.y + px(30.0)),
                cx,
            );
            window.render_frame(cx);
        });
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert_eq!(
                state.objects[0].position,
                [0.0, 0.3, 0.0],
                "空白拖拽不改模型"
            );
            assert_ne!(state.yaw, INITIAL_YAW, "空白拖拽应旋转相机");
        });
        let state_handle = panel.read_with(vcx, |p, _| p.state.clone());
        vcx.update(|window, cx| {
            // 复位相机后再从模型上拖拽：应移动模型，而不是转动相机。
            if let Ok(mut state) = state_handle.lock() {
                state.yaw = INITIAL_YAW;
                state.pitch = INITIAL_PITCH;
                state.distance = INITIAL_DISTANCE;
            }
            window.render_frame(cx);
            window.drag(center, point(center.x + px(60.0), center.y), cx);
            window.render_frame(cx);
        });
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert_ne!(
                state.objects[0].position,
                [0.0, 0.3, 0.0],
                "模型上的拖拽应移动模型"
            );
            assert!(
                (state.yaw - INITIAL_YAW).abs() < 1e-5,
                "拖模型不应转动相机：{}",
                state.yaw
            );
            assert_eq!(state.selected, Some(0), "拖拽保持选中");
        });
        vcx.update(|window, cx| {
            click(
                point(bounds.origin.x + px(4.0), bounds.origin.y + px(4.0)),
                window,
                cx,
            )
        });
        panel.read_with(vcx, |p, _| {
            assert_eq!(p.state.lock().unwrap().selected, None)
        });
    }

    /// 一次手势完成「选中 + 拖拽」：按下未选中的模型即可直接拖走。
    #[gpui_kit::test]
    fn pressing_unselected_model_selects_and_drags_in_one_gesture(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::{point, test::TestWindowExt as _};
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());
        vcx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(vcx);
        if !panel.read_with(vcx, |p, _| p.gpu_available()) {
            return;
        }
        let bounds = panel.read_with(vcx, |p, _| p.bounds_cell.lock().unwrap().unwrap());
        let center = point(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height / 2.0,
        );
        // 初始没有任何选中，直接按住模型拖动。
        panel.read_with(vcx, |p, _| {
            assert_eq!(p.state.lock().unwrap().selected, None, "初始不应有选中");
        });
        let start = panel.read_with(vcx, |p, _| p.state.lock().unwrap().objects[0].position);
        vcx.update(|window, cx| {
            window.drag(center, point(center.x + px(50.0), center.y), cx);
            window.render_frame(cx);
        });
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert_eq!(state.selected, Some(0), "按下即选中");
            assert_ne!(state.objects[0].position, start, "同一手势内应已移动模型");
            assert!(
                (state.yaw - INITIAL_YAW).abs() < 1e-5,
                "直接拖模型不应转动相机：{}",
                state.yaw
            );
        });
    }

    /// 拖拽模型：抓取点必须始终跟在光标下，且不能带动相机。
    #[gpui_kit::test]
    fn dragging_model_keeps_grab_point_under_cursor(cx: &mut gpui_kit::TestAppContext) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::{PlatformInput, point, test::TestWindowExt as _};
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());
        vcx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(vcx);
        if !panel.read_with(vcx, |p, _| p.gpu_available()) {
            return;
        }
        let bounds = panel.read_with(vcx, |p, _| p.bounds_cell.lock().unwrap().unwrap());
        let center = point(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height / 2.0,
        );
        vcx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    button: MouseButton::Left,
                    position: center,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position: center,
                    ..Default::default()
                }),
                cx,
            );
            window.render_frame(cx);
        });
        let start = panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert_eq!(state.selected, Some(0), "先点选模型");
            state.objects[0].position
        });
        let target = point(center.x + px(60.0), center.y - px(30.0));
        vcx.update(|window, cx| {
            window.drag(center, target, cx);
            window.render_frame(cx);
        });
        panel.read_with(vcx, |p, _| {
            let mut state = p.state.lock().unwrap();
            assert_ne!(state.objects[0].position, start, "拖拽应改变模型位置");
            assert_eq!(state.selected, Some(0));
            assert!(
                (state.yaw - INITIAL_YAW).abs() < 1e-5,
                "拖模型不应转动相机：{}",
                state.yaw
            );
            // 抓取点跟手：在拖拽终点重新拾取，仍应命中同一个模型。
            let size = [f32::from(bounds.size.width), f32::from(bounds.size.height)];
            state.pick(
                [
                    f32::from(target.x - bounds.origin.x),
                    f32::from(target.y - bounds.origin.y),
                ],
                size,
            );
            assert_eq!(state.selected, Some(0), "模型应停在光标下");
        });
    }

    #[gpui_kit::test]
    fn viewport_controls_fit_narrow_and_wide_with_theme_roundtrip(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::{PlatformInput, point, size, test::TestWindowExt as _};
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());
        vcx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(vcx);
        for width in [960.0, 420.0, 280.0] {
            vcx.simulate_resize(size(px(width), px(800.0)));
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
                vcx.update(|window, cx| {
                    install_arc_theme(mode, Accent::Neutral, cx);
                    window.render_frame(cx);
                    let p = panel.read(cx);
                    if !p.gpu_available() {
                        return;
                    }
                    let bounds = p.bounds_cell.lock().unwrap().unwrap();
                    assert!(bounds.size.height > px(250.0), "窄屏画布不能被控制条挤没");
                    let buttons = p.control_bounds.lock().unwrap();
                    assert_eq!(buttons.len(), 14);
                    for (key, b) in buttons.iter() {
                        assert!(
                            b.origin.x >= px(0.0) && b.origin.x + b.size.width <= px(width + 1.0),
                            "按钮横向溢出 {key}: {b:?}"
                        );
                        assert!(
                            b.origin.y >= bounds.origin.y + bounds.size.height
                                && b.origin.y + b.size.height <= window.viewport_size().height,
                            "控制条裁剪 {key}: {b:?}"
                        );
                    }
                    drop(buttons);
                    let position = point(
                        bounds.origin.x + bounds.size.width / 2.0,
                        bounds.origin.y + bounds.size.height / 2.0,
                    );
                    window.dispatch_event(
                        PlatformInput::Scroll(ScrollEvent {
                            position,
                            delta: ScrollDelta::Pixels(point(px(0.0), px(20.0))),
                            ..Default::default()
                        }),
                        cx,
                    );
                    window.render_frame(cx);
                    assert!(panel.read(cx).state.lock().unwrap().distance > INITIAL_DISTANCE);
                });
                panel.update(vcx, |p, _| {
                    p.state.lock().unwrap().distance = INITIAL_DISTANCE
                });
            }
        }
    }

    #[gpui_kit::test]
    fn idle_frames_reuse_image_and_page_release_preserves_scene(cx: &mut gpui_kit::TestAppContext) {
        use arc_tokens::{Accent, ThemeMode, install_arc_theme};
        use gpui_kit::test::TestWindowExt as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());
        vcx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(vcx);
        if !panel.read_with(vcx, |p, _| p.gpu_available()) {
            return;
        }
        let generated = panel.read_with(vcx, |p, _| {
            p.state.lock().unwrap().frames.generated_frames()
        });
        for _ in 0..20 {
            vcx.update(|window, cx| window.render_frame(cx));
        }
        panel.read_with(vcx, |p, _| {
            assert_eq!(p.state.lock().unwrap().frames.generated_frames(), generated)
        });
        panel.update(vcx, |p, _| {
            let mut state = p.state.lock().unwrap();
            state.selected = Some(0);
            state.edit(Edit3d::Move(0, 0.2), 1.0);
        });
        vcx.update(|window, cx| story.update(cx, |s, cx| s.release_gpu(window, cx)));
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert!(state.viewport.is_none());
            assert!(!state.attempted);
            assert_eq!(state.selected, Some(0));
            assert!((state.objects[0].position[0] - 0.2).abs() < 1e-5);
        });
        vcx.update(|window, cx| window.render_frame(cx));
        wait_for_gpu!(vcx);
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert!(state.viewport.is_some());
            assert!(state.frames.generated_frames() > generated);
        });
    }

    #[test]
    fn edits_preserve_slab_ratio_and_reset_original_transform() {
        let mut state = ViewportState::new();
        state.selected = Some(2);
        for _ in 0..80 {
            state.edit(Edit3d::Scale(1.1), 1.0);
        }
        let scale = state.objects[2].scale;
        assert!((scale[0] / scale[1] - 3.6).abs() < 1e-4);
        assert!(scale.into_iter().all(|s| (0.1..=4.001).contains(&s)));
        state.edit(Edit3d::Move(1, 0.2), 1.0);
        state.edit(Edit3d::Rotate(0.2), 1.0);
        state.edit(Edit3d::Reset, 1.0);
        assert_eq!(state.objects[2].instance().model, build_scene()[2].model);
        let old_target = state.target;
        state.edit(Edit3d::Focus, 0.5);
        assert_ne!(state.target, old_target);
        assert_eq!(state.selected, Some(2));
    }

    #[gpui_kit::test]
    fn obj_scene_load_pick_edit_reset_and_restore(cx: &mut gpui_kit::TestAppContext) {
        use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
        use gpui_kit::test::TestWindowExt as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (story, vcx) = cx.add_window_view(|_, cx| Viewport3dStory::new(cx));
        let panel = story.read_with(vcx, |s, _| s.panel.clone());
        vcx.update(|window, cx| {
            window.render_frame(cx);
            window.click("viewport3d-model-toggle", cx);
            window.render_frame(cx);
        });
        panel.read_with(vcx, |p, _| {
            let mut state = p.state.lock().unwrap();
            assert!(state.model_scene);
            assert_eq!(state.meshes.len(), 2);
            assert_eq!(state.names, ["Pyramid", "Octahedron"]);
            let size = [640.0, 480.0];
            for target in 0..2 {
                let scene = state.scene(false);
                let position = (10..470)
                    .step_by(5)
                    .find_map(|y| {
                        (10..630).step_by(5).find_map(|x| {
                            scene
                                .pick(state.camera().screen_ray([x as f32, y as f32], size)?)
                                .filter(|h| h.instance_index == target)
                                .map(|_| [x as f32, y as f32])
                        })
                    })
                    .expect("实际模型须可拾取");
                state.pick(position, size);
                assert_eq!(state.selected, Some(target));
                state.edit(Edit3d::Move(0, 0.2), 4.0 / 3.0);
                state.edit(Edit3d::Rotate(0.3), 4.0 / 3.0);
                state.edit(Edit3d::Scale(1.1), 4.0 / 3.0);
                state.edit(Edit3d::Reset, 4.0 / 3.0);
                assert_eq!(
                    state.objects[target].instance().model,
                    state.originals[target].instance().model
                );
            }
        });
        vcx.update(|window, cx| {
            window.click("viewport3d-model-toggle", cx);
            window.render_frame(cx);
        });
        panel.read_with(vcx, |p, _| {
            let state = p.state.lock().unwrap();
            assert!(!state.model_scene);
            assert_eq!(state.objects.len(), 4);
            assert_eq!(state.selected, None);
        });
    }

    #[test]
    fn scene_is_deterministic_and_has_nonuniform_instance() {
        let a = build_scene();
        let b = build_scene();
        assert_eq!(a.len(), 4);
        assert_eq!(a[0].model, b[0].model);
        // 薄板实例确实非均匀缩放（三轴尺度不同）。
        let column_len = |col: usize| -> f32 {
            (a[2].model[col][0] * a[2].model[col][0]
                + a[2].model[col][1] * a[2].model[col][1]
                + a[2].model[col][2] * a[2].model[col][2])
                .sqrt()
        };
        assert!(
            (column_len(0) - 1.8).abs() < 1e-3,
            "scale_x {}",
            column_len(0)
        );
        assert!(
            (column_len(1) - 0.5).abs() < 1e-3,
            "scale_y {}",
            column_len(1)
        );
        assert!(
            (column_len(2) - 1.0).abs() < 1e-3,
            "scale_z {}",
            column_len(2)
        );
    }
}
