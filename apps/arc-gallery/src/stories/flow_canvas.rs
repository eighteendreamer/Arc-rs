//! 本地设计（arc-flow，无 Arc registry 条目）：画布演示与文档页（F2–F6, F8–F9）。
//! 方案：`docs/flow/arc-flow-plan.md`。

use arc_flow::FlowCanvas;
use arc_flow::core::{
    ConnectError, ConnectErrorCode, DefaultValidator, EdgeShape, EdgeState, Graph, GraphOp,
    NodeStatus, Size2, Vec2,
};
use arc_motion::motion_now;
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, ToastOptions, ToastPosition, ToastStack, ToastStackStore,
    ToastType,
};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const FLOW_DOC: ComponentDoc = ComponentDoc {
    id: "flow-canvas",
    stage: "F9",
    registry_id: "—（本地设计 / local design）",
    name: Bilingual::new("工作流画布 Flow canvas", "Flow canvas"),
    description: Bilingual::new(
        "节点 / 工作流编辑器画布：平移缩放、点选与框选、拖拽与网格吸附、从端口拖线连接（即时校验）、拖动已连输入端重新连接、删除、剪贴板与撤销、对齐参考线、小地图与控件栏，以及 Arc 动效（弹簧落位、进出场、连线绘入、运行中虚线流动、视口过渡，遵循 reduced motion）与 LOD 性能优化。键盘：Tab 切换节点，Alt+方向键沿连线移动，读屏可遍历全部节点。数据与几何来自 `arc-flow-core`。",
        "Node / workflow editor canvas: pan and zoom, click and marquee selection, drag with grid snap, port-to-port connect with live validation, reconnect by dragging an occupied input, delete, clipboard and undo, alignment guides, minimap and controls, plus Arc motion (spring settle, enter / exit, edge draw-in, flowing dashes on running edges, viewport transitions; honours reduced motion) and LOD performance optimisations. Keyboard: Tab moves between nodes, Alt+arrows follow edges; screen readers can traverse every node. Data and geometry come from `arc-flow-core`.",
    ),
    preview_code: r#"let canvas = cx.new(|cx| {
    FlowCanvas::new("flow", graph, cx)
        .renderer("note", MyNoteRenderer)
        .minimap(true)
        .controls(true)
        .fit_on_mount()
});"#,
    when_to_use: &[Bilingual::new(
        "展示或编辑 Agent 工作流、运行图、数据管线等有向图。",
        "Showing or editing agent workflows, run graphs and data pipelines.",
    )],
    when_not_to_use: &[Bilingual::new(
        "只有线性步骤时用时间线或步骤条；只读的大规模关系网络用图谱可视化。",
        "Use a timeline or stepper for linear steps; use a graph visualisation for large read-only networks.",
    )],
    usage_intro: Bilingual::new(
        "用 `arc_flow::core::Graph` 构建数据，交给 `FlowCanvas`；运行状态用 `update_graph` 修改，不进入撤销历史。",
        "Build an `arc_flow::core::Graph` and hand it to `FlowCanvas`; mutate run state via `update_graph` (kept out of undo history).",
    ),
    usage_code: r#"let mut g = Graph::new();
