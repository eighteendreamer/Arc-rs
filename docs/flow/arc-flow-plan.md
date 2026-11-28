---
title: arc-flow 方案
---

# arc-flow：Arc-rs 的节点 / 工作流编辑器方案

融合 ferrum-flow 与 gpui-flow 的长处，基于 GPUI Kit 与 Arc 动效体系重写 · 2026-11-27

## 1. 结论

- **在 Arc-rs 中新增 `arc-flow-core`（纯数据，不依赖 gpui）与 `arc-flow`（GPUI 视图）两个 crate**，可选扩展 `arc-flow-sync`（多人协作）和 `arc-flow-exec`（运行高亮）。
- **架构取 ferrum-flow**：插件 + Interaction 状态机 + Command/GraphOp 撤销体系、类型化端口、嵌套节点、LOD、自动布局。这些决定了上限，难以后补。
- **手感和 API 取 gpui-flow**：链式 builder、三种边形（移植自 xyflow）、端口吸附反馈、捏合缩放、节点内输入框的焦点处理、简洁的 `FlowState` 查询方法。
- **两者都没有的，由 Arc-rs 补上**：Arc 动效（弹簧落位、连线绘入、出入场、视口过渡）、R-tree 空间索引、键盘导航与无障碍、token 化主题、gallery 对比。
- **不能直接作为依赖引入**：ferrum-flow 依赖 crates.io 的 `gpui 0.2.2`，gpui-flow 依赖 Zed git 版 gpui，而 Arc-rs 固定 `gpui-kit = "=0.11.0"`（底层为 `gpui-pre =0.3.14`）。同一应用只能有一份 gpui，因此只能**参考后在 gpui-pre 上重写**。
- 估算：核心 **约 60 人天**，加上协作与执行扩展约 **71 人天**。建议排在 Arc-rs 的 P1 样例之后、P3 浮层之后启动（依赖 context menu、toast、tooltip）。

## 2. 两个项目对比（读源码所得）

| 维度 | ferrum-flow（tu6ge） | gpui-flow（pacifio） | arc-flow 取舍 |
|---|---|---|---|
| 许可 | Apache-2.0 | MIT | 两者都允许参考与移植，见第 9 节 |
| 版本 / 活跃度 | alpha，最新提交 2026-06-05，约 2.4 万行 Rust，5 个 crate | 最新提交 2026-03-23，约 3,800 行，单 crate | — |
| gpui 依赖 | `gpui = "0.2.2"` | Zed git `gpui` + `gpui_macos` | 改为 gpui-kit 0.11 / gpui-pre 0.3.14 |
| 架构 | 插件（`Plugin`：setup / on_event / render / priority / render_layer）+ Interaction（Continue / End / Replace）+ Command | `FlowState`（模型）+ `FlowGraph`（视图控制器）单体 | **取 ferrum**，对外再包一层 gpui-flow 式的简洁 API |
| 撤销 | Command 模式 + `GraphOp`，有 execute / undo / to_ops 等价性测试（`command_interop`） | 整体快照栈，上限 100 条 | **取 ferrum**（可回放、可同步、内存小） |
| 端口 | `PortType`（Any/Bool/Int/Float/String/List/Map/Custom/Union）、`PortScope`（Local/Boundary）、带错误码的校验器 | `HandleDef` source/target + `is_connectable`，禁止自连与重复 | **取 ferrum 的类型系统** + gpui-flow 的吸附视觉反馈 |
| 嵌套 / 分组 | 有父子节点、reparent 防环、世界/局部坐标换算 | 无 | 取 ferrum |
| 边 | 仅三次贝塞尔；命中检测为每条边采样 20 段逐条扫描 | Bezier / Straight / SmoothStep（移植 xyflow `getSmoothStepPath`）、中点标签、箭头、逐边颜色与线宽 | **取 gpui-flow 的边形**，命中检测改为 R-tree |
| 视口 | 缩放、平移、fit all、缩放控件、视口框 | 滚动平移、Cmd+滚轮缩放、**捏合缩放**、以光标为中心缩放、`fit_view` / `set_center` | 合并 |
| 大图性能 | 视口裁剪、分层渲染、拖拽时降级、**LOD**（≥500 节点且缩放 ≤0.2 或节点 <12 px 时只画外壳） | 视口裁剪（100 px 余量），1000 节点压测示例 | 合并，并加空间索引 |
| 编辑能力 | 复制粘贴、右键菜单、对齐、吸附参考线、全选视口、删除、toast | 删除级联、全选、网格吸附 | 合并 |
| 布局 | 分层 DAG、力导向、孤立子图打包、布局管线 | 无 | 取 ferrum |
| 节点渲染 | `NodeRenderer` trait（render / port_render / port_offset） | 按类型注册闭包，默认卡片外观可关闭 | trait 为底，闭包为语法糖 |
| 节点内控件 | 未专门处理 | 焦点处理，可在节点内放 Input、Button（兼容 gpui-component） | **取 gpui-flow**，节点内直接用 arc-ui 组件 |
| 小地图 / 控件 | 有 | 有，点击小地图平移 | 用 arc-ui 重做 |
| 协作 | `sync_plugin`：yrs（Y.Doc）+ y-sync 协议 + 远程光标 awareness | 无 | 可选 crate |
| 执行 | `executor`（实验）：按步高亮当前执行节点 | 无 | 可选 crate，对接 DeepAgent 运行状态 |
| 测试 | `plugin_testing` 插件测试工具 | 示例为主 | 取 ferrum，并加 gallery 对比 |

