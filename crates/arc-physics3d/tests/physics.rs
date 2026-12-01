//! 物理世界端到端场景：落地、堆叠、宽相筛选、数值健壮性。

use arc_physics3d::{PhysicsWorld, RigidBody, Shape, Vec3};

fn ground() -> RigidBody {
    let mut body = RigidBody::fixed(Shape::cuboid(Vec3::new(10.0, 0.5, 10.0)));
    body.position = Vec3::new(0.0, -0.5, 0.0);
    body
}

fn run(world: &mut PhysicsWorld, seconds: f32) {
    let steps = (seconds * 120.0) as usize;
    for _ in 0..steps {
        world.step(1.0 / 120.0);
    }
}

#[test]
fn box_rests_on_ground_without_sinking() {
    let mut world = PhysicsWorld::new();
    world.add_body(ground());
    let cube =
        world.add_body(RigidBody::dynamic(Shape::cube(0.5), 1.0).at(Vec3::new(0.0, 2.0, 0.0)));
    run(&mut world, 2.0);
    let body = &world.bodies[cube];
    assert!(body.position.is_finite());
    assert!(
        (body.position.y - 0.5).abs() < 0.1,
        "盒应停在地面上，实际 y = {}",
        body.position.y
    );
    assert!(body.speed() < 0.3, "静止后速度应很小：{}", body.speed());
}

#[test]
fn two_boxes_do_not_fall_through_each_other() {
    let mut world = PhysicsWorld::new();
    world.add_body(ground());
    let lower =
        world.add_body(RigidBody::dynamic(Shape::cube(0.5), 1.0).at(Vec3::new(0.0, 0.5, 0.0)));
    let upper =
        world.add_body(RigidBody::dynamic(Shape::cube(0.5), 1.0).at(Vec3::new(0.0, 2.6, 0.0)));
    run(&mut world, 3.0);
    let (a, b) = (&world.bodies[lower], &world.bodies[upper]);
    assert!(a.position.is_finite() && b.position.is_finite());
    assert!(a.position.y > 0.2, "下层盒被压穿：{}", a.position.y);
    assert!(b.position.y > a.position.y + 0.5, "上层盒应停在上方");
}

#[test]
fn broad_phase_skips_distant_bodies() {
    let mut world = PhysicsWorld::new();
    for i in 0..3 {
        world.add_body(RigidBody::dynamic(Shape::sphere(0.5), 1.0).at(Vec3::new(
            i as f32 * 20.0,
            5.0,
            0.0,
        )));
    }
    world.step(1.0 / 120.0);
    let stats = world.last_stats();
    assert_eq!(stats.pairs, 0, "相距 20 米的物体不应产生候选对");
    assert_eq!(stats.contacts, 0);
    assert_eq!(stats.substeps, 1);
}

#[test]
fn overlapping_bodies_produce_one_contact() {
    let mut world = PhysicsWorld::new();
    world.gravity = Vec3::ZERO;
    world.add_body(RigidBody::dynamic(Shape::sphere(0.5), 1.0).at(Vec3::new(-0.3, 0.0, 0.0)));
    world.add_body(RigidBody::dynamic(Shape::sphere(0.5), 1.0).at(Vec3::new(0.3, 0.0, 0.0)));
    world.step(1.0 / 120.0);
    let stats = world.last_stats();
    assert_eq!(stats.pairs, 1);
    assert_eq!(stats.contacts, 1);
    assert!(world.contacts()[0].depth > 0.0);
}

#[test]
fn large_step_is_split_into_fixed_substeps() {
    let mut world = PhysicsWorld::new();
    world.add_body(RigidBody::dynamic(Shape::sphere(0.5), 1.0).at(Vec3::new(0.0, 10.0, 0.0)));
    world.step(0.25);
    // 0.25 秒按 1/120 切分约 30 个子步；f32 的 1/120 略大于真实值，允许 29。
    let substeps = world.last_stats().substeps;
    assert!((29..=30).contains(&substeps), "子步数 {substeps}");
    assert!(world.bodies[0].position.is_finite());
}

#[test]
fn pathological_velocity_does_not_produce_nan() {
    let mut world = PhysicsWorld::new();
    world.add_body(ground());
    let body = world.add_body(
        RigidBody::dynamic(Shape::sphere(0.5), 1.0)
            .at(Vec3::new(0.0, 1.0, 0.0))
            .with_velocity(Vec3::new(1e9, -1e9, 0.0), Vec3::splat(1e9)),
    );
    for _ in 0..120 {
        world.step(1.0 / 120.0);
    }
    let body = &world.bodies[body];
    assert!(body.position.is_finite(), "{:?}", body.position);
    assert!(body.linear_velocity.is_finite());
    assert!(body.angular_velocity.is_finite());
}
