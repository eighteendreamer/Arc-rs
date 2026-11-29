//! arc-graph-core 集成测试（方案 §7 可靠性保障第 1 条）：
//! 模型与邻接正确性、确定性、导入容错（坏 JSON / CSV 不 panic）、大图不溢出。

use arc_graph_core::*;
use std::collections::HashSet;

fn sample_graph() -> KnowledgeGraph {
    sample_with_directed(false)
}

fn sample_with_directed(directed: bool) -> KnowledgeGraph {
    let mut g = if directed {
        KnowledgeGraph::new().directed()
    } else {
        KnowledgeGraph::new()
    };
    let person = g.add_kind("人物");
    let org = g.add_kind("机构");
    let a = g.add_node("张三", Some(person));
    let b = g.add_node("李四", Some(person));
    let c = g.add_node("Arc 研究所", Some(org));
    g.add_edge(a, b, 1.0, Some("同事".into())).unwrap();
    g.add_edge(b, c, 1.0, None).unwrap();
    g
}

// ---------- 模型与邻接 ----------

#[test]
fn adjacency_degree_and_neighbors() {
    let g = sample_graph();
    let ids: Vec<NodeId> = g.nodes().map(|n| n.id).collect();
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    assert_eq!(g.adjacency().degree(a), 1);
    assert_eq!(g.adjacency().degree(b), 2);
    assert_eq!(g.adjacency().degree(c), 1);
    assert_eq!(g.adjacency().neighbors(b), vec![a, c]);
    assert_eq!(g.adjacency().incident_edges(b).len(), 2);
    assert_eq!(g.adjacency().vertex_count(), 3);
}

#[test]
fn undirected_edge_visible_from_both_ends() {
    let g = sample_graph();
    let ids: Vec<NodeId> = g.nodes().map(|n| n.id).collect();
    let (a, b) = (ids[0], ids[1]);
    assert!(g.adjacency().neighbors(a).contains(&b));
    assert!(g.adjacency().neighbors(b).contains(&a));
}

#[test]
fn directed_graph_neighbors_merge_both_directions() {
    let g = sample_with_directed(true);
    let ids: Vec<NodeId> = g.nodes().map(|n| n.id).collect();
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    // a→b→c：c 的一度邻居应包含 b（反向导航）。
    assert_eq!(g.adjacency().neighbors(c), vec![b]);
    assert_eq!(g.adjacency().neighbors(a), vec![b]);
    assert_eq!(g.adjacency().neighbors(b), vec![a, c]);
    assert_eq!(g.adjacency().degree(b), 2); // 出度 1 + 入度 1
}

#[test]
fn remove_node_cascades_edges() {
    let mut g = sample_graph();
    let ids: Vec<NodeId> = g.nodes().map(|n| n.id).collect();
    let b = ids[1];
    g.remove_node(b).unwrap();
    assert_eq!(g.node_count(), 2);
    assert_eq!(g.edge_count(), 0);
    let ids: Vec<NodeId> = g.nodes().map(|n| n.id).collect();
    for id in ids {
        assert_eq!(g.adjacency().degree(id), 0);
    }
}

#[test]
fn remove_edge_decrements_degree() {
    let mut g = sample_graph();
    let edge = g
        .adjacency()
        .incident_edges(g.nodes().map(|n| n.id).collect::<Vec<_>>()[1])[0];
    g.remove_edge(edge).unwrap();
    assert_eq!(g.edge_count(), 1);
    assert!(g.edge(edge).is_none());
}

#[test]
fn duplicate_and_missing_rejected() {
    let mut g = KnowledgeGraph::new();
    let a = g.add_node("a", None);
    let node = Node {
        id: a,
        kind: None,
        label: "dup".into(),
        weight: 1.0,
        pinned: false,
    };
    assert_eq!(g.insert_node(node), Err(GraphError::DuplicateId(a.raw())));
    assert_eq!(
        g.add_edge(a, NodeId(9999), 1.0, None),
        Err(GraphError::MissingNode(NodeId(9999)))
    );
    assert_eq!(
        g.remove_node(NodeId(4242)),
        Err(GraphError::MissingNode(NodeId(4242)))
    );
}