## 3. 设计原则

1. **数据、交互、绘制三层分离**（ferrum）：`arc-flow-core` 不依赖 gpui，可在 CI 无窗口测试，也可被 DeepAgent 后端直接用来描述工作流。
2. **简单的事简单做**（gpui-flow）：十行代码出一个可用画布；进阶需求再写插件。
3. **每一次修改都是 `GraphOp`**：撤销、协作、持久化、回放共用一条路径。
4. **动效走 arc-motion，样式走 arc-tokens**：不写死时长、颜色、圆角。
5. **全部可降级**：reduced motion、LOD、拖拽降级、无动画回退。

## 4. 仓库结构（Arc-rs 内）

```text
Arc-rs/
├─ crates/
│  ├─ arc-tokens/            已规划
│  ├─ arc-motion/            已规划
│  ├─ arc-ui/                已规划（菜单、toast、tooltip、按钮等）
│  ├─ arc-flow-core/         新：图模型、端口类型、GraphOp、Command、历史、校验、算法、布局、序列化
│  ├─ arc-flow/              新：FlowCanvas 视图、插件、交互、边绘制、小地图、控件、主题
│  ├─ arc-flow-sync/         新·可选：yrs 协作（feature = "sync"）
│  └─ arc-flow-exec/         新·可选：执行状态订阅与高亮
├─ apps/arc-gallery/         增加 Flow 分区：基础、流水线、思维导图、嵌套、压测 5k、协作双窗
└─ vendor/                   ferrum-flow、gpui-flow 仅作参考，不进入构建
```

`arc-flow-core` 依赖：`serde`、`serde_json`、`slotmap`（节点/边存储，回应 ferrum 路线图中“arena + ID 引用”的目标）、`petgraph`（拓扑排序、环检测、可达性；ferrum 路线图中尚未完成）、`rstar`（空间索引）、`smallvec`。

## 5. 核心模型（arc-flow-core）

```rust
// 存储：SlotMap 保证 ID 稳定、局部性好
pub struct Graph {
    nodes: SlotMap<NodeKey, Node>,
    ports: SlotMap<PortKey, Port>,
    edges: SlotMap<EdgeKey, Edge>,
    order: Vec<NodeKey>,            // z 序
    children: SecondaryMap<NodeKey, SmallVec<[NodeKey; 4]>>,
    index: SpatialIndex,            // rstar，节点包围盒 + 边包围盒
}

pub struct Node { id: NodeId, kind: Arc<str>, pos: Vec2, size: Size2,   // 自有类型，不引入 gpui
                  parent: Option<NodeId>, inputs: SmallVec<[PortId;4]>,
                  outputs: SmallVec<[PortId;4]>, data: serde_json::Value,
                  status: NodeStatus /* Idle | Queued | Running | Done | Failed | Skipped */ }

pub enum PortType { Any, Bool, Int, Float, String, List(Box<PortType>),
                    Map(Box<PortType>, Box<PortType>), Custom(Arc<str>), Union(Vec<PortType>) }
pub enum PortScope { Local, Boundary }          // 来自 ferrum
pub enum Side { Left, Right, Top, Bottom }

pub struct Edge { id: EdgeId, from: PortId, to: PortId, shape: EdgeShape,
                  label: Option<Arc<str>>, marker_end: Marker, style: EdgeStyleRef,
                  state: EdgeState /* Idle | Active | Error */ }
pub enum EdgeShape { Bezier { curvature: f32 }, SmoothStep { radius: f32, offset: f32 },
                     Step, Straight }            // 来自 gpui-flow / xyflow

pub enum GraphOp { AddNode(..), RemoveNode(..), MoveNodes(..), ResizeNode(..), Reparent(..),
                   SetNodeData(..), AddEdge(..), RemoveEdge(..), SetEdge(..), Batch(Vec<GraphOp>) }

pub trait Command { fn ops(&self, g: &Graph) -> Vec<GraphOp>; fn label(&self) -> &str; }
```

