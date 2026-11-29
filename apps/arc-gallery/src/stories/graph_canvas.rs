//! 本地设计（arc-graph，无 Arc registry 条目）：知识图谱画布演示与文档页（G3）。
//! 方案：`docs/graph/knowledge-graph-plan.md`。

use arc_graph::{Graph2D, KnowledgeGraph, NodeId};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::Button;
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px,
};

use crate::doc_page::{Bilingual, ComponentDoc, ComponentDocPage};

const GRAPH_DOC: ComponentDoc = ComponentDoc {
    id: "graph-canvas",
    stage: "G3",
    registry_id: "—（本地设计 / local design）",
    name: Bilingual::new("知识图谱 Knowledge graph", "Knowledge graph"),
    description: Bilingual::new(
        "2D 知识图谱画布：Barnes–Hut 力导向布局在进程内后台线程迭代（无任何后端服务），UI 每帧只取最新坐标快照；LOD 三级渲染（缩放很小画 quad 点、中等画外壳、放大渲染卡片与文字）；浮动标签按度数优先 + 屏幕网格碰撞剔除，同屏最多 200 个；视口空间索引裁剪；滚轮平移、Ctrl/⌘+滚轮以光标为锚缩放、捏合与背景拖拽平移。布局固定随机种子、可复现，线程 panic 不带崩界面。",
        "2D knowledge-graph canvas: Barnes–Hut force layout iterates in an in-process background thread (no backend service) while the UI only polls the latest coordinate snapshot each frame; three LOD levels (quads when zoomed far out, shells in between, text cards when zoomed in); floating labels ranked by degree with screen-grid collision culling capped at 200; viewport spatial-index culling; wheel pan, Ctrl/⌘+wheel zoom about the cursor, pinch and background-drag pan. The layout is seed-deterministic and a layout-thread panic never takes the UI down.",
    ),
    preview_code: r#"let canvas = cx.new(|cx| {
    Graph2D::new("graph", knowledge_graph, cx)
        .fit_on_mount()
        .aria_label("知识图谱")
});"#,
    when_to_use: &[Bilingual::new(
        "展示大规模关系网络：知识图谱、人物关系、概念关联、依赖网络。",
        "Showing large relationship networks: knowledge graphs, people graphs, concept links, dependency networks.",
    )],
    when_not_to_use: &[Bilingual::new(
        "需要编辑节点 / 连线的工作流用工作流画布；层级数据用树视图。",
        "Use the flow canvas for editable node graphs; use a tree view for hierarchical data.",
    )],
    usage_intro: Bilingual::new(
        "用 `arc_graph_core::KnowledgeGraph` 建模（节点 / 类型 / 权重），交给 `Graph2D`：布局在后台线程自动跑，交互期可发 `LayoutCommand`（重建 / 增量加点 / 固定节点）。已有坐标用 `new_static` 跳过布局。",
        "Model data with `arc_graph_core::KnowledgeGraph` (nodes / kinds / weights) and hand it to `Graph2D`: the layout runs on a background thread and interactions issue `LayoutCommand` (rebuild / incremental / pin). Use `new_static` when positions are already known.",
    ),
    usage_code: r#"let mut g = KnowledgeGraph::new();
