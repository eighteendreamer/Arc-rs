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
    // 预热帧 + 第二帧：模拟面板的异步回读节奏。
    let warm = vp.render_bgra_frame(camera, DirectionalLight::default(), Some(&instances));
    let frame = vp.render_bgra_frame(camera, DirectionalLight::default(), None);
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
}
