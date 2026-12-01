---
title: knowledge-graph 方案
---

# KnowledgeGraph：Arc-rs 的 2D / 3D 知识图谱组件方案

内置组件 KnowledgeGraph（2D）与 KnowledgeGraph3D，经 `arc-gpui` 导出 · 风格与动效只走 `arc-tokens` / `arc-motion` · 2026-11-29

## 0. 可行性验证结论（G0 前置核验，已完成 2026-11-29）

证据明细见 `docs/graph/G0-API-CHECK.md`。结论：

1. **整体可行**。架构沿用 arc-flow 已验证的 `core（无 gpui）+ view（gpui）` 分层；三端后端确认：Linux (wgpu) / macOS (Metal) / Windows (Direct3D 11)（gpui-fast 0.1.19 `src/fast/layers/mod.rs:29-33`）。
2. **可复用 arc-flow 的已验证资产**（直接引依赖或照结构重写，见 §3）：`SpatialGrid` 裁剪与命中、`Viewport` 视口数学、`paint_edge_batch` 边批量绘制、`FlowMotion` 动效组织、a11y 描述模式、`bench_frame_times` 无窗口帧基准。
3. **2D 绘制 API 可用，性能目标尚未达成**：quad 批量（`window.paint_quad`）+ `PathBuilder` stroke/fill 批量已有实现，但不能据此保证 5,000 节点 / 10,000 边 ≤ 16 ms。2026-11-29 补查当前锁定的 gpui-pre 0.3.14：`PaintedPath::new` 每次调用 `path.bin(scale_factor)`；10,000 边 CPU 分箱约 26–30 ms，缓存世界坐标或原始 Path 不能免除该步骤。后续须验证可重用绘制结果或专用线段通道，不能把 Canvas 合并策略直接视为本后端的达标证据。
4. **3D 路线限定 CPU 投影**：**GPU 着色器探针结论为「不通」**——gpui-fast 0.1.19 的 `Primitive` 枚举封闭（`src/scene.rs:509-520`，仅 Quad/Path/Sprite/Surface/NativeView），无自定义 wgpu 绘制入口；`paint_surface` 仅 macOS/iOS 可用（`src/window.rs:5703`）。fork gpui 不在本组件线范围。**因此 3D 停在第 1 步（CPU 投影），原 G6 取消**，替代方向见 §5 的动态纹理探针（公开 API，可选）。
5. 跨平台截图回归环境（Xvfb + 软件 Vulkan）已在仓库内跑通，直接沿用。

## 1. 目标与验收

- 新增 `arc-graph-core`（无 gpui 依赖）与 `arc-graph`（GPUI 视图）两个 crate，经 `arc-gpui` re-export。
- **验收（2D）**：5,000 节点 / 10,000 边，平移缩放帧耗时 ≤ 16 ms；布局在后台线程跑，不卡 UI。
- **验收（3D）**：2,000 节点轨道旋转 ≤ 16 ms（CPU 投影 + 深度排序 + 雾效）。
- 风格与动效参数只取 `arc-tokens` / `arc-motion`，组件内禁止写死色值与弹簧魔法数。

## 2. crate 结构

| crate | 依赖 | 内容 |
|---|---|---|
| `arc-graph-core` | 无 gpui | 数据模型（节点 / 关系 / 类型 / 权重）、邻接索引、筛选与搜索、布局引擎、相机数学、JSON / CSV 导入 |
| `arc-graph` | arc-graph-core, arc-motion, arc-tokens, gpui-kit | 2D/3D 视图、交互、标签 LOD、动效、无障碍 |

注意：`arc-flow-core` 的 `Graph` 模型面向节点编辑器（端口 / 连接校验），不直接复用；复用的是 `geometry` 的 Rect/Vec2 数学、`spatial::SpatialGrid`、`viewport::Viewport`。KG 模型自带权重、类型体系与度数统计。

## 3. 复用清单（来自 arc-flow 已验证实现）

