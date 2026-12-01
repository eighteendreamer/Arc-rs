//! G2 布局引擎测试（方案 §7 可靠性保障）：
//! 收敛、确定性（同种子同结果）、固定节点、增量加点、后台线程快照与命令。

use arc_flow_core::geometry::Vec2;
use arc_graph_core::*;

fn chain_graph(n: usize) -> KnowledgeGraph {
    let mut g = KnowledgeGraph::new();
    let mut prev = g.add_node("n0", None);
    for i in 1..n {
        let cur = g.add_node(format!("n{i}"), None);
        g.add_edge(prev, cur, 1.0, None).unwrap();
        prev = cur;
    }
    g
}

// ---------- 收敛 ----------

#[test]
fn layout_converges_and_spreads() {
    let g = chain_graph(30);
    let mut layout = ForceLayout2D::new(LayoutConfig::default());
    layout.rebuild(&GraphPayload::from_graph(&g));
    let mut steps = 0u32;
    while !layout.is_cooled() && steps < 2000 {
        layout.step();
        steps += 1;
    }
    assert!(layout.is_cooled(), "600 步上限内应冷却");
    let positions = layout.positions();
    // 无 NaN / 无发散。
    for p in positions {
        assert!(p.x.is_finite() && p.y.is_finite());
        assert!(p.x.abs() < 1e6 && p.y.abs() < 1e6);
    }
    // 铺开：所有点对最小距离明显大于初始螺旋间隔的下限。
    let mut min_pair = f32::MAX;
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            min_pair = min_pair.min(positions[i].distance(positions[j]));
        }
    }
    assert!(min_pair > 8.0, "节点应互不重叠（min={min_pair}）");
}

#[test]
fn no_edge_graph_still_spreads() {
    // 孤立节点：只有排斥 + 重力，也应收敛成稳定环。
    let mut g = KnowledgeGraph::new();
    for i in 0..20 {
        g.add_node(format!("iso{i}"), None);
    }
    let mut layout = ForceLayout2D::new(LayoutConfig::default());
    layout.rebuild(&GraphPayload::from_graph(&g));
    let mut steps = 0;
    while !layout.is_cooled() && steps < 2000 {
        layout.step();
        steps += 1;
    }
    assert!(layout.is_cooled());
    let positions = layout.positions();
    for p in positions {
        assert!(p.x.is_finite() && p.y.is_finite());
    }
}

// ---------- 确定性 ----------

#[test]
fn same_seed_same_layout() {
    let g = chain_graph(25);
    let payload = GraphPayload::from_graph(&g);
    let mut a = ForceLayout2D::new(LayoutConfig {
        seed: 12345,
        ..LayoutConfig::default()
    });
    let mut b = ForceLayout2D::new(LayoutConfig {
        seed: 12345,
        ..LayoutConfig::default()
    });
    a.rebuild(&payload);
    b.rebuild(&payload);
    for _ in 0..120 {
        a.step();
        b.step();
    }
    assert_eq!(a.positions(), b.positions(), "同种子必须逐位一致");
    // JSON 之外的确定性还要求不同运行进程一致——RNG 是纯算法，天然满足。
}

#[test]
fn different_seed_diverges() {
    let g = chain_graph(25);
    let payload = GraphPayload::from_graph(&g);
    let mut a = ForceLayout2D::new(LayoutConfig {
        seed: 1,
        ..LayoutConfig::default()
    });
    let mut b = ForceLayout2D::new(LayoutConfig {
        seed: 2,
        ..LayoutConfig::default()
    });
    a.rebuild(&payload);
    b.rebuild(&payload);
    assert_ne!(a.positions()[3], b.positions()[3], "不同种子初始铺开应不同");
}

#[test]
fn slots_match_node_id_order() {
    // 槽位与 NodeId 升序一致（渲染层按 id 找坐标的契约）。
    let g = chain_graph(5);
    let payload = GraphPayload::from_graph(&g);
    let mut layout = ForceLayout2D::new(LayoutConfig::default());
    layout.rebuild(&payload);
    for (i, id) in payload.node_ids.iter().enumerate() {
        let label = g.node(*id).unwrap().label.clone();
        let expect_n = format!("n{i}");
        assert_eq!(label, expect_n, "槽位 {i} 应是 {expect_n}");
    }
    assert_eq!(layout.positions().len(), 5);
}

// ---------- 3D ----------

#[test]
fn layout_3d_converges() {
    let g = chain_graph(20);
    let mut layout = ForceLayout3D::new(LayoutConfig::default());
    layout.rebuild(&GraphPayload::from_graph(&g));
    let mut steps = 0;
    while !layout.is_cooled() && steps < 2000 {
        layout.step();
        steps += 1;
    }
    assert!(layout.is_cooled());
    for p in layout.positions() {
        assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
    }
    // 同种子确定性。
    let mut b = ForceLayout3D::new(LayoutConfig {
        seed: 7,
        ..LayoutConfig::default()
    });
    b.rebuild(&GraphPayload::from_graph(&g));
    let mut a = ForceLayout3D::new(LayoutConfig {
        seed: 7,
        ..LayoutConfig::default()
    });
    a.rebuild(&GraphPayload::from_graph(&g));
    for _ in 0..60 {
        a.step();
        b.step();
    }
    assert_eq!(a.positions(), b.positions());
}

