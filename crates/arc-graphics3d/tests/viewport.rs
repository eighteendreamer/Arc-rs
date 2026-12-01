//! Viewport3d 上屏通道诊断：确认 Bgra8Unorm 离屏渲染确实产出可见像素。

use arc_graphics3d::{Camera3d, DirectionalLight, Instance3d, Mesh3d, Viewport3d};

#[test]
fn viewport_produces_visible_pixels() {
    let Some(mut vp) = Viewport3d::new(320, 240, &Mesh3d::cube(), 4) else {
        eprintln!("跳过：无可用 GPU 适配器");
        return;
    };
    let instances = vec![Instance3d::trs(
        [0.0, 0.3, 0.0],
        0.3,
        0.0,
        [1.0, 1.0, 1.0],
        [0.22, 0.50, 0.94, 1.0],
    )];
    let camera = Camera3d::orbit([0.0, 0.3, 0.0], 0.6, 0.42, 6.5);
    // 首次真实渲染；第二次必须命中同一状态缓存。
    let warm = vp.render_bgra_frame(camera, DirectionalLight::default(), Some(&instances));
    let frame = vp.render_bgra_frame(camera, DirectionalLight::default(), None);
    assert_eq!(vp.rendered_frames(), 1, "相同视图必须复用回读");
    let first = vp.render_bgra(camera, DirectionalLight::default(), None).0;
    let cache_started = std::time::Instant::now();
    for _ in 0..200 {
        let next = vp.render_bgra(camera, DirectionalLight::default(), None).0;
        assert!(
            std::sync::Arc::ptr_eq(&first, &next),
            "静态查询不能复制整帧"
        );
    }
    println!(
        "静态视图 200 次查询耗时 {:?}，GPU渲染总数 {}",
        cache_started.elapsed(),
        vp.rendered_frames()
    );
    assert_eq!(vp.rendered_frames(), 1);
    let mut warm_colored = 0;
    let mut colored = 0;
    for p in warm.buffer().pixels() {
        if p.0[3] > 0 && (p.0[0] > 10 || p.0[1] > 10 || p.0[2] > 10) {
            warm_colored += 1;
        }
    }
    for p in frame.buffer().pixels() {
        if p.0[3] > 0 && (p.0[0] > 10 || p.0[1] > 10 || p.0[2] > 10) {
            colored += 1;
        }
    }
    println!(
        "预热帧可见像素 {warm_colored}，第二帧可见像素 {colored} / {}",
        320 * 240
    );
    assert!(colored > 500, "视口应产出可见立方体像素，实际 {colored}");
    // 单次编辑必须立即显示新状态，不能等待下一次输入刷新上一帧信箱。
    let gold = [Instance3d {
        color: [1.0, 0.82, 0.20, 1.0],
        ..instances[0]
    }];
    let selected = vp.render_bgra_frame(camera, DirectionalLight::default(), Some(&gold));
    assert_ne!(
        frame.buffer(),
        selected.buffer(),
        "选中颜色须在本次绘制可见"
    );
    let moved_camera = Camera3d::orbit([0.0, 0.3, 0.0], 1.2, 0.42, 6.5);
    let moved = vp.render_bgra_frame(moved_camera, DirectionalLight::default(), None);
    assert_ne!(selected.buffer(), moved.buffer(), "相机变化不能滞后一帧");
    let empty = vp.render_bgra_frame(moved_camera, DirectionalLight::default(), Some(&[]));
    assert!(empty.buffer().pixels().all(|p| p.0[3] == 0));
    assert_eq!(vp.rendered_frames(), 4);
    vp.set_clear([0.2, 0.3, 0.4]);
    vp.render_bgra_frame(moved_camera, DirectionalLight::default(), None);
    assert_eq!(vp.rendered_frames(), 5, "背景变化须失效");
    assert!(vp.resize(321, 241));
    let resized = vp.render_bgra_frame(moved_camera, DirectionalLight::default(), None);
    assert_eq!(resized.buffer().dimensions(), (321, 241));
    assert_eq!(vp.rendered_frames(), 6, "尺寸变化须失效并重建回读缓冲");
}
