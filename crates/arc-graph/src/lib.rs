//! # arc-graph — GPUI 知识图谱画布（本地设计，方案 `docs/graph/knowledge-graph-plan.md`）
//!
//! 2D 知识图谱视图：Barnes–Hut 力导向布局在**进程内后台线程**跑（纯 UI 组件，
//! 无任何后端服务），本视图每帧只取最新坐标快照渲染。
//!
//! # 使用方法
//!
//! ```
//! use arc_graph::Graph2D;
//! use arc_graph_core::KnowledgeGraph;
//! use gpui_kit::{Context, Render, Window, div, prelude::*};
//!
//! struct Page {
//!     canvas: gpui_kit::Entity<Graph2D>,
//! }
//!
//! impl Page {
//!     pub fn new(cx: &mut Context<Self>) -> Self {
//!         let mut g = KnowledgeGraph::new();
//!         let person = g.add_kind("人物");
//!         let a = g.add_node("张三", Some(person));
//!         let b = g.add_node("李四", Some(person));
//!         g.add_edge(a, b, 1.0, None).unwrap();
//!         // 力导向布局在后台线程自动迭代；已有坐标可用 `new_static` 跳过布局。
//!         let canvas = cx.new(|cx| Graph2D::new("graph", g, cx).fit_on_mount());
//!         Self { canvas }
//!     }
//! }
//!
//! impl Render for Page {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         div().size_full().child(self.canvas.clone())
//!     }
//! }
//! ```
//!
//! 交互（G3 范围）：滚轮平移、Ctrl/⌘+滚轮以光标为锚缩放、捏合缩放、
//! 背景拖拽平移。悬停高亮 / 点选 / 框选 / 搜索定位在 G4。
//!
//! LOD（方案 §5）：缩得很小时节点批量画 quad 点；中等画外壳；
//! 放大才渲染 div 卡片（含文字）。缩小模式下按度数优先级显示浮动标签，
//! 屏幕网格碰撞剔除，同屏最多 200 个。

pub mod view;

pub use arc_graph_core::{
    Edge, EdgeId, ForceLayout2D, GraphError, GraphPayload, KnowledgeGraph, LayoutConfig, Node,
    NodeId, NodeKind,
};
pub use view::{Graph2D, Lod, RenderCounts};