// ---------- 固定节点 ----------

#[test]
fn pinned_node_never_moves() {
    let g = chain_graph(15);
    let payload = GraphPayload::from_graph(&g);
    let mut layout = ForceLayout2D::new(LayoutConfig::default());
    layout.rebuild(&payload);
    let pinned_id = payload.node_ids[7];
    let before = layout.positions()[7];
    layout.set_pinned(pinned_id, true);
    for _ in 0..60 {
        layout.step();
    }
    let after = layout.positions()[7];
    assert_eq!(before, after, "固定节点位置必须不变");
    // 其余节点仍在动（布局未完全静止）。
    assert!(!layout.is_cooled() || layout.positions()[0] != layout.positions()[1]);
}

// ---------- 增量加点 ----------

#[test]
fn incremental_keeps_existing_positions() {
    let mut g = chain_graph(12);
    let payload1 = GraphPayload::from_graph(&g);
    let mut layout = ForceLayout2D::new(LayoutConfig::default());
    layout.rebuild(&payload1);
    while !layout.is_cooled() {
        layout.step();
    }
    let before: Vec<Vec2> = layout.positions().to_vec();

    // 图上加一个新节点（连到 n0），增量并入。
    let n0 = g.nodes().find(|n| n.label == "n0").unwrap().id;
    let new = g.add_node("added", None);
    g.add_edge(n0, new, 1.0, None).unwrap();
    let payload2 = GraphPayload::from_graph(&g);
    layout.incremental(&payload2);

    assert_eq!(layout.positions().len(), 13);
    for (i, p) in before.iter().enumerate() {
        assert_eq!(*p, layout.positions()[i], "旧节点 {i} 的位置必须保留");
    }
    // 继续迭代仍能收敛。
    let mut steps = 0;
    while !layout.is_cooled() && steps < 2000 {
        layout.step();
        steps += 1;
    }
    assert!(layout.is_cooled());
    for p in layout.positions() {
        assert!(p.x.is_finite() && p.y.is_finite());
    }
}

// ---------- 大图性能冒烟（不含 GPU，release 才有意义，debug 下只验正确性） ----------

#[test]
fn large_layout_stays_finite() {
    // 5,000 节点 / 10,000 边：方案验收规模，只验证不发散 / 不 panic。
    let mut g = KnowledgeGraph::new();
    for i in 0..5_000u64 {
        g.insert_node(Node {
            id: NodeId(i + 1),
            kind: None,
            label: format!("n{i}"),
            weight: 1.0,
            pinned: false,
        })
        .unwrap();
    }
    let mut added = 0;
    for i in 0..10_000u64 {
        let s = NodeId((i * 7919 % 5_000) + 1);
        let t = NodeId((i * 104_729 % 5_000) + 1);
        if g.add_edge(s, t, 1.0, None).is_ok() {
            added += 1;
        }
    }
    assert!(added > 9_000);
    let mut layout = ForceLayout2D::new(LayoutConfig {
        max_iterations: 20, // 冒烟：只跑 20 步
        ..LayoutConfig::default()
    });
    layout.rebuild(&GraphPayload::from_graph(&g));
    for _ in 0..20 {
        layout.step();
    }
    for p in layout.positions() {
        assert!(p.x.is_finite() && p.y.is_finite());
    }
}

// ---------- 后台线程端到端 ----------