let (_, _, out) = g.add_node_with("llm", Vec2::new(0.0, 0.0), Size2::new(160.0, 64.0), 0, 1);
let (_, inp, _) = g.add_node_with("tool", Vec2::new(260.0, 0.0), Size2::new(160.0, 64.0), 1, 0);
g.connect(out[0], inp[0])?;
canvas.update(cx, |c, cx| c.update_graph(cx, |g| g.set_status(id, NodeStatus::Running)));"#,
    api_props: &[
        ApiPropDoc {
            name: ".minimap(bool) / .controls(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "右下角小地图（点击或拖动移动视口）；左下角控件栏（放大、缩小、适配、锁定编辑）。",
                "Bottom-right minimap (click or drag to move the view); bottom-left controls (zoom in, zoom out, fit, lock editing).",
            ),
        },
        ApiPropDoc {
            name: ".align_guides(bool)",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "拖动节点时与其他节点的边线、中线对齐（6 px 内吸附）并画参考线。",
                "Snaps dragged nodes to other nodes' edges and centres (within 6 px) and draws guides.",
            ),
        },
        ApiPropDoc {
            name: ".on_context_menu(|target, pos, window, cx| ..)",
            ty: "ContextTarget",
            default: "—",
            description: Bilingual::new(
                "右键回调，目标为 Pane / Node / Edge；菜单本身待 P3 context-menu 提供。",
                "Right-click callback with a Pane / Node / Edge target; the menu itself comes with P3 context-menu.",
            ),
        },
        ApiPropDoc {
            name: "FlowCanvas::new(id, graph, cx)",
            ty: "SharedString, Graph",
            default: "—",
            description: Bilingual::new("创建画布实体。", "Creates the canvas entity."),
        },
        ApiPropDoc {
            name: ".renderer(kind, impl NodeRenderer)",
            ty: "Arc<str>",
            default: "DefaultNodeRenderer",
            description: Bilingual::new(
                "按 `Node::kind` 注册自定义节点内容，可放任意 GPUI 控件。",
                "Registers custom node content by `Node::kind`; any GPUI element works.",
            ),
        },
        ApiPropDoc {
            name: ".fit_on_mount() / .initial_viewport(..)",
            ty: "Viewport",
            default: "zoom 1, offset 0",
            description: Bilingual::new("初始视口。", "Initial viewport."),
        },
        ApiPropDoc {
            name: ".on_viewport_change(..)",
            ty: "Fn(&Viewport, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "视口变化回调（小地图同步用）。",
                "Viewport callback (for minimap sync).",
            ),
        },
        ApiPropDoc {
            name: ".validator(..) / .snap_to_grid(..) / .new_edge_shape(..)",
            ty: "impl ConnectionValidator, Option<f32>, EdgeShape",
            default: "DefaultValidator, None, Bezier 0.25",
            description: Bilingual::new(
                "连线校验（`DefaultValidator::dag()` 禁止成环）、拖拽吸附网格、新连线形状。",
                "Connection rules (`DefaultValidator::dag()` forbids cycles), drag snap grid, new-edge shape.",
            ),
        },
        ApiPropDoc {
            name: ".on_connect_error(..) / commit / undo / redo / select",
            ty: "methods",
            default: "—",
            description: Bilingual::new(
                "连线被拒回调；可撤销操作与选择的编程接口。节点内控件用 `stop_propagation` 阻止拖拽。",
                "Rejected-connection callback; programmatic undoable ops and selection. Stop propagation on in-node controls to opt out of dragging.",
            ),
        },
        ApiPropDoc {
            name: "fit_view / zoom_by / set_viewport",
            ty: "methods",
            default: "—",
            description: Bilingual::new("编程式控制视口。", "Programmatic viewport control."),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Shift + 拖拽空白",
            action: Bilingual::new(
                "框选（叠加到当前选择）",
                "Marquee select (adds to selection)",
            ),
        },
        KeyBindingDoc {
            key: "Shift / Ctrl·⌘ + 点击",
            action: Bilingual::new("切换节点选中", "Toggle node selection"),
        },
        KeyBindingDoc {
            key: "Delete / Backspace",
            action: Bilingual::new(
                "删除选中的节点（连同其连线）与选中的连线",
                "Delete selected nodes (with their edges) and selected edges",
            ),
        },
        KeyBindingDoc {
            key: "点击连线 / Click edge",
            action: Bilingual::new(
                "选中连线；拖动其源端把手改接源端口",
                "Select an edge; drag its source handle to re-route the source",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl·⌘ + Z / Shift+Z / Y",
            action: Bilingual::new("撤销 / 重做", "Undo / redo"),
        },
        KeyBindingDoc {
            key: "Ctrl·⌘ + C / X / V / D",
            action: Bilingual::new(
                "复制 / 剪切 / 粘贴 / 复制副本",
                "Copy / cut / paste / duplicate",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl·⌘ + A",
            action: Bilingual::new("全选", "Select all"),
        },
        KeyBindingDoc {
            key: "方向键（+Shift）",
            action: Bilingual::new(
                "微移 1 px（10 px），连续微移合并为一步撤销",
                "Nudge 1 px (10 px); consecutive nudges undo as one",
            ),
        },
        KeyBindingDoc {
            key: "Esc",
            action: Bilingual::new("取消拖拽 / 清空选择", "Cancel drag / clear selection"),
        },
        KeyBindingDoc {
            key: "Ctrl·⌘ + = / - / 0",
            action: Bilingual::new("放大 / 缩小 / 100%", "Zoom in / out / 100%"),
        },
        KeyBindingDoc {
            key: "Shift + 1",
            action: Bilingual::new("适配全部节点", "Fit all nodes"),
        },
    ],
    accessibility: &[Bilingual::new(
        "画布为 `Role::Application`，节点为 `Role::Group` 并以标题作为可读名称；键盘导航节点在 F9 完成。",
        "Canvas is `Role::Application`; nodes are `Role::Group` labelled by title. Keyboard node navigation lands in F9.",
    )],
    motion: &[Bilingual::new(
        "F2 视口变化为即时响应；运行中边先显示静态虚线，流动虚线与入场动效在 F6 通过 `arc-motion` 实现。",
        "Viewport changes are immediate in F2; active edges show a static dash, with flowing dash and entrance motion arriving in F6 via `arc-motion`.",
    )],
    responsive: &[Bilingual::new(
        "画布填满父容器，尺寸变化后按新尺寸裁剪；捏合缩放在 macOS / Windows / Linux 均可用。",
        "Fills its parent and re-culls on resize; pinch zoom works on macOS, Windows and Linux.",
    )],
    performance: &[Bilingual::new(
        "空间网格只返回可见节点，边几何按图修订号缓存，平移缩放不重算几何。点阵在缩小时按 2 的幂合并。",
        "A spatial grid returns only visible nodes; edge geometry is cached per graph revision so pan/zoom never recomputes it. Grid dots merge by powers of two when zoomed out.",
    )],
    ai_notes: &[Bilingual::new(
        "设计参考 ferrum-flow（Apache-2.0）与 gpui-flow（MIT），见 THIRD_PARTY_NOTICES；勿在组件里写死颜色，状态色走 `NodeRenderCtx::status_color`。",
        "Design references ferrum-flow (Apache-2.0) and gpui-flow (MIT), see THIRD_PARTY_NOTICES; never hard-code colours — use `NodeRenderCtx::status_color`.",
    )],
};

