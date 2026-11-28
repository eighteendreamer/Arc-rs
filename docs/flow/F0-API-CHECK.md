# arc-flow F0：gpui-pre 0.3.14 API 核验

> 依据 `docs/flow/arc-flow-plan.md` F0。核验方式：直接读取 `~/.cargo/registry/src/*/gpui-pre-0.3.14/src` 与各平台 crate 源码（2026-11-27）。
> 结论只针对锁定的 `gpui-kit = "=0.11.0"` → `gpui-pre = "=0.3.14"`。

## 1. 结论表

| 能力 | 结论 | 证据 | 对 arc-flow 的影响 |
|---|---|---|---|
| 矢量描边 | ✅ 可用 | `path_builder.rs:126` `PathBuilder::stroke(width)`；`move_to` / `line_to` / `curve_to` / `cubic_bezier_to` / `arc_to` / `close` | 边直接用 `cubic_bezier_to`（贝塞尔）或 `line_to`（折线）绘制 |
| 虚线 | ✅ 可用 | `path_builder.rs:149` `dash_array(&[Pixels])`（MDN stroke-dasharray 语义，填充忽略） | 静态虚线直接支持 |
| 虚线偏移（流动虚线） | ❌ 无 `dash_offset` | `path_builder.rs` 无 offset / phase 字段 | `EdgeState::Active` 的流动效果改为：按 `arc-flow-core::EdgeGeometry::points` 自行切段（相位随时间推进），每段 `line_to`；与 `arc_motion::PolylinePath` 截断同一思路 |
| 路径仿射变换 | ✅ | `transform` / `translate` / `scale` | 视口缩放可在 path 层完成，但为保证描边宽度不随缩放变粗，边仍在屏幕坐标构建 |
| 绘制入口 | ✅ | `elements/canvas.rs:10` `canvas(prepaint, paint)`；`window.rs:5224` `paint_path(path, color)` | 背景网格、边、框选矩形、连线草稿都画在 canvas 中 |
| 窗口级指针捕获 | ✅ | `window.rs:5948` `on_mouse_event::<E>` | 拖拽节点 / 平移 / 框选 / 连线越出画布时不丢事件（与 COMPONENT-TEMPLATE §4 一致） |
| 子树偏移 | ✅ | `window.rs:4610` `with_element_offset` | 节点 DOM 层（文字、控件）随视口平移；缩放时节点元素按 zoom 计算尺寸与字号 |
| 捏合缩放 | ✅ 三平台 | `interactive.rs:592` `PinchEvent { position, delta, modifiers, phase }`，实现 `MouseEvent`，可经 `on_mouse_event::<PinchEvent>` 订阅；事件来源 macOS `events.rs`、Windows `direct_manipulation.rs`、Linux X11 / Wayland `client.rs` | 不需要自己从滚轮 + Ctrl 推断；滚轮 + Ctrl/⌘ 仍作为鼠标用户的缩放方式 |
| 节点内控件焦点 | ⏳ F2 验证 | 需要在真实窗口中确认节点内 `Input` 获得焦点时画布快捷键（Delete、⌘A）不被触发 | F2 用 `#[gpui_kit::test]` 覆盖 |
| 1,000 节点基准 | ⏳ F2 验证 | 需要视图层；当前沙箱可编译 gpui（Linux），但无显示器，帧率须在桌面或 CI 上测 | F2 / F8 |

## 2. 构建环境

- Linux 沙箱已能 `cargo check --workspace --all-targets` 通过 gpui-kit 0.11.0（首编约 18 分钟）。
- 现有工作区有一条既有警告：`crates/arc-ui/src/feedback/toast_stack.rs:1202` 未使用的 `AppContext` 导入（与本次改动无关，未修改）。

## 3. 与方案的差异（本地设计）

- **空间索引**：方案写 R-tree（rstar）。F1 先用均匀网格 `SpatialGrid`（无依赖、增量更新 O(覆盖格数)），理由写在 `crates/arc-flow-core/src/spatial.rs` 文件头；有暴力对照单测。
- **存储**：方案写 SlotMap。F1 用 `HashMap` + 稳定 `u64` ID + 显式绘制顺序：序列化、撤销回放与协作都要求 ID 与存储位置无关，SlotMap 的 generational key 不适合直接持久化。
- **petgraph**：未引入。拓扑序（Kahn）、成环检测与上下游查询共约 60 行，已在 `graph.rs` 内实现并单测。
- **许可证**：`arc-flow-core` 沿用工作区 MIT。gpui-flow 的边几何代码（MIT）带署名移植；ferrum-flow（Apache-2.0）只借鉴设计、未复制代码。两者都已登记在 `THIRD_PARTY_NOTICES.md`。