| 资产 | 位置 | 复用方式 |
|---|---|---|
| SpatialGrid（裁剪 / 命中） | `arc-flow-core/src/spatial.rs` | 泛型实现，直接依赖 arc-flow-core 或按需复制（二选一在 G1 定） |
| Viewport 视口数学 | `arc-flow-core/src/viewport.rs` | 2D 直接复用 |
| 边批量绘制 | `arc-flow/src/paint.rs` `paint_edge_batch` | 结构参考；KG 需按颜色/宽度分组合并路径 |
| 视口动画 | `arc-flow/src/canvas.rs` `animate_viewport` | 搜索定位「飞到节点」复用此模式 |
| LOD 外壳 / 点模式 | `arc-flow/src/canvas.rs` `rendered_lod` | 节点缩小转 quad 点阵 |
| Arc 动效组织 | `arc-flow/src/motion.rs` | 时长/缓动/弹簧全取 arc-tokens 的写法照搬 |
| 无障碍 | `arc-flow/src/a11y.rs`（F9） | 节点描述、Tab 切换、Alt+方向键走邻居 |
| 帧耗时基准 | `arc-flow/src/canvas.rs:3253` `bench_frame_times` | 无窗口基准沿用，进 CI 设阈值 |

## 4. 布局引擎（arc-graph-core）

- 力导向 + Barnes–Hut：2D 四叉树、3D 八叉树，O(n log n)。
- 固定随机种子，保证可复现（同种子同结果，单测覆盖）。
- 后台线程逐步迭代：每帧只拷贝坐标快照回 UI 线程；支持固定节点、增量加点、冷却停止。
- 布局线程 panic 不得带崩 UI（`std::panic::catch_unwind` + 错误状态上报），可取消、可重启。
- 对 Barnes–Hut 与暴力 O(n²) 做误差对比测试；导入解析做 fuzz，坏 JSON / CSV 不 panic。

## 5. 渲染

### 2D

- **节点**：按用户 2026-11-30 的外观要求，所有 LOD 均显示圆点，名称在圆点上方居中，不再使用包住文字的方形卡片。缩小时 quad 批量画圆点；详细级使用 div 圆点 + 独立上方标签，沿用交互中心、LOD 上限与主题令牌。
- **边**：同色同宽合并成一条路径；缩小时只画直线——直线进一步退化为细长 quad（两三角），比 path 更省。F8 实测路径是主要开销（8,000 边约 13 ms）。
- **纯平移复用（待验证）**：内容版本与相机版本分离，优先复用几何或栅格缓存。仅缓存世界坐标点集 / 原始 Path，仍会在 `paint_path` 中重新 CPU 分箱，不应称为完整的路径绘制复用。PhotoCraft 的常驻纹理 + 相机 uniform 可作架构参考，但当前 GPUI 无同等公开自定义绘制回调；需单独验证可行接入与图谱动态布局下的失效成本，不自动 fork 或替换 UI 框架。
- **GPU 快速绘制原型（已验证，2026-11-29）**：`crates/arc-graph-gpu`（wgpu 30 离屏原型）证实「实例化边/节点 + 相机 uniform 分离」路径成立——5,000 节点 / 10,000 边、1920×1200，CPU 提交耗时：相机平移 p50 0.17ms、相机缩放 p50 0.17ms、每帧全量重建 10,000 边实例 p50 0.31ms、内容全量重建 p50 0.31ms（RTX 4060 Laptop，Vulkan）。对照 arc-graph PathBuilder 基线（10,000 边 GPUI CPU 分箱 ~26-30ms、完整视图 52-65ms）低两个数量级，远优于 ≤16ms 目标。口径：CPU 提交（实例重建 + write_buffer + 编码 + submit），不含 GPU 执行与 present。像素验收（边/节点/选中描边/剔除断言）通过。
- **GPUI 集成路径（已落地，2026-11-29）**：gpui-pre 0.3.14 在 Windows/Linux 无跨平台自定义 wgpu 绘制回调（`paint_surface` 仅 Apple），公开上屏通道为 `Window::paint_image(Arc<RenderImage>)`。已实现 `GraphGpuSnapshot`（快照渲染器：离屏渲染 → readback → BGRA `Frame`，字节序与 GPUI 图片加载一致）与 gallery 知识图谱页的 GPU 快路径对照面板（`stories/graph_gpu.rs`，拖拽平移 + 滚轮光标锚缩放，实例缓冲仅构建一次）。集成路径端到端基准（`bench_gpui_snapshot_path`）：平移 avg 8.32ms、缩放 avg 8.31ms、内容全量重建 avg 8.23ms（含 GPU 光栅化等待 + readback + BGRA 转换，不含 `paint_image` 图集上传与窗口合成），仍低于 ≤16ms 目标。剩余：实机窗口 present 帧率测量；卡片/文本 LOD 仍走 GPUI 覆盖层（本面板未接）。
- **标签**：按度数和缩放分级显示，网格内碰撞剔除，同屏最多 200 个。按用户 2026-11-30 要求，实际拖拽平移或节点后隐藏所有 LOD 的文字，跳过标签候选筛选、文字测宽及元素构建；拖动中停住或回到起点仍保持隐藏，松开鼠标（含画布外）才恢复。仅按下未拖动不隐藏；框选与滚轮缩放保持原行为。