#[test]
fn weights_sanitized_on_insert() {
    let mut g = KnowledgeGraph::new();
    let a = g.add_node("a", None);
    g.update_node(Node {
        id: a,
        kind: None,
        label: "a".into(),
        weight: f32::NAN,
        pinned: false,
    })
    .unwrap();
    // update 路径同样净化：NaN 归默认质量。
    assert!((g.node(a).unwrap().weight - DEFAULT_NODE_WEIGHT).abs() < f32::EPSILON);
    // add_edge 层净化：NaN / 负数归默认值。
    let e = g.add_edge(a, a, f32::NAN, None).unwrap();
    assert!((g.edge(e).unwrap().weight - DEFAULT_EDGE_WEIGHT).abs() < f32::EPSILON);
    let e2 = g.add_edge(a, a, -3.0, None).unwrap();
    assert!((g.edge(e2).unwrap().weight - DEFAULT_EDGE_WEIGHT).abs() < f32::EPSILON);
}

#[test]
fn self_loop_kept_once_in_adjacency() {
    let mut g = KnowledgeGraph::new();
    let a = g.add_node("a", None);
    g.add_edge(a, a, 1.0, None).unwrap();
    assert_eq!(g.adjacency().degree(a), 1);
    assert_eq!(g.adjacency().neighbors(a), vec![a]);
}

// ---------- JSON ----------

#[test]
fn json_round_trip_preserves_structure() {
    let g = sample_with_directed(true);
    let json = g.to_json();
    let g2 = KnowledgeGraph::from_json(&json).unwrap();
    assert_eq!(g2.node_count(), g.node_count());
    assert_eq!(g2.edge_count(), g.edge_count());
    assert!(g2.directed);
    let labels: HashSet<String> = g2.nodes().map(|n| n.label.clone()).collect();
    assert!(labels.contains("张三") && labels.contains("Arc 研究所"));
    // 二次序列化逐字节一致（确定性）。
    assert_eq!(json, g2.to_json());
}

#[test]
fn json_determinism_same_input_same_output() {
    let a = sample_graph().to_json();
    let b = sample_graph().to_json();
    assert_eq!(a, b);
}

#[test]
fn bad_json_returns_err_not_panic() {
    for bad in [
        "",
        "{",
        "[]",
        "null",
        r#"{"version":99,"nodes":[]}"#,
        r#"{"version":1,"nodes":[{"label":"no id"}]}"#,
        r#"{"version":1,"nodes":[1,2,3]}"#,
        r#"{"version":1,"edges":[{"source":1}]}"#,
        r#"{"version":1,"nodes":[{"id":1}],"edges":[{"source":1,"target":999}]}"#,
    ] {
        assert!(
            KnowledgeGraph::from_json(bad).is_err(),
            "should reject: {bad}"
        );
    }
}

// ---------- 宽松 JSON 导入 ----------

#[test]
fn lenient_json_skips_bad_entries_with_warnings() {
    let json = r#"{
        "version": 1,
        "kinds": [{"name": "人物"}, {"no_name": true}],
        "nodes": [
            {"id": 1, "label": "张三", "kind": 1},
            {"label": "no id"},
            {"id": 2, "label": "李四", "kind": 999, "weight": -5},
            {"id": 1, "label": "duplicate"}
        ],
        "edges": [
            {"source": 1, "target": 2},
            {"target": 2},
            {"source": 1, "target": 3}
        ]
    }"#;
    let (g, report) = import_json_lenient(json).unwrap();
    assert_eq!(report.kinds, 1);
    assert_eq!(report.nodes, 3); // 1、2 号 + 端点缺失自动补建的 3 号
    assert_eq!(report.auto_created_nodes, 1);
    assert_eq!(report.edges, 2);
    assert!(report.warnings.len() >= 5);
    // 未知 kind 被清除、坏权重被净化。
    let n2 = g.node(NodeId(2)).unwrap();
    assert!(n2.kind.is_none());
    assert!((n2.weight - DEFAULT_NODE_WEIGHT).abs() < f32::EPSILON);
    assert!(format!("{report}").contains("warnings"));
}

// ---------- CSV ----------

#[test]
fn csv_nodes_and_edges_import() {
    let mut g = KnowledgeGraph::new();
    let nodes_csv =
        "id,label,kind,weight,pinned\n1,张三,人物,2,true\n2,李四,人物,\n3,未知机构\nbad,,\n";
    let edges_csv = "source,target,weight,label\n1,2,0.5,同事\n2,99,,\n";
    let r1 = import_csv_nodes(&mut g, nodes_csv).unwrap();
    assert_eq!(r1.nodes, 3);
    assert_eq!(r1.warnings.len(), 1); // bad 行
    let r2 = import_csv_edges(&mut g, edges_csv).unwrap();
    assert_eq!(r2.edges, 2);
    assert_eq!(r2.auto_created_nodes, 1); // 99 号自动补建
    assert_eq!(g.node_count(), 4);
    assert_eq!(g.edge_count(), 2);
    // kind 按名称幂等注册。
    assert_eq!(g.kinds().count(), 1);
    let n1 = g.node(NodeId(1)).unwrap();
    assert!(n1.pinned);
    assert!((n1.weight - 2.0).abs() < f32::EPSILON);
    // 带引号的 CSV 字段。
    let mut g2 = KnowledgeGraph::new();
    import_csv_nodes(&mut g2, "id,label\n1,\"含,逗号的标签\"\n").unwrap();
    assert_eq!(g2.node(NodeId(1)).unwrap().label, "含,逗号的标签");
}