- **历史**：存 `GraphOp` 与其逆操作，不存快照；拖拽期间合并为一条；默认上限 200 步；事务 API `graph.transaction(|tx| …)`。
- **校验器**：`ConnectionValidator` trait 返回带错误码的结果（类型不匹配、作用域不符、自连、重复、成环、自定义）。内置规则可组合；视图层把错误码映射成端口的红色提示和 tooltip 文案。
- **查询**（gpui-flow 风格）：`incomers`、`outgoers`、`connected_edges`、`topo_order`、`has_cycle`、`subgraph`、`nodes_in_rect`、`hit_edge(point, tol)`。
- **序列化**：serde JSON（版本号字段），并提供 JSON Canvas 导入导出。
- **兼容层**：`FlowNode::new(id, x, y).label(..).size(..).handles(..)` 与 `FlowEdge::new(..)` builder 转换为上面的模型，迁移成本低。

## 6. 视图与交互（arc-flow）

### 6.1 FlowCanvas 与插件

```rust
let canvas = cx.new(|cx| FlowCanvas::builder(graph, window, cx)
    .defaults()                           // 背景、视口、选择、拖拽、连线、删除、历史、剪贴板、快捷键
    .edge_shape(EdgeShape::SmoothStep { radius: 8.0, offset: 20.0 })
    .node_renderer("llm", LlmNode)        // trait
    .node("note", |node, cx| div().child(node.label()))   // 闭包糖
    .validate(TypeValidator::strict())
    .plugin(MinimapPlugin::default())
    .plugin(ControlsPlugin::default())
    .on_event(|e, window, cx| { /* Connected / Deleted / SelectionChanged / Moved ... */ })
    .build());
```

- 插件接口沿用 ferrum 的五个钩子，另加 `on_op(&GraphOp)`（供协作、持久化、执行插件监听）和 `paint(&mut PaintCx)`（直接画 path，不建元素）。
- **渲染层**（自底向上）：Background → EdgesCanvas（单个 `canvas()` 批量 `paint_path`）→ Nodes（元素，仅可见）→ EdgeLabels → Handles → Interaction（框选、连线草稿、吸附参考线）→ Overlay（小地图、控件、菜单）。
- **交互状态机**：Idle → Panning / DraggingNodes / BoxSelecting / Connecting / ResizingNode / ReconnectingEdge；每个状态是一个 `Interaction`，可 `Replace`。

### 6.2 输入与快捷键（Windows/Linux 用 Ctrl）

| 操作 | 行为 |
|---|---|
| 滚轮 / 触控板双指 | 平移 |
| Cmd + 滚轮、捏合 | 以光标为中心缩放（0.1–4.0） |
| 空格 + 拖拽、中键拖拽 | 平移 |
| 单击 / Cmd 单击 / Shift 拖拽 | 选择 / 追加 / 框选 |
| 拖拽端口 | 连线，进入半径 24 px 自动吸附，非法目标变红并显示原因 |
| 拖拽边端点 | 重新连接 |
| Delete / Backspace | 删除，级联删除相连的边 |
| Cmd+Z / Cmd+Shift+Z | 撤销 / 重做 |
| Cmd+C / V / D | 复制、粘贴（粘贴到光标处）、复制一份 |
| Cmd+A | 全选 |
| 方向键 / Shift+方向键 | 微移 1 / 10 格 |
| Tab / Shift+Tab | 在节点间移动焦点；Enter 进入节点内控件，Esc 退回画布 |
| F / Shift+1 | 适应选择 / 适应全部 |

节点内 arc-ui 控件获得焦点时，画布不抢占键盘（gpui-flow 的焦点处理）。

### 6.3 边

- 形状：Bezier、SmoothStep（圆角正交，xyflow 算法）、Step、Straight；逐边颜色、线宽、虚线、中点标签（自动避让）、终点箭头。
- 状态：Active 时虚线流动（运行中）；Error 时红色；悬停加粗并显示删除按钮。
- **命中检测**：先用 R-tree 按包围盒筛出候选，再对候选做线段距离判断。替代 ferrum 的全量逐边采样，O(E) 降为约 O(log E)。

### 6.4 大图性能

