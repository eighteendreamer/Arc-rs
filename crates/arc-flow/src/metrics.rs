//! 画布几何常量（本地设计；均为世界坐标 px，绘制时乘以 zoom）。颜色一律取自 `arc-tokens`。

/// 背景点阵间距。
pub const GRID_GAP: f32 = 20.0;
/// 点阵在屏幕上小于该间距时按 2 的幂合并，避免缩小时满屏噪点。
pub const GRID_MIN_SCREEN_GAP: f32 = 12.0;
/// 背景点半径（屏幕 px，不随缩放）。
pub const GRID_DOT_RADIUS: f32 = 1.0;

/// 边描边宽度与屏幕上的最小宽度。
pub const EDGE_WIDTH: f32 = 1.5;
pub const EDGE_MIN_SCREEN_WIDTH: f32 = 1.0;
/// 箭头长度与半宽。
pub const ARROW_LENGTH: f32 = 8.0;
pub const ARROW_HALF_WIDTH: f32 = 4.5;
/// 运行中边的虚线（F6 让它流动）。
pub const ACTIVE_DASH: [f32; 2] = [6.0, 5.0];

/// 端口圆半径与描边。
pub const PORT_RADIUS: f32 = 5.0;
pub const PORT_STROKE: f32 = 1.5;

/// 节点卡片内边距与状态点半径。
pub const NODE_PADDING: f32 = 14.0;
pub const STATUS_DOT: f32 = 8.0;

/// 视口外扩（世界 px），防止平移时边缘节点“闪现”。
pub const CULL_MARGIN: f32 = 64.0;
/// 适配视图的屏幕留白。
pub const FIT_PADDING: f32 = 48.0;

/// 滚轮缩放灵敏度：`factor = exp(-dy * WHEEL_ZOOM_SPEED)`。
pub const WHEEL_ZOOM_SPEED: f32 = 0.0025;
/// 键盘缩放步进。
pub const KEY_ZOOM_STEP: f32 = 1.2;
/// 行滚动转像素。
pub const LINE_HEIGHT: f32 = 20.0;

/// 端口命中半径与连线吸附半径（屏幕 px）。
pub const PORT_HIT_RADIUS: f32 = 10.0;
pub const CONNECT_SNAP_RADIUS: f32 = 28.0;
/// 指针移动超过该距离（屏幕 px）才算拖拽，避免点击时的微小抖动改动坐标。
pub const DRAG_THRESHOLD: f32 = 3.0;
/// 粘贴 / 复制副本的偏移（世界 px）。
pub const PASTE_OFFSET: f32 = 24.0;
/// 方向键微移步长；按住 Shift 为大步长。
pub const NUDGE_STEP: f32 = 1.0;
pub const NUDGE_STEP_LARGE: f32 = 10.0;
/// 框选填充的不透明度（颜色取 accent）。
pub const MARQUEE_FILL_ALPHA: f32 = 0.08;
/// 连线目标端口高亮时的放大倍数。
pub const PORT_TARGET_SCALE: f32 = 1.4;
/// 边命中容差（屏幕 px）：在细线两侧各留出可点击的余量。
pub const EDGE_HIT_RADIUS: f32 = 6.0;
/// 对齐参考线吸附容差（屏幕 px）。
pub const ALIGN_SNAP_RADIUS: f32 = 6.0;
/// 参考线线宽（屏幕 px）。
pub const GUIDE_WIDTH: f32 = 1.0;
/// 小地图框尺寸与距画布边缘的距离（屏幕 px）。
pub const MINIMAP_WIDTH: f32 = 200.0;
pub const MINIMAP_HEIGHT: f32 = 140.0;
pub const OVERLAY_MARGIN: f32 = 12.0;
/// 小地图内容四周的留白（世界 px）。
pub const MINIMAP_PADDING: f32 = 40.0;
/// 小地图中当前视口框的不透明度。
pub const MINIMAP_VIEW_FILL_ALPHA: f32 = 0.10;
/// 非法连接时目标端口的抖动幅度（屏幕 px）。本地设计，Arc 无对应值。
pub const SHAKE_AMPLITUDE: f32 = 3.0;
/// 运行中边虚线的流动速度（屏幕 px / 秒）。本地设计，Arc 无对应值。
pub const DASH_FLOW_SPEED: f32 = 22.0;
/// Running 节点边框呼吸周期（秒）。本地设计，Arc 无对应值。
pub const RUNNING_PULSE_PERIOD: f32 = 1.6;
/// 呼吸时边框不透明度的下限。
pub const RUNNING_PULSE_MIN_ALPHA: f32 = 0.35;
/// 吸附光晕的最大半径倍数（相对端口半径）与起始不透明度。
pub const TARGET_GLOW_SCALE: f32 = 2.4;
pub const TARGET_GLOW_ALPHA: f32 = 0.35;
/// LOD（F8，方案 6.4）：节点数达到该值且缩放不大于 `LOD_ZOOM` 时整体只画外壳。
pub const LOD_MIN_NODES: usize = 500;
pub const LOD_ZOOM: f32 = 0.2;
/// 节点在屏幕上矮于该高度时只画外壳；矮于 `LOD_DOT_PX` 时只画点。
pub const LOD_SHELL_PX: f32 = 12.0;
pub const LOD_DOT_PX: f32 = 4.0;
/// 点模式下每个节点的最小边长（屏幕 px）。
pub const LOD_DOT_MIN: f32 = 2.0;
