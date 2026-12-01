//! 第四轮本地设计：资源子集、不同网格的 CPU/GPU 一致性与错误回归。
use arc_graphics3d::{
    Camera3d, DirectionalLight, Instance3d, Mesh3d, Object3d, Scene3d, Viewport3d, parse_obj,
};

const MODEL: &str = include_str!("demo-model.obj");

fn scene() -> Scene3d {
    let parts = parse_obj(MODEL).unwrap();
    let objects = parts
        .iter()
        .enumerate()
        .map(|(i, p)| Object3d {
            name: p.name.clone(),
            mesh_index: i,
            instance: Instance3d::trs(
                [if i == 0 { -1.0 } else { 1.0 }, 0.0, 0.0],
                0.2,
                0.0,
                [1.0; 3],
                if i == 0 {
                    [1.0, 0.0, 0.0, 1.0]
                } else {
                    [0.0, 1.0, 0.0, 1.0]
                },
            ),
        })
        .collect();
    Scene3d {
        meshes: parts.into_iter().map(|p| p.mesh).collect(),
        objects,
    }
}

#[test]
fn obj_groups_negative_indices_and_generated_normals() {
    let parts = parse_obj(MODEL).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].name, "Pyramid");
    // 索引数量与展开后的顶点数一致；顶点因 (位置, 法线) 去重而更少。
    assert_eq!(parts[0].mesh.indices.len(), 18);
    assert_eq!(parts[0].mesh.triangle_count(), 6);
    assert!(
        parts[0].mesh.vertices.len() < 18,
        "金字塔应合并同面法线的共享顶点：{}",
        parts[0].mesh.vertices.len()
    );
    assert_eq!(parts[1].mesh.indices.len(), 24);
    assert!(parts[1].mesh.vertices.len() <= 24);
    for part in parts {
        for v in part.mesh.vertices {
            assert!((v.normal.iter().map(|n| n * n).sum::<f32>() - 1.0).abs() < 1e-5);
        }
    }
    let explicit =
        parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 0\nvn 0 0 2\nf 1/1/1 2/1/1 3/1/1").unwrap();
    assert_eq!(explicit[0].mesh.vertices[0].normal, [0.0, 0.0, 1.0]);
}

#[test]
fn obj_rejects_malformed_or_unsupported_geometry() {
    for source in [
        "",
        "v NaN 0 0",
        "v 0 0",
        "vn 0 0 0",
        "f 0 1 2",
        "v 0 0 0\nf 1 2 3",
        "v 0 0 0\nf 1 1 1",
        "f 1 2 3 4 5",
        "curv 0 1 2",
    ] {
        assert!(parse_obj(source).is_err(), "{source}");
    }
    for reference in [
        "1/",
        "1//",
        "1/1/",
        "-9223372036854775808",
        "9223372036854775807",
    ] {
        let source = format!("v 0 0 0\nv 1 0 0\nv 0 1 0\nf {reference} 2 3");
        assert!(parse_obj(&source).is_err());
    }
    let error = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1//2 2//2 3//2").unwrap_err();
    assert_eq!(error.line, 4);
    for fourth in ["0.2 0.2 0", "0 1 1"] {
        let input = format!("v 0 0 0\nv 1 0 0\nv 1 1 0\nv {fourth}\nf 1 2 3 4");
        assert!(parse_obj(&input).is_err());
    }
}

#[test]
fn scene_bounds_references_and_shared_geometry() {
    let mut scene = scene();
    scene.validate().unwrap();
    let bounds = scene.bounds(None).unwrap();
    assert!(bounds.min[0] < -1.5 && bounds.max[0] > 1.5);
    assert!(scene.bounds(Some(0)).unwrap().max[0] < 0.0);
    assert!(scene.bounds(Some(99)).is_none());
    scene.objects.push(Object3d {
        name: "shared".into(),
        ..scene.objects[0].clone()
    });
    scene.validate().unwrap();
    scene.objects[0].mesh_index = 99;
    assert!(scene.validate().is_err());
    scene.meshes[0] = Mesh3d::new(vec![]);
    assert!(scene.validate().is_err());
}

#[test]
fn multimesh_gpu_pixels_match_cpu_and_switch_immediately() {
    let mut scene = scene();
    let mut vp =
        Viewport3d::new(240, 180, &Mesh3d::cube(), 1).expect("第四轮 GPU 验收要求可用适配器");
    vp.set_scene(&scene).unwrap(); // 初始容量 1，两个对象必须自动扩容。
    let camera = Camera3d::orbit([0.0; 3], 0.0, 0.15, 6.0);
    let light = DirectionalLight::default();
    let frame = vp.render_bgra_frame(camera, light, None);
    let mut hits = [0; 2];
    let mut checked = 0;
    for y in (5..175).step_by(3) {
        for x in (5..235).step_by(3) {
            let pixel = frame.buffer().get_pixel(x, y).0;
            if pixel[3] == 0 {
                continue;
            }
            let hit = scene
                .pick(
                    camera
                        .screen_ray([x as f32 + 0.5, y as f32 + 0.5], [240.0, 180.0])
                        .unwrap(),
                )
                .expect("GPU 可见像素应能拾取实际网格");
            hits[hit.instance_index] += 1;
            if hit.instance_index == 0 {
                assert!(pixel[2] > pixel[1]);
            } else {
                assert!(pixel[1] > pixel[2]);
            }
            checked += 1;
        }
    }
    assert!(checked > 50 && hits.iter().all(|n| *n > 10), "{hits:?}");
    scene.objects[0].instance.color = [0.0, 0.0, 1.0, 1.0];
    vp.update_scene_objects(&scene.objects).unwrap();
    let edited = vp.render_bgra_frame(camera, light, None);
    assert_ne!(frame.buffer(), edited.buffer());
    let mut bad_objects = scene.objects.clone();
    bad_objects[0].instance.model[0][0] = f32::NAN;
    assert!(vp.update_scene_objects(&bad_objects).is_err());
    let mut invalid = scene.clone();
    invalid.objects[0].mesh_index = 123;
    assert!(vp.set_scene(&invalid).is_err());
    let preserved = vp.render_bgra_frame(camera, light, None);
    assert_eq!(edited.buffer(), preserved.buffer());
    vp.set_scene(&Scene3d::default()).unwrap();
    assert!(
        vp.render_bgra_frame(camera, light, None)
            .buffer()
            .pixels()
            .all(|p| p.0[3] == 0)
    );
    vp.set_scene(&scene).unwrap();
    assert_eq!(
        vp.render_bgra_frame(camera, light, None).buffer(),
        edited.buffer()
    );
}