| 手段 | 来源 | 目标 |
|---|---|---|
| 视口裁剪（含余量） | 两者 | 只为可见节点建元素 |
| LOD 外壳模式 | ferrum | ≥500 节点且缩放 ≤0.2，或节点 <12 px 时只画外壳；更小时只画点 |
| 拖拽降级 | ferrum | 拖拽中边标签、阴影暂停 |
| 静态层缓存 | ferrum | 视口未变时复用可见节点集合 |
| 空间索引 | 新增 | 命中、框选、裁剪都走 R-tree |
| 边批量绘制 | 两者 | 一个 canvas，同色同宽边合并为一个 path |

**验收**：5,000 节点 / 8,000 边在 M 系列 Mac 与中端 Windows 上平移、缩放 ≥60 fps；1,000 节点 ≥120 fps；拖拽 200 个选中节点不掉帧。

## 7. Arc 动效（两者都没有，是 arc-flow 的差异化）

| 场景 | 动效 | arc-motion 原语 / token |
|---|---|---|
| 节点拖拽松手 | 弹簧落位到网格 | `spring` responsive 520/44，拖拽中 `with_travel(false)` |
| 节点新增 / 删除 | 缩放 0.96→1 + 透明度；删除时退场 | `Presence`，enter / exit 缓动，exit 0.18 s |
| 新建连线 | 线条从源端“绘入” | path 截断比例 0→1，standard 0.24 s |
| 连线吸附 | 目标端口放大 + 光晕脉冲 | spring snappy |
| 非法连接 | 端口轻微抖动 + 红色 | `Keyframes`，fast 0.16 s |
| 运行中边 | 虚线流动 | 每帧偏移，遵循 reduced motion |
| 执行高亮 | 节点边框呼吸 + 状态色渐变 | `Sequence` |
| fit view / 聚焦节点 | 视口平滑过渡 | spring smooth（0.40 s） |
| 自动布局 | 节点交错移动到新位置 | `Stagger` item 35 ms + spring gentle |
| 小地图、控件、菜单出现 | 沿用 arc-ui 浮层动效 | P3 已做 |

- 每个动画值用稳定通道 id，例如 `(node_id, "pos")`，避免重渲染丢失速度。
- **reduced motion**：位移改为瞬时，只保留 120 ms 透明度变化；流动虚线停止。
- 节点缩放依赖“元素变换”能力，这是 Arc-rs P0 待验证的缺口；若 gpui-pre 不支持对 div 缩放，改为只做透明度 + 2 px 位移。

## 8. 布局与执行扩展

- **自动布局**（取 ferrum，放在 core）：分层 DAG（Sugiyama，适合工作流）、力导向（适合关系图）、孤立子图打包、可串联的布局管线；全部在后台线程计算，结果以一个 `Batch` 操作提交，可撤销，并用 Stagger 动画过渡。
- **arc-flow-exec**：订阅外部事件流 `(NodeId, NodeStatus)`，驱动节点状态色、边的 Active 流动、耗时徽标；不内置执行器。DeepAgent 的 agent 运行时把计划 / 工具调用映射为节点即可。
- **arc-flow-sync**（可选）：参考 ferrum `sync_plugin`，Y.Doc 映射节点、端口、边与 z 序；远程操作通过 `GraphOp` 进入，不污染本地撤销栈；awareness 显示远程光标与选择。

## 9. 许可与署名

- gpui-flow 为 MIT：移植的函数（如 `get_smooth_step_path`，其本身移植自 xyflow，也是 MIT）保留原版权声明。
- ferrum-flow 为 Apache-2.0：移植的文件须保留其许可声明，并标注“已修改”；在 THIRD_PARTY_NOTICES 中列出。
- 建议 `arc-flow*` crate 采用 `MIT OR Apache-2.0` 双许可，与 Arc 的 MIT 和 ferrum 的 Apache-2.0 都兼容。
- 文件头示例：`Portions adapted from ferrum-flow (Apache-2.0) © tu6ge; gpui-flow (MIT) © pacifio; modified for Arc-rs.`
- 以上为工程实践建议，正式发布前请自行确认。

## 10. 阶段计划（人天，粗估）

