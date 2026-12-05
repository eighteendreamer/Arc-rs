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

/// 外部 OBJ 实测，不下载、不内嵌第三方资源；由调用方显式提供模型与产物目录。
/// ARC_GRAPHICS3D_OBJ_PATH=<model.obj> ARC_GRAPHICS3D_RENDER_DIR=<existing-dir>
/// cargo test -p arc-graphics3d --test resources external_obj_gpu_acceptance -- --ignored --nocapture
#[test]
#[ignore = "需要显式提供本地 OBJ 文件和 GPU，仅用于手动验收"]
fn external_obj_gpu_acceptance() {
    use std::{fmt::Write as _, path::PathBuf, sync::Arc, time::Instant};

    const WIDTH: u32 = 960;
    const HEIGHT: u32 = 720;
    let input = PathBuf::from(std::env::var_os("ARC_GRAPHICS3D_OBJ_PATH").expect("请设置模型路径"));
    let output =
        PathBuf::from(std::env::var_os("ARC_GRAPHICS3D_RENDER_DIR").expect("请设置产物目录"));
    assert!(output.is_dir(), "产物目录必须已存在");
    let source = std::fs::read_to_string(&input).expect("读取 OBJ");
    let start = Instant::now();
    let parts = parse_obj(&source).expect("现有 OBJ 解析器必须能直接解析原始文件");
    let parse_time = start.elapsed();
    let objects = parts
        .iter()
        .enumerate()
        .map(|(mesh_index, part)| Object3d {
            name: part.name.clone(),
            mesh_index,
            instance: Instance3d::trs([0.0; 3], 0.0, 0.0, [1.0; 3], [0.72, 0.78, 0.88, 1.0]),
        })
        .collect();
    let scene = Scene3d {
        meshes: parts.into_iter().map(|part| part.mesh).collect(),
        objects,
    };
    scene.validate().expect("场景几何校验");
    let triangles: usize = scene.meshes.iter().map(Mesh3d::triangle_count).sum();
    let vertices: usize = scene.meshes.iter().map(|mesh| mesh.vertices.len()).sum();
    let source_vertices = source.lines().filter(|line| line.starts_with("v ")).count();
    let explicit_normals = source
        .lines()
        .filter(|line| line.starts_with("vn "))
        .count();
    let bounds = scene.bounds(None).expect("模型包围盒");
    let start = Instant::now();
    for mesh in &scene.meshes {
        let _ = mesh.bvh();
    }
    let bvh_time = start.elapsed();
    let start = Instant::now();
    let mut viewport = Viewport3d::new(WIDTH, HEIGHT, &scene.meshes[0], scene.objects.len())
        .expect("验收要求真实 GPU 适配器，不允许静默跳过");
    viewport.set_scene(&scene).expect("上传原始模型");
    let setup_time = start.elapsed();
    let light = DirectionalLight::default();
    let camera_at = |yaw, pitch| {
        Camera3d::orbit(bounds.center(), yaw, pitch, 1.0)
            .frame_bounds(bounds, WIDTH as f32 / HEIGHT as f32)
            .expect("自动取景")
    };
    let mut sheet = image::RgbaImage::new(WIDTH * 2, HEIGHT * 2);
    let mut report = format!(
        "Input: {}\nBytes: {}\nSource positions: {source_vertices}\nExplicit normals: {explicit_normals}\nMeshes: {}\nTriangles: {triangles}\nIndexed render vertices: {vertices}\nResolution: {WIDTH}x{HEIGHT}\nParse: {:.3} ms\nBVH build: {:.3} ms\nGPU setup and upload: {:.3} ms\n",
        input.display(),
        source.len(),
        scene.meshes.len(),
        parse_time.as_secs_f64() * 1000.0,
        bvh_time.as_secs_f64() * 1000.0,
        setup_time.as_secs_f64() * 1000.0,
    );
    for (index, (name, yaw, pitch)) in [
        ("front", 0.0, 0.12),
        ("three-quarter", -0.65, 0.22),
        ("side", -std::f32::consts::FRAC_PI_2, 0.15),
        ("back", std::f32::consts::PI, 0.18),
    ]
    .into_iter()
    .enumerate()
    {
        let camera = camera_at(yaw, pitch);
        let start = Instant::now();
        let frame = viewport.render_bgra_frame(camera, light, None);
        let elapsed = start.elapsed();
        let image = frame.buffer();
        let visible = image.pixels().filter(|pixel| pixel.0[3] > 0).count();
        assert!(visible > 1000, "{name} 不得为空帧");
        let mut checked = 0;
        let pick_start = Instant::now();
        for y in (12..HEIGHT - 12).step_by(24) {
            for x in (12..WIDTH - 12).step_by(24) {
                // 排除轮廓边缘，避免光栅覆盖规则与射线浮点误差影响验收。
                if [(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                    .iter()
                    .all(|&(x, y)| image.get_pixel(x, y).0[3] == 255)
                {
                    let ray = camera
                        .screen_ray(
                            [x as f32 + 0.5, y as f32 + 0.5],
                            [WIDTH as f32, HEIGHT as f32],
                        )
                        .unwrap();
                    assert!(
                        scene.pick(ray).is_some(),
                        "{name} GPU可见像素必须可拾取 ({x},{y})"
                    );
                    checked += 1;
                }
            }
        }
        let pick_time = pick_start.elapsed();
        assert!(checked > 10, "{name} 拾取样本不足");
        let rgba = image::RgbaImage::from_fn(WIDTH, HEIGHT, |x, y| {
            let [b, g, r, a] = image.get_pixel(x, y).0;
            let background = [19u8, 24, 33];
            image::Rgba(if a == 0 {
                [background[0], background[1], background[2], 255]
            } else {
                [r, g, b, 255]
            })
        });
        rgba.save(output.join(format!("model-{name}.png")))
            .expect("保存真实渲染图");
        image::imageops::replace(
            &mut sheet,
            &rgba,
            (index as i64 % 2) * WIDTH as i64,
            (index as i64 / 2) * HEIGHT as i64,
        );
        writeln!(report, "View {name}: {visible} visible pixels; render+readback+pack {:.3} ms; {checked} visible-pixel picks passed in {:.3} ms",
            elapsed.as_secs_f64() * 1000.0, pick_time.as_secs_f64() * 1000.0).unwrap();
    }
    sheet
        .save(output.join("model-contact-sheet.png"))
        .expect("保存四视图");

    // 连续改变相机，测量含同步 GPU 回读的实际通道，而不是静态缓存命中。
    let mut frame_ms = Vec::new();
    for frame in 0..48 {
        let camera = camera_at(frame as f32 * std::f32::consts::TAU / 48.0, 0.18);
        let start = Instant::now();
        std::hint::black_box(viewport.render_bgra_frame(camera, light, None));
        frame_ms.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let mean = frame_ms.iter().sum::<f64>() / frame_ms.len() as f64;
    frame_ms.sort_by(f64::total_cmp);
    writeln!(report, "48 changing-camera frames (wall time, GPU+readback+CPU pack, not GPU-only): mean {mean:.3} ms; median {:.3} ms; p95 {:.3} ms; max {:.3} ms",
        frame_ms[frame_ms.len() / 2], frame_ms[(frame_ms.len() * 95).div_ceil(100) - 1], frame_ms.last().unwrap()).unwrap();

    let camera = camera_at(0.0, 0.12);
    let first = viewport.render_bgra(camera, light, None).0;
    let rendered = viewport.rendered_frames();
    let start = Instant::now();
    for _ in 0..100 {
        let cached = viewport.render_bgra(camera, light, None).0;
        assert!(Arc::ptr_eq(&first, &cached), "静态画面必须复用同一缓存");
    }
    assert_eq!(rendered, viewport.rendered_frames(), "缓存命中不得重复渲染");
    writeln!(
        report,
        "100 unchanged frames: same Arc, no extra GPU renders; {:.3} ms total",
        start.elapsed().as_secs_f64() * 1000.0
    )
    .unwrap();
    std::fs::write(output.join("render-results.txt"), &report).expect("保存实测数据");
    println!("{report}");
}
