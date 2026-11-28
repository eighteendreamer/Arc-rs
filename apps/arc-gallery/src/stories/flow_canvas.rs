//! 本地设计（arc-flow，无 Arc registry 条目）：F2 画布演示与文档页。
//! 方案：`docs/flow/arc-flow-plan.md`。

use arc_flow::FlowCanvas;
use arc_flow::core::{
    DefaultValidator, EdgeShape, EdgeState, Graph, GraphOp, NodeStatus, Size2, Vec2,
};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const FLOW_DOC: ComponentDoc = ComponentDoc {
    id: "flow-canvas",
    stage: "F4",
    registry_id: "—（本地设计 / local design）",
    name: Bilingual::new("工作流画布 Flow canvas", "Flow canvas"),
    description: Bilingual::new(
        "节点 / 工作流编辑器画布：平移缩放、点选与框选、拖拽与网格吸附、从端口拖线连接（即时校验）、拖动已连输入端重新连接、删除、剪贴板与撤销。数据与几何来自 `arc-flow-core`。",
        "Node / workflow editor canvas: pan and zoom, click and marquee selection, drag with grid snap, port-to-port connect with live validation, reconnect by dragging an occupied input, delete, clipboard and undo. Data and geometry come from `arc-flow-core`.",
    ),
    preview_code: r#"let canvas = cx.new(|cx| {
    FlowCanvas::new("flow", graph, cx)
        .renderer("note", MyNoteRenderer)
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
pub fn stress_graph(cols: usize, rows: usize) -> Graph {
    let mut g = Graph::new();
    let sz = Size2::new(140.0, 56.0);
    let mut ports = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            let (_, i, o) = g.add_node_with(
                "task",
                Vec2::new(c as f32 * 220.0, r as f32 * 110.0),
                sz,
                1,
                1,
            );
            ports.push((i[0], o[0]));
        }
    }
    for r in 0..rows {
        for c in 0..cols.saturating_sub(1) {
            let from = ports[r * cols + c].1;
            let _ = g.connect(from, ports[r * cols + c + 1].0);
        }
    }
    g
}

pub struct FlowCanvasStory {
    canvas: Entity<FlowCanvas>,
    stress: bool,
}

impl FlowCanvasStory {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let canvas = cx.new(|cx| {
            FlowCanvas::new("story-flow-canvas", demo_graph(), cx)
                .validator(DefaultValidator::dag())
                .snap_to_grid(Some(10.0))
                .fit_on_mount()
        });
        Self {
            canvas,
            stress: false,
        }
    }

    fn toggle_stress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stress = !self.stress;
        let graph = if self.stress {
            stress_graph(40, 25)
        } else {
            demo_graph()
        };
        self.canvas = cx.new(|cx| {
            FlowCanvas::new("story-flow-canvas", graph, cx)
                .validator(DefaultValidator::dag())
                .snap_to_grid(Some(10.0))
                .fit_on_mount()
        });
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
        let canvas_zoom_in = self.canvas.clone();
        let canvas_zoom_out = self.canvas.clone();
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
                Button::new("story-flow-zoom-in")
                    .label("+")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .on_click(move |_, window, cx| {
                        canvas_zoom_in.update(cx, |c, cx| c.zoom_by(1.2, window, cx))
                    }),
            )
            .child(
                Button::new("story-flow-zoom-out")
                    .label("−")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .on_click(move |_, window, cx| {
                        canvas_zoom_out.update(cx, |c, cx| c.zoom_by(1.0 / 1.2, window, cx))
                    }),
            )
            .child(
                Button::new("story-flow-stress")
                    .label(if self.stress {
                        locale.text("返回示例工作流", "Back to demo workflow")
                    } else {
                        locale.text("压力测试 1,000 节点", "Stress test: 1,000 nodes")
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
                    .child(self.canvas.clone()),
            );
        ComponentDocPage::new(&FLOW_DOC, preview)
    }
}
