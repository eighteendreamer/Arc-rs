# P0 技术结论与降级记录（Transform / Blur / Renderer）

> 依据 `arc-rust-plan.md` §3.2、§3.4、§8 与 `AGENTS.md` §4，所有 P0 基建结论与统一降级策略集中记录于此。组件内禁止自行发明硬编码降级，必须通过 `arc-motion` 提供的原语完成。

## 1. 环境与锁版本核验

- Workspace edition: `2024`
- `gpui-kit`: 锁定 `=0.11.0`（上游默认后端 `gpui-pre = "=0.3.14"`，可选 `gpui-fast = "0.1.19"`）
- `rustfmt`: `max_width = 100`
- 上游对照源码：`Arc源码/arc-library/`（只读，含 `motion@13.4.0` / `motion-dom` / `motion-utils`）

## 2. Transform 方案结论（P0 #6）

### 查证事实（源码：`gpui-pre-0.3.14/src/scene.rs`、`gpui-fast-0.1.19/src/scene.rs`）

1. `Primitive::transformation()` 仅对 `MonochromeSprite`（图标/SVG/字形）与 `SubpixelSprite` 应用 `TransformationMatrix`；`Quad`、`Shadow`、`Underline`、`Path`、`PolychromeSprite` 均返回 `TransformationMatrix::unit()`。
2. `Quad` 结构体在 `gpui-pre` 与 `gpui-fast` 中均**无**变换矩阵字段，只接受轴对齐 `Bounds<ScaledPixels>` 与圆角 `Corners<ScaledPixels>`。
3. `Window::with_element_offset` 可在 prepaint 期对任意子树做精确亚像素平移，不触发重排。
4. `PathBuilder` 支持任意 2D 仿射变换（平移、缩放、旋转），可在 `canvas()` 中精确绘制任意旋转/缩放矢量图形。
5. 方案 §2 与 §8 要求严格锁定 `gpui-kit = "=0.11.0"` 以与 DeepAgent Studio 共享单一 GPUI 实例，因此不采用 fork GPUI 改着色器（路线 b）。

### 最终选型：**路线 (a) + (c) 混合方案（统一封装于 `arc_motion::transform`）**

| 变换类型 | 实现方式 | 误差 / 表现说明 |
|---|---|---|
| 平移 `translate(x, y)` | `TransformElement` 在 prepaint 阶段调用 `Window::with_element_offset`（或定位偏移） | 像素级精确，无布局抖动 |
| 图标 / SVG 缩放与旋转 | 原生 `TransformationMatrix`（SVG/Icon）与 `PathBuilder` 仿射变换（Canvas 矢量） | 精确 |
| 普通盒模型缩放 `scale_x / scale_y + origin(ox, oy)` | `arc_motion::transform::scale_bounds(bounds, sx, sy, origin)` 与 `scale_radii` 计算缩放后尺寸与锚点位移（如 Switch 按下伸长、ElasticSlider 轨道弹性拉伸、ToastStack 折叠卡片顶部锚点缩放） | 盒体几何与锚点精确，子文字在需要时按比例插值字号 |
| 混合文字容器旋转（如 ElasticSlider 气泡 ±11° 摆动） | 保留 `Transform2D::rotation_radians` 供曲线打点与矢量绘制；文本气泡在纯矢量底板可旋转，文字本体因 GPUI 字形精灵不支持整体分组旋转，降级为「枢轴位移 + 倾斜视觉提示」（记录于对应组件已知差异） | 已记录，不阻塞 `gpui-kit = "=0.11.0"` 锁定 |

## 3. Blur / Backdrop 方案结论（P0 #7）

### 查证事实（源码：`gpui-pre-0.3.14`、`gpui-fast-0.1.19`）

1. `Shadow::blur_radius` 仅用于元素阴影，不作用于元素内容。
2. `WindowBackgroundAppearance::Blurred` 仅对整个 OS 窗口背后做系统级毛玻璃，不支持元素级高斯模糊或区域 `backdrop-filter: blur(...)`。
3. `gpui-kit = "=0.11.0"` 未暴露自定义后处理着色器管线。

### 最终选型：**统一降级策略（封装于 `arc_motion::blur`）**

- **元素模糊（`blur.subtle = 2px`、`blur.soft = 4px`、`blur.text = 8px`）**：统一使用 `arc_motion::blur::BlurFallback::evaluate(blur_px, reduced_motion)`：
  - 将模糊半径映射为平滑透明度衰减（`0..=8px` → 透明度因子 `1.0..=0.0` 曲线叠加）与微小垂直位移（`<= 2px`，减弱动画下归零）。
- **背景模糊（`backdrop-filter: blur(...)`）**：统一使用 `arc_motion::blur::BackdropFallback::surface(base_surface, mode)`：
  - 提高浮层面板不透明度（Light `0.95` / Dark `0.93`），配合 1px `--border` 与 `--shadow-floating` 保持层次清晰。

## 4. 跨平台无头截图与曲线比对说明（P0 #3.3）

- **UI 交互、布局、焦点、无障碍与动画曲线采样**：全平台（Windows / macOS / Linux）通过 `#[gpui_kit::test]` + `arc_motion::trace` 完整运行，采样帧序列输出 JSON 供 `tools/arc-ref/compare.mjs` 与网页版 Arc 逐帧比对（曲线误差阈值 `< 5%`）。
- **离屏像素截图**：GPUI 0.3.14 的 `HeadlessAppContext::capture_screenshot` 仅在 macOS (Metal) 与 Linux (WGPU) 启用（见 `gpui-kit-0.11.0/tests/rendering.rs`）；Windows 平台下像素比对在 CI（macOS / Linux）或桌面窗口截图模式执行，本地测试明确报告平台限制，不伪造假渲染器。

## 5. 慢放（0.25x）时间缩放机制

- `arc-motion` 引入全局 `MotionClock`（默认 `time_scale = 1.0`，gallery 可切换 `0.25x` 慢放），基于 `cx.background_executor().now()` 累加缩放后的虚拟单调时间，使弹簧、缓动过渡、关键帧、退场、布局 FLIP 全部一致支持 0.25x 慢放，且在 `#[gpui_kit::test]` 测试调度器下完全确定性可测。