#[test]
fn worker_runs_to_cooldown_and_reports() {
    let g = chain_graph(20);
    // UI worker 按节拍生产，不把「无节拍时很快冷却」当正确性前提。
    let config = LayoutConfig {
        max_iterations: 20,
        ..LayoutConfig::default()
    };
    let mut worker = LayoutWorker2D::spawn(config.clone(), GraphPayload::from_graph(&g));
    let mut final_snap = None;
    for _ in 0..3000 {
        if let Some(s) = worker.try_snapshot() {
            final_snap = Some(s);
            if final_snap.as_ref().unwrap().cooled {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let s = final_snap.expect("后台线程应产出快照");
    assert!(s.cooled);
    assert_eq!(s.positions.len(), 20);
    // 快照槽位与同步布局一致（同种子、同迭代上限）。
    let mut sync = ForceLayout2D::new(config);
    sync.rebuild(&GraphPayload::from_graph(&g));
    while !sync.is_cooled() {
        sync.step();
    }
    assert_eq!(
        (*s.positions).clone(),
        sync.positions().to_vec(),
        "后台与同步结果一致"
    );
}

#[test]
fn worker_set_pinned_takes_effect() {
    let g = chain_graph(12);
    let payload = GraphPayload::from_graph(&g);
    let pinned_id = payload.node_ids[3];
    let config = LayoutConfig {
        max_iterations: 20,
        ..LayoutConfig::default()
    };
    let mut worker = LayoutWorker2D::spawn(config.clone(), payload);
    worker.send(LayoutCommand::Cancel);
    worker.send(LayoutCommand::Rebuild(std::sync::Arc::new(
        GraphPayload::from_graph(&g),
    )));
    worker.send(LayoutCommand::SetPinned(pinned_id, true));
    // 等冷却。
    let mut last = None;
    for _ in 0..3000 {
        if let Some(s) = worker.try_snapshot() {
            last = Some(s);
            if last.as_ref().unwrap().cooled {
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let s = last.expect("应收到快照");
    assert!(s.cooled, "固定节点测试必须等到冷却再比较");
    let mut sync = ForceLayout2D::new(config);
    sync.rebuild(&GraphPayload::from_graph(&chain_graph(12)));
    sync.set_pinned(pinned_id, true);
    while !sync.is_cooled() {
        sync.step();
    }
    assert_eq!((*s.positions).clone(), sync.positions().to_vec());
}

// ---------- G4 拖动与冷却后回温 ----------

#[test]
fn move_after_iteration_limit_reheats_2d_and_3d() {
    let payload = GraphPayload::from_graph(&chain_graph(4));
    let config = LayoutConfig {
        max_iterations: 2,
        ..LayoutConfig::default()
    };
    let mut two = ForceLayout2D::new(config.clone());
    two.rebuild(&payload);
    two.step();
    two.step();
    assert!(two.is_cooled());
    let target = Vec2::new(250.0, 180.0);
    two.set_pinned(payload.node_ids[0], true);
    two.move_node(payload.node_ids[0], target);
    assert!(!two.is_cooled());
    assert_eq!(two.snapshot().iteration, 0);
    let neighbor = two.positions()[1];
    two.step();
    assert_eq!(two.positions()[0], target);
    assert_ne!(two.positions()[1], neighbor);

    let mut three = ForceLayout3D::new(config);
    three.rebuild(&payload);
    three.step();
    three.step();
    assert!(three.is_cooled());
    let target = Vec3::new(250.0, 180.0, 90.0);
    three.set_pinned(payload.node_ids[0], true);
    three.move_node(payload.node_ids[0], target);
    assert!(!three.is_cooled());
    assert_eq!(three.snapshot().iteration, 0);
    three.step();
    assert_eq!(three.positions()[0], target);
}

#[test]
fn worker_move_after_cooldown_publishes_new_position() {
    let payload = GraphPayload::from_graph(&chain_graph(4));
    let id = payload.node_ids[0];
    let mut worker = LayoutWorker2D::spawn(
        LayoutConfig {
            max_iterations: 2,
            ..LayoutConfig::default()
        },
        payload,
    );
    let wait = |worker: &mut LayoutWorker2D, target: Option<Vec2>| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            if let Some(s) = worker.try_snapshot()
                && s.cooled
                && target.is_none_or(|p| s.positions[0] == p)
            {
                return s;
            }
            assert!(std::time::Instant::now() < deadline, "未收到预期的冷却快照");
            std::thread::yield_now();
        }
    };
    wait(&mut worker, None);
    let target = Vec2::new(400.0, 300.0);
    worker.send(LayoutCommand::SetPinned(id, true));
    worker.send(LayoutCommand::MoveNode(id, target));
    let final_frame = wait(&mut worker, Some(target));
    assert_eq!(final_frame.positions[0], target);
}

// ---------- 基准（`cargo test -p arc-graph-core --release -- --ignored --nocapture`） ----------

#[test]
#[ignore]
fn bench_layout_step() {
    // 方案验收规模的单步耗时（无窗口，纯 CPU：BH 树 + 力 + 积分）。
    let mut g = KnowledgeGraph::new();
    for i in 0..5_000u64 {
        g.insert_node(Node {
            id: NodeId(i + 1),
            kind: None,
            label: format!("n{i}"),
            weight: 1.0,
            pinned: false,
        })
        .unwrap();
    }
    for i in 0..10_000u64 {
        let s = NodeId((i * 7919 % 5_000) + 1);
        let t = NodeId((i * 104_729 % 5_000) + 1);
        let _ = g.add_edge(s, t, 1.0, None);
    }
    let mut layout = ForceLayout2D::new(LayoutConfig::default());
    layout.rebuild(&GraphPayload::from_graph(&g));
    // 预热 + 计时 50 步。
    for _ in 0..5 {
        layout.step();
    }
    let t0 = std::time::Instant::now();
    let steps = 50u32;
    for _ in 0..steps {
        layout.step();
    }
    let per_step = t0.elapsed().as_secs_f64() / f64::from(steps);
    println!(
        "5,000 nodes / 10,000 edges: {:.2} ms per step",
        per_step * 1000.0
    );
}