/// DeepAgent 风格的示例工作流。
pub fn demo_graph() -> Graph {
    let mut g = Graph::new();
    let sz = Size2::new(168.0, 64.0);
    let node = |g: &mut Graph, label: &str, x: f32, y: f32, i: usize, o: usize, st: NodeStatus| {
        let (id, ins, outs) = g.add_node_with("task", Vec2::new(x, y), sz, i, o);
        g.apply(GraphOp::SetNodeLabel {
            id,
            label: label.into(),
        })
        .expect("label");
        g.set_status(id, st);
        (ins, outs)
    };
    let (_, input) = node(&mut g, "User input", 0.0, 140.0, 0, 1, NodeStatus::Done);
    let (plan_in, plan_out) = node(
        &mut g,
        "Planner · deepseek",
        250.0,
        140.0,
        1,
        2,
        NodeStatus::Done,
    );
    let (tool_in, tool_out) = node(
        &mut g,
        "Tool · shell",
        520.0,
        30.0,
        1,
        1,
        NodeStatus::Running,
    );
    let (rag_in, rag_out) = node(
        &mut g,
        "Retrieve docs",
        520.0,
        250.0,
        1,
        1,
        NodeStatus::Failed,
    );
    let (sum_in, sum_out) = node(&mut g, "Summarise", 790.0, 140.0, 2, 1, NodeStatus::Queued);
    let (out_in, _) = node(&mut g, "Answer", 1060.0, 140.0, 1, 0, NodeStatus::Idle);
    let link = |g: &mut Graph, a, b, shape, label: Option<&str>, state| {
        let e = g.connect(a, b).expect("connect");
        let mut edge = g.edge(e).expect("edge").clone();
        edge.shape = shape;
        edge.label = label.map(Into::into);
        edge.state = state;
        g.apply(GraphOp::SetEdge { edge }).expect("edge props");
    };
    let bezier = EdgeShape::Bezier { curvature: 0.25 };
    let smooth = EdgeShape::SmoothStep {
        radius: 10.0,
        offset: 20.0,
    };
    link(&mut g, input[0], plan_in[0], bezier, None, EdgeState::Idle);
    link(
        &mut g,
        plan_out[0],
        tool_in[0],
        smooth,
        Some("run"),
        EdgeState::Active,
    );
    link(
        &mut g,
        plan_out[1],
        rag_in[0],
        smooth,
        Some("search"),
        EdgeState::Error,
    );
    link(
        &mut g,
        tool_out[0],
        sum_in[0],
        bezier,
        None,
        EdgeState::Idle,
    );
    link(
        &mut g,
        rag_out[0],
        sum_in[1],
        EdgeShape::Step { offset: 20.0 },
        None,
        EdgeState::Idle,
    );
    link(
        &mut g,
        sum_out[0],
        out_in[0],
        EdgeShape::Straight,
        None,
        EdgeState::Idle,
    );
    g
}

/// 压力测试图：`cols × rows` 网格，每个节点连向右侧与右下。
/// 压力测试网格：先连横向，再按行连纵向，直到边数达到 `edges`。
pub fn stress_graph(cols: usize, rows: usize, edges: usize) -> Graph {
    let mut g = Graph::new();
    let sz = Size2::new(140.0, 56.0);
    let mut ports = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            let (_, i, o) = g.add_node_with(
                "task",
                Vec2::new(c as f32 * 220.0, r as f32 * 110.0),
                sz,
                2,
                2,
            );
            ports.push((i, o));
        }
    }
    let mut n = 0;
    'h: for r in 0..rows {
        for c in 0..cols.saturating_sub(1) {
            if n == edges {
                break 'h;
            }
            let _ = g.connect(ports[r * cols + c].1[0], ports[r * cols + c + 1].0[0]);
            n += 1;
        }
    }
    'v: for r in 0..rows.saturating_sub(1) {
        for c in 0..cols {
            if n == edges {
                break 'v;
            }
            let _ = g.connect(ports[r * cols + c].1[1], ports[(r + 1) * cols + c].0[1]);
            n += 1;
        }
    }
    g
}

