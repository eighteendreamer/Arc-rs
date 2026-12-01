//! 索引化几何与可变形网格的纯 CPU 回归（无需 GPU）。

use arc_graphics3d::{Instance3d, Mesh3d, Object3d, Ray3d, Scene3d, Vertex3d, pick_objects};

fn object(name: &str, mesh_index: usize, position: [f32; 3]) -> Object3d {
    Object3d {
        name: name.into(),
        mesh_index,
        instance: Instance3d::trs(position, 0.0, 0.0, [1.0; 3], [1.0; 4]),
    }
}

/// `n×n` 地形网格：顶点在格点上去重，索引按两个三角形展开。
fn indexed_grid(n: usize) -> Mesh3d {
    let mut vertices = Vec::with_capacity((n + 1) * (n + 1));
    for row in 0..=n {
        for column in 0..=n {
            vertices.push(Vertex3d {
                position: [column as f32 * 0.1, row as f32 * 0.1, 0.0],
                normal: [0.0, 0.0, 1.0],
            });
        }
    }
    let stride = (n + 1) as u32;
    let mut indices = Vec::with_capacity(n * n * 6);
    for row in 0..n as u32 {
        for column in 0..n as u32 {
            let base = row * stride + column;
            indices.extend([
                base,
                base + 1,
                base + stride,
                base + 1,
                base + stride + 1,
                base + stride,
            ]);
        }
    }
    Mesh3d::indexed(vertices, indices)
}

#[test]
fn cube_shares_corners_through_indices() {
    let cube = Mesh3d::cube();
    // 硬边法线：每个面 4 个角点，6 面 24 顶点；三角形 36 个索引。
    assert_eq!(cube.vertices.len(), 24);
    assert_eq!(cube.indices.len(), 36);
    assert_eq!(cube.triangle_count(), 12);

    let scene = Scene3d {
        meshes: vec![cube],
        objects: vec![object("cube", 0, [0.0; 3])],
    };
    scene.validate().unwrap();
    let hit = scene
        .pick(Ray3d {
            origin: [0.0, 0.0, 5.0],
            direction: [0.0, 0.0, -1.0],
            min_distance: 0.0,
            max_distance: 100.0,
        })
        .expect("索引化立方体仍应被拾取");
    assert!((hit.distance - 4.5).abs() < 1e-5);
}

#[test]
fn dense_grid_dedupes_vertices_against_expansion() {
    let mesh = indexed_grid(32);
    assert_eq!(mesh.triangle_count(), 32 * 32 * 2);
    assert_eq!(mesh.indices.len(), 32 * 32 * 6);
    // 展开写法需要 indices.len() 个顶点；去重后只剩格点数。
    assert_eq!(mesh.vertices.len(), 33 * 33);
    assert!(
        mesh.vertices.len() * 3 < mesh.indices.len(),
        "去重后顶点数应至少是展开写法的三分之一：{} vs {}",
        mesh.vertices.len(),
        mesh.indices.len()
    );
}

#[test]
fn non_indexed_constructor_keeps_triangle_soup_semantics() {
    let soup = Mesh3d::new(vec![
        Vertex3d {
            position: [-1.0, -1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        Vertex3d {
            position: [1.0, -1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        Vertex3d {
            position: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
    ]);
    assert_eq!(soup.indices, vec![0, 1, 2]);
    assert_eq!(soup.triangle_count(), 1);
}

#[test]
fn deformable_mesh_refits_and_keeps_picking_consistent() {
    let mut mesh = indexed_grid(20);
    let meshes_static = vec![mesh.clone()];
    let objects = vec![object("terrain", 0, [0.0; 3])];
    let ray = Ray3d {
        origin: [1.03, 0.97, 8.0],
        direction: [0.0, 0.0, -1.0],
        min_distance: 0.0,
        max_distance: 100.0,
    };
    let before = pick_objects(&meshes_static, &objects, ray).expect("平面应命中");
    assert!((before.distance - 8.0).abs() < 1e-4);

    let mut moved = mesh.vertices.clone();
    for vertex in &mut moved {
        vertex.position[2] += 3.0;
    }
    assert!(mesh.update_vertices(moved), "拓扑不变时应走 refit");
    let meshes = vec![mesh];
    let after = pick_objects(&meshes, &objects, ray).expect("抬升后仍应命中");
    assert!(
        (after.distance - (before.distance - 3.0)).abs() < 1e-3,
        "refit 后距离应跟随变形：{} -> {}",
        before.distance,
        after.distance
    );
}

#[test]
fn out_of_range_index_is_rejected_before_gpu() {
    let scene = Scene3d {
        meshes: vec![Mesh3d::indexed(
            vec![Vertex3d {
                position: [0.0; 3],
                normal: [0.0, 0.0, 1.0],
            }],
            vec![0, 1, 2],
        )],
        objects: vec![object("broken", 0, [0.0; 3])],
    };
    let error = scene.validate().expect_err("越界索引必须拒绝");
    assert!(error.contains("越界"), "{error}");
}