### 3D（CPU 投影，主线）

- 透视相机 + 轨道控制（yaw/pitch/distance）。
- 每帧：世界坐标 → 投影 → 深度排序 → quad / path 绘制；远处节点变小变淡（雾效，透明度按深度插值）。
- 边画直线段（视锥剔除 + 深度排序后逐段 quad）。
- 规模上限低于 GPU 方案，验收 2,000 节点在此路线内。

### 3D 动态纹理探针（可选，替代原 GPU 着色器探针）

- 原 GPU 着色器探针已核验**不通**（§0.4），取消。
- 可选降级探针：用 gpui 公开的动态纹理 / sprite 通道，把球体预渲染成带光照渐变的圆纹理，节点以 `PolychromeSprite` 批量绘制（本质仍是 quad，但免逐帧 path 构造）。G5 完成后按帧耗时决定是否做。

## 6. 交互与动效

- 平移 / 缩放（2D）；轨道 / 缩放 / 平移（3D）。
- 悬停高亮一度邻居、其余变淡；点选、框选、双击展开邻居。
- 搜索定位并飞到节点（视口过渡用弹簧，输入可打断——沿用 `animate_viewport` 模式）。
- 按类型筛选；固定 / 拖动节点。
- Arc 动效：节点出入场、高亮渐变、相机过渡用弹簧；reduced motion 时全部降为淡入（`cx.reduce_motion()`）。
- 无障碍：沿用 F9 做法——节点描述、Tab 切换、Alt+方向键走邻居。

## 7. 可靠性保障

1. 核心层无 gpui：单测覆盖布局收敛、确定性（同种子同结果）、导入容错（坏 JSON 不 panic）、大图不溢出。
2. 导入解析 fuzz；Barnes–Hut 与暴力 O(n²) 误差对比测试。
3. 窗口测试：gpui_kit test-support 覆盖交互（同 arc-flow）。
4. 帧耗时基准：`bench_frame_times` 无窗口基准，进 CI 设阈值（2D ≤ 16 ms / 3D ≤ 16 ms）。
5. 画面回归：Xvfb + 软件 Vulkan 截图对比（环境已跑通）。
6. 布局线程：panic 不带崩 UI，可取消、可重启。

## 8. 阶段计划（约 28 人天，G6 已取消并入 G5/G7）

| 阶段 | 内容 | 人天 |
|---|---|---|
| G0 | API 与软件渲染技术验证、数据模型设计 | 2 |
| G1 | arc-graph-core：模型、索引、导入、筛选搜索 | 3 |
| G2 | Barnes–Hut 力导向（2D/3D）+ 后台线程 | 4 |
| G3 | 2D 视图：渲染、LOD、标签、裁剪 | 5 |
| G4 | 2D 交互 + Arc 动效 | 4 |
| G5 | 3D 视图（CPU 投影）+ 轨道相机 | 5 |
| G6 | ~~GPU 着色器探针~~ **取消**（核验不通，见 §0）；可选动态纹理探针并入 G7 | 0 |
| G7 | 性能调优（含可选 sprite 探针）+ 基准进 CI | 3 |
| G8 | 无障碍、gallery 页、文档 | 2 |

依赖：G0 → G1 → G2 → G3 → G4；G5 依赖 G2。每阶段一个提交，按 AGENTS.md 约定交付。

## 9. 已知差异与风险

| 项 | 说明 | 对策 |
|---|---|---|
| 无自定义 wgpu 通道 | gpui-fast 0.1.19 Primitive 封闭 | 3D 限定 CPU 投影；fork gpui 不做 |
| 3D 规模上限 | CPU 投影下 2,000 节点为验收线 | 更大规模等 gpui-kit 升级后再评估 |
| arc-flow-core 依赖与否 | SpatialGrid/Viewport 引依赖 vs 复制 | G1 定：优先引依赖，避免第二套实现 |
| 布局线程与 UI 同步 | 快照拷贝频率 | 每帧一拷 + 版本号丢弃过期快照 |
