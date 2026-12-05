//! 本地设计（arc-graph，无 Arc registry 条目）：知识图谱画布演示与文档页（G4）。
//! 方案：`docs/graph/knowledge-graph-plan.md`。

use arc_graph::{Graph2D, KnowledgeGraph, NodeId};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, InputState, SearchField};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window, div,
    prelude::*, px,
};

use super::graph_gpu::GpuGraphPanel;
use crate::doc_page::{Bilingual, ComponentDoc, ComponentDocPage};

const GRAPH_DOC: ComponentDoc = ComponentDoc {
    id: "graph-canvas",
    stage: "G4",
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
        "用 KnowledgeGraph 建模后交给 Graph2D，布局自动运行；宿主组合搜索框和类型按钮，调用 search / fly_to / set_kind_filter / expand / set_pinned。已有坐标用 new_static；无需后端、网络请求或单独服务。",
        "Pass a KnowledgeGraph to Graph2D for automatic local layout; compose search and kind controls with search / fly_to / set_kind_filter / expand / set_pinned. Use new_static for existing positions; no backend or network service is needed.",
    ),
    usage_code: r#"let mut g = KnowledgeGraph::new();
let person = g.add_kind("人物");
let a = g.add_node("张三", Some(person));
let b = g.add_node("李四", Some(person));
g.add_edge(a, b, 1.0, Some("同事".into()))?;
let canvas = cx.new(|cx| Graph2D::new("graph", g, cx).fit_on_mount());
// 在搜索 / 筛选按钮回调中（均为进程内 UI，无后端）：
let hits = canvas.read(cx).search("张");
canvas.update(cx, |view, cx| {
    view.set_kind_filter(Some(person), cx);
    view.fly_to(a, cx);
    view.expand(a, cx); // 筛选时揭示一度邻居
    view.set_pinned(a, false, cx); // 拖动后保持固定，此处解除
});"#,
    api_props: &[
        ApiPropDoc {
            name: "search / fly_to / node_label",
            ty: "query / action",
            default: "—",
            description: Bilingual::new(
                "搜索可见节点并弹簧定位；node_label 供结果列表显示名称。",
                "Search visible nodes and spring to a result; node_label provides its display name.",
            ),
        },
        ApiPropDoc {
            name: "set_kind_filter / expand",
            ty: "action",
            default: "None / all",
            description: Bilingual::new(
                "筛选类型（None 恢复全部），展开被筛选隐藏的一度邻居。",
                "Filter by kind (None restores all) and reveal filtered one-hop neighbors.",
            ),
        },
        ApiPropDoc {
            name: "selection / set_pinned / is_pinned",
            ty: "state / action",
            default: "empty / graph data",
            description: Bilingual::new(
                "读取选择与固定状态；拖动后保持固定，可显式解除。",
                "Read selection and pin state; dragging pins a node until explicitly released.",
            ),
        },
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
        "类型筛选进退场、悬停高亮渐变、搜索定位相机弹簧；鼠标操作可打断相机；减弱动画时只保留透明度渐变并立即定位。",
        "Filter enter/exit fades, hover emphasis and search camera springs; pointer input interrupts the camera; reduced motion keeps opacity only and jumps the camera immediately.",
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
    let kinds = [g.add_kind("人物"), g.add_kind("机构"), g.add_kind("概念")];
    for i in 0..n {
        let kind_id = Some(kinds[i % kinds.len()]);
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
    /// GPU 快路径对照面板（G7）：实例化绘制 + 相机 uniform 分离。
    gpu_panel: Entity<GpuGraphPanel>,
    /// 0 示例图，1 为 1,000 节点，2 为 5,000 节点 / 10,000 边。
    stress: u8,
    query: Option<Entity<InputState>>,
    query_observer: Option<gpui_kit::Subscription>,
}

impl GraphCanvasStory {
    /// GPU 快路径对照属于 G7 内部基准，默认不进入演示页；
    /// 只有显式设置 `ARC_GALLERY_GPU_GRAPH=1` 时才附在画布下方。
    fn gpu_benchmark_enabled() -> bool {
        std::env::var_os("ARC_GALLERY_GPU_GRAPH").is_some()
    }

    pub fn set_active(&mut self, active: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.canvas
            .update(cx, |canvas, cx| canvas.set_layout_paused(!active, cx));
        if !active {
            self.gpu_panel
                .update(cx, |panel, _| panel.release_gpu(window));
        }
    }

    pub fn new(cx: &mut Context<Self>) -> Self {
        let canvas = cx.new(|cx| Graph2D::new("graph", demo_graph(), cx).fit_on_mount());
        let gpu_panel = cx.new(|_| GpuGraphPanel::new("graph-gpu-panel", 5_000, 10_000));
        Self {
            canvas,
            gpu_panel,
            stress: 0,
            query: None,
            query_observer: None,
        }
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.query.is_none() {
            let query =
                cx.new(|cx| InputState::new(window, cx).placeholder("搜索节点 / Search nodes"));
            self.query_observer = Some(cx.observe(&query, |_, _, cx| cx.notify()));
            self.query = Some(query);
        }
        let query = self.query.as_ref().unwrap();
        let search_text = query.read(cx).value().to_string();
        let hits = self.canvas.read(cx).search(&search_text);
        let kinds: Vec<_> = self
            .canvas
            .read(cx)
            .kinds()
            .map(|k| (k.id, k.name.clone()))
            .collect();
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
                    1 => ("压力测试 1,000 节点", "Stress test: 1,000 nodes"),
                    2 => (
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
            .child(SearchField::new("graph-search", locale.text("搜索节点", "Search nodes"), query))
            .child(div().flex().flex_wrap().gap(Spacing::S2).children(hits.into_iter().map(|id| {
                let canvas = self.canvas.clone();
                Button::new(("graph-search-hit", id.0))
                    .label(self.canvas.read(cx).node_label(id).unwrap_or("—").to_owned())
                    .size(arc_ui::ButtonSize::Sm)
                    .on_click(move |_, _, cx| canvas.update(cx, |c, cx| c.fly_to(id, cx)))
            })))
            .child(div().flex().flex_wrap().gap(Spacing::S2)
                .child({
                    let canvas = self.canvas.clone();
                    Button::new("graph-all-kinds").label(locale.text("全部类型", "All kinds"))
                        .size(arc_ui::ButtonSize::Sm)
                        .on_click(move |_, _, cx| canvas.update(cx, |c, cx| c.set_kind_filter(None, cx)))
                })
                .children(kinds.into_iter().map(|(id, name)| {
                    let canvas = self.canvas.clone();
                    Button::new(("graph-kind", id.0)).label(name).size(arc_ui::ButtonSize::Sm)
                        .on_click(move |_, _, cx| canvas.update(cx, |c, cx| c.set_kind_filter(Some(id), cx)))
                }))
                .child({
                    let canvas = self.canvas.clone();
                    Button::new("graph-unpin").label(locale.text("解除选中节点固定", "Unpin selection"))
                        .size(arc_ui::ButtonSize::Sm)
                        .on_click(move |_, _, cx| canvas.update(cx, |c, cx| {
                            for id in c.selection().to_vec() { c.set_pinned(id, false, cx); }
                        }))
                }))
            .child(div().text_size(Typography::TEXT_XS).text_color(colors.text_secondary)
                .child(locale.text("悬停高亮邻居 · 点击选择 · Shift+点击多选 · Shift+背景拖动框选 · 拖动后固定 · 筛选后双击展开邻居", "Hover neighbors · Click select · Shift+click toggle · Shift+background drag select · Drag pins · Double-click expands filtered neighbors")))
            .child(
                div()
                    .id("graph-canvas-container")
                    .test_support()
                    .h(px(480.0))
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .overflow_hidden()
                    .relative()
                    .child(self.canvas.clone()),
            )
            // GPU 快路径是内部基准（G7），不是演示内容：默认不显示，避免在一个
            // 固定预览框里堆出第二个“空画布”。需要对照时显式开启环境变量。
            .when(Self::gpu_benchmark_enabled(), |this| {
                this.child(div().text_size(Typography::TEXT_XS).text_color(colors.text_secondary)
                    .child(locale.text(
                        "GPU 快路径对照（G7）：下方画布由 wgpu 实例化绘制——边/节点实例只构建一次，平移缩放只更新相机 uniform；拖拽平移、滚轮缩放。",
                        "GPU fast-path comparison (G7): the canvas below is drawn by wgpu instancing — edge/node instances are built once, pan/zoom only updates the camera uniform; drag to pan, wheel to zoom.",
                    )))
                    .child(
                        div()
                            .id("graph-gpu-container")
                            .test_support()
                            .h(px(480.0))
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(colors.border)
                            .overflow_hidden()
                            .relative()
                            .child(self.gpu_panel.clone()),
                    )
            });
        ComponentDocPage::new(&GRAPH_DOC, preview)
    }
}