let person = g.add_kind("人物");
let a = g.add_node("张三", Some(person));
let b = g.add_node("李四", Some(person));
g.add_edge(a, b, 1.0, Some("同事".into()))?;
// 固定节点：worker.send(LayoutCommand::SetPinned(a, true));"#,
    api_props: &[
        ApiPropDoc {
            name: ".fit_on_mount()",
            ty: "builder",
            default: "false",
            description: Bilingual::new(
                "首个布局快照到达后自动适配视图（包含全部节点）。",
                "Fits the view to all nodes once the first layout snapshot arrives.",
            ),
        },
        ApiPropDoc {
            name: ".aria_label(text)",
            ty: "SharedString",
            default: "\"Knowledge graph\"",
            description: Bilingual::new(
                "画布无障碍名称（Application 角色）。",
                "Accessible name of the canvas (Application role).",
            ),
        },
        ApiPropDoc {
            name: "Graph2D::new_static(..)",
            ty: "constructor",
            default: "—",
            description: Bilingual::new(
                "用已有坐标创建（NodeId 升序对齐），跳过后台布局；适合离线布局结果。",
                "Create with pre-computed positions (aligned with ascending NodeId), skipping the layout thread; ideal for offline layout results.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Ctrl/⌘ + 滚轮 / 滚轮 / 拖拽背景",
        action: Bilingual::new(
            "以光标为锚缩放 / 平移 / 平移画布。",
            "Zoom about the cursor / pan / pan the canvas.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "画布为 Application 角色，名称可配；节点卡片可达（G8 补全键盘导航）。",
        "Canvas is an Application role with a configurable name; node cards are discoverable (keyboard navigation lands in G8).",
    )],
    motion: &[Bilingual::new(
        "布局逐帧收敛本身就是动效；G4 再加出入场 / 高亮 / 相机弹簧。",
        "Per-frame layout convergence is the motion; enter / exit, highlight and camera springs land in G4.",
    )],
    responsive: &[Bilingual::new(
        "画布随容器尺寸自适应，视口数学与窗口尺寸解耦。",
        "Canvas adapts to its container; viewport math is independent of window size.",
    )],
    performance: &[Bilingual::new(
        "验收：5,000 节点 / 10,000 边平移缩放 ≤ 16 ms/帧（G7 进 CI）；布局后台线程 4.56 ms/步（release 基准）。",
        "Target: pan / zoom within 16 ms per frame at 5,000 nodes / 10,000 edges (CI in G7); layout background thread at 4.56 ms per step (release bench).",
    )],
    ai_notes: &[Bilingual::new(
        "纯 UI 展示组件：布局在进程内后台线程，无后端服务；坐标快照与 GraphPayload.node_ids 槽位对齐。",
        "Pure UI display component: layout runs in an in-process background thread with no backend service; snapshots align with GraphPayload.node_ids slots.",
    )],
};

use crate::doc_page::{ApiPropDoc, KeyBindingDoc};

fn demo_graph() -> KnowledgeGraph {
    let mut g = KnowledgeGraph::new();
    let person = g.add_kind("人物");
    let org = g.add_kind("机构");
    let concept = g.add_kind("概念");
    let people = ["张三", "李四", "王五", "赵六", "孙七", "周八"];
    let ids: Vec<_> = people
        .iter()
        .map(|n| g.add_node(*n, Some(person)))
        .collect();
    let orgs = ["Arc 研究所", "GPUI 社区", "Rust 基金会"];
    let oids: Vec<_> = orgs.iter().map(|n| g.add_node(*n, Some(org))).collect();
    let concepts = ["力导向布局", "Barnes–Hut", "知识图谱", "GPUI", "LOD"];
    let cids: Vec<_> = concepts
        .iter()
        .map(|n| g.add_node(*n, Some(concept)))
        .collect();
    // 人物同事关系。
    for w in ids.windows(2) {
        g.add_edge(w[0], w[1], 1.0, Some("同事".into())).unwrap();
    }
    g.add_edge(ids[0], ids[3], 1.0, None).unwrap();
    // 任职。
    g.add_edge(ids[0], oids[0], 1.0, Some("任职".into()))
        .unwrap();
    g.add_edge(ids[1], oids[0], 1.0, Some("任职".into()))
        .unwrap();
    g.add_edge(ids[2], oids[1], 1.0, Some("任职".into()))
        .unwrap();
    g.add_edge(ids[4], oids[2], 1.0, Some("任职".into()))
        .unwrap();
    // 概念关联。
    g.add_edge(oids[0], cids[0], 1.0, None).unwrap();
    g.add_edge(cids[0], cids[1], 1.0, None).unwrap();
    g.add_edge(cids[0], cids[2], 1.0, None).unwrap();
    g.add_edge(cids[3], cids[0], 1.0, None).unwrap();
    g.add_edge(cids[2], cids[4], 1.0, None).unwrap();
    g
}

/// 随机图（固定种子算法，确定性）：`n` 节点、约 `m` 边。
fn stress_graph(n: usize, m: usize) -> KnowledgeGraph {
    let mut g = KnowledgeGraph::new();
    for i in 0..n {
        let kind = g.kinds().nth(i % 3);
        let kind_id = kind.map(|k| k.id);
        g.add_node(format!("n{i}"), kind_id);
    }
    let mut added = 0u64;
    for i in 0..(m as u64) * 2 {
        if added >= m as u64 {
            break;
        }
        let s = NodeId((i * 7919 % n as u64) + 1);
        let t = NodeId((i * 104_729 % n as u64) + 1);
        if s != t && g.add_edge(s, t, 1.0, None).is_ok() {
            added += 1;
        }
    }
    g
}

pub struct GraphCanvasStory {
    canvas: Entity<Graph2D>,
    /// 0 示例图，1 为 1,000 节点，2 为 5,000 节点 / 10,000 边。
    stress: u8,
}

impl GraphCanvasStory {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let canvas = cx.new(|cx| Graph2D::new("graph", demo_graph(), cx).fit_on_mount());
        Self { canvas, stress: 0 }
    }

    fn toggle_stress(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.stress = (self.stress + 1) % 3;
        let graph = match self.stress {
            1 => stress_graph(1_000, 1_600),
            2 => stress_graph(5_000, 10_000),
            _ => demo_graph(),
        };
        self.canvas = cx.new(|cx| Graph2D::new("graph", graph, cx).fit_on_mount());
        cx.notify();
    }
}

impl Render for GraphCanvasStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let counts = self.canvas.read(cx).rendered_counts();
        let zoom = self.canvas.read(cx).viewport().zoom;
        let canvas = self.canvas.clone();
        let toolbar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2)
            .child(
                Button::new("story-graph-fit")
                    .label(locale.text("适配视图", "Fit view"))
                    .variant(arc_ui::ButtonVariant::Secondary)
                    .size(arc_ui::ButtonSize::Sm)
                    .on_click(move |_, window, cx| {
                        canvas.update(cx, |c, cx| c.fit_view(window, cx))
                    }),
            )
            .child({
                let (zh, en) = match (self.stress + 1) % 3 {
                    0 => ("压力测试 1,000 节点", "Stress test: 1,000 nodes"),
                    1 => (
                        "压力测试 5,000 节点 / 10,000 边",
                        "Stress test: 5,000 nodes / 10,000 edges",
                    ),
                    _ => ("返回示例图", "Back to demo graph"),
                };
                Button::new("story-graph-stress")
                    .label(locale.text(zh, en))
                    .variant(arc_ui::ButtonVariant::Secondary)
                    .size(arc_ui::ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, window, cx| this.toggle_stress(window, cx)))
            })
            .child(
                div()
                    .pl(Spacing::S2)
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{:.0}% · {} 卡片 / {} 外壳 / {} 点 / {} 边 / {} 标签",
                        zoom * 100.0,
                        counts.full,
                        counts.shell,
                        counts.dot,
                        counts.edges,
                        counts.labels,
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
                    .child(self.canvas.clone()),
            );
        ComponentDocPage::new(&GRAPH_DOC, preview)
    }
}