#[test]
fn csv_bad_headers_rejected() {
    let mut g = KnowledgeGraph::new();
    assert!(import_csv_nodes(&mut g, "name,label\n").is_err());
    assert!(import_csv_edges(&mut g, "from,to\n").is_err());
    assert!(import_csv_nodes(&mut g, "").is_err());
}

// ---------- 筛选与搜索 ----------

#[test]
fn filter_by_kind_search_and_degree() {
    let g = sample_graph();
    let org_kind = g.kinds().find(|k| k.name == "机构").unwrap().id;

    let by_kind = filter_nodes(
        &g,
        &NodeFilter {
            kinds: HashSet::from([org_kind]),
            ..Default::default()
        },
    );
    assert_eq!(by_kind.nodes.len(), 1);
    assert_eq!(by_kind.edges.len(), 0); // 诱导边：两端需同为机构

    let by_search = filter_nodes(
        &g,
        &NodeFilter {
            search: "张".into(),
            ..Default::default()
        },
    );
    assert_eq!(by_search.nodes.len(), 1);

    // 大小写不敏感。
    let ci = filter_nodes(
        &g,
        &NodeFilter {
            search: "ARC".into(),
            ..Default::default()
        },
    );
    assert_eq!(ci.nodes.len(), 1);

    let by_degree = filter_nodes(
        &g,
        &NodeFilter {
            min_degree: Some(2),
            ..Default::default()
        },
    );
    assert_eq!(by_degree.nodes.len(), 1);
    assert_eq!(by_degree.edges.len(), 0);

    let all = filter_nodes(&g, &NodeFilter::default());
    assert_eq!(all.nodes.len(), 3);
    assert_eq!(all.edges.len(), 2);
    assert!(all.contains_node(all.nodes[0]));
    assert!(all.contains_edge(all.edges[0]));
}

#[test]
fn one_hop_includes_seed_and_neighbors() {
    let g = sample_graph();
    let ids: Vec<NodeId> = g.nodes().map(|n| n.id).collect();
    let hop = one_hop(&g, ids[1]);
    assert_eq!(hop.len(), 3);
}

// ---------- 大图不溢出 ----------

#[test]
fn large_graph_build_and_query_stays_correct() {
    // 10 万节点 / 15 万边：验证索引不溢出、查询正确（构建本身在 release 下亚秒级）。
    let mut g = KnowledgeGraph::new();
    let mut expected_edges = 0u64;
    for i in 0..100_000u64 {
        g.insert_node(Node {
            id: NodeId(i + 1),
            kind: None,
            label: format!("n{i}"),
            weight: 1.0,
            pinned: false,
        })
        .unwrap();
    }
    for i in 0..150_000u64 {
        let s = NodeId((i * 7919 % 100_000) + 1);
        let t = NodeId((i * 104729 % 100_000) + 1);
        if g.add_edge(s, t, 1.0, None).is_ok() {
            expected_edges += 1;
        }
    }
    assert_eq!(g.node_count(), 100_000);
    assert_eq!(g.edge_count() as u64, expected_edges);
    assert_eq!(g.adjacency().vertex_count(), 100_000);
    // 环回 JSON 导出（大文档不崩、计数一致）。
    let json = g.to_json();
    let g2 = KnowledgeGraph::from_json(&json).unwrap();
    assert_eq!(g2.node_count(), g.node_count());
    assert_eq!(g2.edge_count(), g.edge_count());
}

// ---------- import_auto 路由 ----------

#[test]
fn import_auto_routes_by_input_shape() {
    let (g, r) = import_auto(
        Some(r#"{"version":1,"nodes":[{"id":1,"label":"a"}]}"#),
        None,
        None,
    )
    .unwrap();
    assert_eq!(r.nodes, 1);
    assert_eq!(g.node_count(), 1);

    let (_, r2) = import_auto(None, Some("id,label\n1,a\n"), Some("source,target\n1,1\n")).unwrap();
    assert_eq!(r2.nodes, 1);
    assert_eq!(r2.edges, 1);

    assert!(import_auto(Some("{bad"), None, None).is_err());
}
