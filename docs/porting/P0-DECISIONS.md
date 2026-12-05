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

## 5. 原生文字蒙版扩展（2026-12-05，OptionWheel 性能反馈后用户批准）

- 默认依赖树实际为 `gpui-pre = 0.3.14`，不是可选 `gpui-fast`。根 workspace 用 `[patch.crates-io]` 指向 `vendor/gpui-pre`，保留上游许可证；不修改用户 Cargo registry 缓存、不换后端、不改着色器结构。
- 仅扩展 `AlphaMask`、`AtlasKey::AlphaMask`、`TextSystem::rasterize_line_alpha`、`Window::paint_alpha_mask/drop_alpha_mask`、`paint_glyph_transformed`。原生平台字形转换为灰度覆盖，后台固定层级准备，前台直接上传 monochrome sprite，保留亚像素位置、旋转和着色。普通 glyph 绘制默认路径不变。
- `arc_motion::alpha_mask` 统一承载 0/1/2/4/8/16/32px 模糊层级；三次箱式卷积近似 Gaussian，层级间交叉淡入近似连续模糊。这不是实时 GPU 高斯卷积，也不是源 CSS filter 的像素等价实现。OptionWheel 不再使用 PNG/Base64/SVG 往返，字重按视觉距离混合，拖动直接跟手，松手仍走共享时钟收敛。
- 尚未准备好的文字使用同一平台字形旋转绘制，不再回退成直排；模糊在后台完成后补齐。颜色 emoji 仅取 alpha 的单色表现。DPI/字体/字号/内容变化使蒙版失效，配置失效和实体释放均清理 atlas。
- 该补丁是当前默认后端限定的公开 API 扩展；可选 gpui-fast 尚未接入。外部宿主必须复用同一 patch；仅发布 arc-ui/arc-motion 到 crates.io 不会携带 root patch，发布前需先上游化扩展或另行明确分发方案。
- Windows TestPlatform 的字形 raster_bounds 恒为零，headless 测试只能验证布局/生命周期和合成蒙版，真实字形仍须原生截图验证。帧耗时诊断不替代 10秒原生 120Hz 实测；完整 DoD 未因此自动通过。
- 2026-12-05 Windows dev 原生诊断（默认12选项/两字重）：全部固定层级冷准备1068.32ms；缓存后连续运动10秒、2170次render回调，间隔P50 4.496ms/P95 5.600ms/P99 6.561ms/max8.578ms，canvas CPU P95 0.044ms。原生静态截图确认字形/旋转/模糊；这些是CPU回调数据，不是GPU Present FPS或输入到显示延迟。首备期间旋转保留、模糊逐项补齐；真实手感和完整DoD待用户复核。

## 6. 慢放（0.25x）时间缩放机制

- `arc-motion` 引入全局 `MotionClock`（默认 `time_scale = 1.0`，gallery 可切换 `0.25x` 慢放），基于 `cx.background_executor().now()` 累加缩放后的虚拟单调时间，使弹簧、缓动过渡、关键帧、退场、布局 FLIP 全部一致支持 0.25x 慢放，且在 `#[gpui_kit::test]` 测试调度器下完全确定性可测。