| 阶段 | 内容 | 人天 | 验收 |
|---|---|---|---|
| F0 | 技术验证：gpui-pre 的 `PathBuilder`（描边、虚线、截断）、`canvas`、`on_pinch`、焦点；1,000 节点基准 | 4 | 能跑压测窗口，列出 API 差异表 |
| F1 | arc-flow-core：模型、SlotMap、端口类型、校验器、GraphOp、事务、历史、petgraph 查询、serde | 9 | 单元测试，含 op 回放等价性 |
| F2 | 画布：视口、平移缩放捏合、分层渲染、裁剪、节点渲染器、焦点 | 8 | gallery 基础示例 |
| F3 | 交互：选择、框选、拖拽、网格吸附、连线与吸附、重新连接、删除、剪贴板、快捷键 | 9 | 交互测试，快捷键表全部可用 |
| F4 | 边：四种形状、标签、箭头、状态、R-tree 命中 | 5 | 边形与 xyflow 截图对比 |
| F5 | 外围：小地图、控件、右键菜单、toast、对齐、吸附参考线（用 arc-ui） | 6 | 依赖 P3 浮层 |
| F6 | Arc 动效（第 7 节全部场景）+ reduced motion | 6 | 曲线对比 <5%，120 fps |
| F7 | 布局：分层 DAG、力导向、打包、管线 | 6 | 50 节点工作流自动排版 |
| F8 | LOD、静态层缓存、性能调优 | 4 | 达到第 6.4 节指标 |
| F9 | 无障碍（AccessKit 节点与边描述、键盘导航） | 3 | 读屏可遍历 |
| **小计** | | **60** | |
| F10 | 可选：arc-flow-exec | 3 | 模拟运行高亮 |
| F11 | 可选：arc-flow-sync（yrs） | 8 | 双窗口协作示例 |
| **合计** | | **71** | |

依赖关系：F0 → F1 → F2 → F3/F4 并行 → F5（需 Arc-rs P3）→ F6（需 arc-motion）→ F7/F8/F9。

## 11. 风险

| 风险 | 影响 | 对策 |
|---|---|---|
| gpui-pre 与两个参考项目的 gpui API 不同 | 移植工作量增加 | F0 先出 API 差异表；core 不依赖 gpui |
| 元素缩放能力未定（Arc-rs P0） | 节点出入场缩放、视口缩放下的节点内控件 | 视口缩放通过尺寸与字号换算实现（ferrum 的节点外壳即按缩放换算尺寸）；出入场降级为透明度 |
| 节点内放可交互控件 + 低缩放 | 文字过小、点击困难 | 缩放 <0.5 时控件只读，<0.2 走 LOD |
| 虚线 / path 截断不被支持 | 绘入与流动动画 | 自己把贝塞尔切分为折线段绘制 |
| ferrum-flow 仍是 alpha | 参考对象自身在变 | 只参考设计，不跟随其 API |
| 协作的一致性 | 冲突、撤销混乱 | 远程 op 不入本地撤销栈；op 等价性测试 |

## 12. DeepAgent 接入

1. **Agent 计划 / 运行图**：只读模式 + arc-flow-exec，实时显示计划步骤、工具调用、并行分支与失败重试。
2. **工作流编辑器**：可编辑模式，节点类型对应 DeepAgent 的 LLM 调用、工具、条件、循环、人工审批；端口类型对应参数类型，连线时即时校验。
3. **知识图谱视图**：力导向布局 + LOD，替代此前的 Sigma / Cosmos 网页演示。

## 13. 下一步

- 拿到 Arc-rs 仓库地址后，先做 F0（4 人天）：在 gallery 里跑出 1,000 节点压测窗口，并给出 gpui-pre API 差异表，再决定是否按本计划推进。

## 附录 A：参考源码位置

| 能力 | ferrum-flow | gpui-flow |
|---|---|---|
| 插件 trait | `crates/core/src/plugin.rs` | — |
| 撤销 | `crates/core/src/canvas/undo.rs`、`command_interop.rs` | `src/store.rs`（快照，上限 100） |
| 端口类型 / 校验 | `crates/core/src/graph/node.rs`、`plugins/port/validator.rs` | `src/types.rs` |
| 嵌套节点 | `crates/core/src/graph.rs`（reparent、防环） | — |
| 边 | `plugins/edge/mod.rs`（贝塞尔 + 采样命中） | `src/edges/{bezier,smooth_step,straight}.rs`、`mod.rs`（箭头、标签） |
| 连线交互 | `plugins/port/interaction.rs` | `src/graph.rs`（吸附与高亮） |
| LOD | `plugins/node/render_lod.rs` | — |
| 裁剪 | `plugins/node/mod.rs`（可见集合缓存） | `src/graph.rs`（可见节点索引） |
| 布局 | `plugins/layout/*` | — |
| 小地图 / 控件 | `plugins/minimap.rs`、`zoom_controls.rs` | `src/minimap.rs`、`src/controls.rs` |
| 协作 | `crates/sync_plugin` | — |
| 执行高亮 | `crates/executor/src/plugin.rs` | — |
| 压测 | — | `examples/stress.rs`（1,000 节点） |

源码版本：ferrum-flow `43b762c`（2026-06-05），gpui-flow `cfa5787`（2026-03-23）。