/// 连线被拒绝时的提示文案。
fn connect_error_text(err: &ConnectError) -> (&'static str, &'static str) {
    match err.code {
        ConnectErrorCode::WouldCreateCycle => ("会形成环", "Would create a cycle"),
        ConnectErrorCode::PortFull => ("目标端口已占用", "Target port is full"),
        ConnectErrorCode::TypeMismatch => ("端口类型不匹配", "Port types do not match"),
        ConnectErrorCode::AlreadyConnected => ("已经连接过", "Already connected"),
        ConnectErrorCode::SameNode => ("不能连到自身", "Cannot connect a node to itself"),
        ConnectErrorCode::DirectionMismatch => (
            "需要一个输出端和一个输入端",
            "Needs one output and one input",
        ),
        _ => ("无法连接", "Cannot connect"),
    }
}

fn make_canvas(
    graph: Graph,
    toasts: Entity<ToastStackStore>,
    cx: &mut Context<FlowCanvasStory>,
) -> Entity<FlowCanvas> {
    cx.new(|cx| {
        FlowCanvas::new("story-flow-canvas", graph, cx)
            .validator(DefaultValidator::dag())
            .snap_to_grid(Some(10.0))
            .minimap(true)
            .controls(true)
            .fit_on_mount()
            .on_connect_error(move |err, _, cx| {
                let (zh, en) = connect_error_text(err);
                let title = cx.arc_locale().text(zh, en);
                let now = motion_now(cx);
                toasts.update(cx, |s, cx| {
                    s.toast(ToastOptions::new(title).kind(ToastType::Warning), now);
                    cx.notify();
                });
            })
    })
}

pub struct FlowCanvasStory {
    canvas: Entity<FlowCanvas>,
    toasts: Entity<ToastStackStore>,
    /// 0 示例工作流，1 为 1,000 节点，2 为 5,000 节点 / 8,000 边。
    stress: u8,
}

impl FlowCanvasStory {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let toasts = cx.new(|_| ToastStackStore::default());
        let canvas = make_canvas(demo_graph(), toasts.clone(), cx);
        Self {
            canvas,
            toasts,
            stress: 0,
        }
    }

    fn toggle_stress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stress = (self.stress + 1) % 3;
        let graph = match self.stress {
            1 => stress_graph(40, 25, 975),
            2 => stress_graph(100, 50, 8000),
            _ => demo_graph(),
        };
        self.canvas = make_canvas(graph, self.toasts.clone(), cx);
        let _ = window;
        cx.notify();
    }
}

impl Render for FlowCanvasStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let (nodes, edges) = self.canvas.read(cx).rendered_counts();
        let total = self.canvas.read(cx).graph().node_count();
        let zoom = self.canvas.read(cx).viewport().zoom;
        let canvas = self.canvas.clone();
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2)
            .child(
                Button::new("story-flow-fit")
                    .label(locale.text("适配视图", "Fit view"))
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .on_click(move |_, window, cx| {
                        canvas.update(cx, |c, cx| c.fit_view(window, cx))
                    }),
            )
            .child(
                Button::new("story-flow-stress")
                    .label(match self.stress {
                        0 => locale.text("压力测试 1,000 节点", "Stress test: 1,000 nodes"),
                        1 => locale.text(
                            "压力测试 5,000 节点 / 8,000 边",
                            "Stress test: 5,000 nodes / 8,000 edges",
                        ),
                        _ => locale.text("返回示例工作流", "Back to demo workflow"),
                    })
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_stress(window, cx))),
            )
            .child(
                div()
                    .pl(Spacing::S2)
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{:.0}% · {} / {} {} · {} {}",
                        zoom * 100.0,
                        nodes,
                        total,
                        locale.text("节点已渲染", "nodes drawn"),
                        edges,
                        locale.text("条边", "edges")
                    )),
            );
        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(toolbar)
            .child(
                div()
                    .h(px(480.0))
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .overflow_hidden()
                    .relative()
                    .child(self.canvas.clone())
                    .child(
                        ToastStack::new("story-flow-toasts", self.toasts.clone())
                            .contained(true)
                            .position(ToastPosition::BottomCenter)
                            .visible_toasts(3),
                    ),
            );
        ComponentDocPage::new(&FLOW_DOC, preview)
    }
}
