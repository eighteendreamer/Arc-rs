//! 世界：固定步长积分、扫描剪枝宽相、GJK/EPA 窄相、顺序冲量求解。
//!
//! 求解顺序即经典顺序冲量法（Catto）：施加外力 → 求接触 → 迭代求解
//! 法向/摩擦冲量 → 积分位姿 → 休眠判定。参数默认值面向「桌面交互场景」，
//! 不追求极限堆叠精度。

use crate::body::RigidBody;
use crate::gjk::Convex;
use crate::math::Vec3;
use crate::narrow;

/// 一次接触。`normal` 由 `a` 指向 `b`。
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub a: usize,
    pub b: usize,
    pub normal: Vec3,
    pub depth: f32,
    pub point: Vec3,
    normal_impulse: f32,
    tangent_impulse: f32,
    /// 反弹目标速度（接近速度乘以恢复系数）。
    restitution_bias: f32,
    /// `a` 与 `b` 接触点相对质心的位置。
    offset_a: Vec3,
    offset_b: Vec3,
}

/// 一次 `step` 的统计，便于回归与调参。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepStats {
    pub substeps: u32,
    pub pairs: usize,
    pub contacts: usize,
    pub iterations: u32,
}

/// 物理世界。
pub struct PhysicsWorld {
    pub bodies: Vec<RigidBody>,
    pub gravity: Vec3,
    /// 固定子步长：默认 1/120 秒。
    pub fixed_dt: f32,
    pub solver_iterations: u32,
    /// 允许静止物体休眠以省 CPU。
    pub allow_sleep: bool,
    /// 穿透修正系数（Baumgarte），0 表示不做位置纠正。
    pub penetration_beta: f32,
    /// 允许的穿透容差，小于它不再纠正，避免抖动。
    pub penetration_slop: f32,
    pub sleep_threshold: f32,
    pub sleep_delay: f32,
    /// 用 f64 累积，避免长时间运行后 f32 舍入导致丢步。
    accumulator: f64,
    contacts: Vec<Contact>,
    stats: StepStats,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsWorld {
    pub fn new() -> Self {
        Self {
            bodies: Vec::new(),
            gravity: Vec3::new(0.0, -9.81, 0.0),
            fixed_dt: 1.0 / 120.0,
            solver_iterations: 10,
            allow_sleep: true,
            penetration_beta: 0.2,
            penetration_slop: 0.005,
            sleep_threshold: 0.05,
            sleep_delay: 0.5,
            accumulator: 0.0,
            contacts: Vec::new(),
            stats: StepStats::default(),
        }
    }

    /// 加入刚体，返回索引。
    pub fn add_body(&mut self, body: RigidBody) -> usize {
        self.bodies.push(body);
        self.bodies.len() - 1
    }

    pub fn body(&self, index: usize) -> Option<&RigidBody> {
        self.bodies.get(index)
    }

    pub fn body_mut(&mut self, index: usize) -> Option<&mut RigidBody> {
        self.bodies.get_mut(index)
    }

    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }

    pub fn last_stats(&self) -> StepStats {
        self.stats
    }

    /// 推进真实时间：内部按固定步长切分，避免不同帧率下行为漂移。
    pub fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        // 单帧最多补 0.25 秒，防止卡顿后一次补太多子步。
        self.accumulator += f64::from(dt.min(0.25));
        self.stats = StepStats::default();
        let fixed = f64::from(self.fixed_dt);
        let mut guard = 0;
        while self.accumulator >= fixed && guard < 64 {
            self.substep(self.fixed_dt);
            self.accumulator -= fixed;
            self.stats.substeps += 1;
            guard += 1;
        }
    }

    fn substep(&mut self, dt: f32) {
        self.integrate_forces(dt);
        let pairs = self.broad_phase();
        self.stats.pairs = pairs.len();
        self.generate_contacts(&pairs);
        self.stats.contacts = self.contacts.len();
        self.solve_contacts(dt);
        self.stats.iterations = if self.contacts.is_empty() {
            0
        } else {
            self.solver_iterations
        };
        self.integrate_positions(dt);
        if self.allow_sleep {
            let (threshold, delay) = (self.sleep_threshold, self.sleep_delay);
            for body in &mut self.bodies {
                body.update_sleep(dt, threshold, delay);
            }
        }
    }

    fn integrate_forces(&mut self, dt: f32) {
        for body in &mut self.bodies {
            if !body.is_dynamic() || body.sleeping {
                continue;
            }
            body.linear_velocity = body.linear_velocity + self.gravity * dt;
            // 指数式阻尼：dt 越小越接近线性衰减。
            body.linear_velocity = body.linear_velocity / (1.0 + body.linear_damping * dt);
            body.angular_velocity = body.angular_velocity / (1.0 + body.angular_damping * dt);
            body.enforce_constraints();
        }
    }

    /// 扫描剪枝（SAP）：按 AABB 最小 X 排序后只比较可能重叠的邻居。
    fn broad_phase(&self) -> Vec<(usize, usize)> {
        let bounds: Vec<(Vec3, Vec3)> = self.bodies.iter().map(RigidBody::aabb).collect();
        let mut order: Vec<usize> = (0..self.bodies.len()).collect();
        order.sort_by(|a, b| bounds[*a].0.x.total_cmp(&bounds[*b].0.x));
        let mut pairs = Vec::new();
        for i in 0..order.len() {
            let a = order[i];
            for &b in &order[i + 1..] {
                if bounds[b].0.x > bounds[a].1.x {
                    break;
                }
                if bounds[a].0.y > bounds[b].1.y
                    || bounds[b].0.y > bounds[a].1.y
                    || bounds[a].0.z > bounds[b].1.z
                    || bounds[b].0.z > bounds[a].1.z
                {
                    continue;
                }
                // 两个静态/休眠体之间不需要接触。
                let (ba, bb) = (&self.bodies[a], &self.bodies[b]);
                if !ba.is_dynamic() && !bb.is_dynamic() {
                    continue;
                }
                if (ba.sleeping || !ba.is_dynamic()) && (bb.sleeping || !bb.is_dynamic()) {
                    continue;
                }
                pairs.push((a.min(b), a.max(b)));
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }

    fn generate_contacts(&mut self, pairs: &[(usize, usize)]) {
        self.contacts.clear();
        for &(a, b) in pairs {
            let (body_a, body_b) = (&self.bodies[a], &self.bodies[b]);
            // 休眠体与运动体的接触需要唤醒，避免穿过去。
            let awake_speed = if body_a.sleeping {
                body_b.speed()
            } else if body_b.sleeping {
                body_a.speed()
            } else {
                0.0
            };
            let convex_a = Convex::new(&body_a.shape, body_a.position, body_a.rotation);
            let convex_b = Convex::new(&body_b.shape, body_b.position, body_b.rotation);
            let hit = if body_a.planar_z.is_some() && body_b.planar_z.is_some() {
                narrow::planar_contact(&convex_a, &convex_b)
            } else {
                narrow::contact(&convex_a, &convex_b)
            };
            let Some(hit) = hit else { continue };
            if !hit.normal.is_finite() || !hit.point.is_finite() || hit.depth <= 0.0 {
                continue;
            }
            let offset_a = hit.point - body_a.position;
            let offset_b = hit.point - body_b.position;
            let relative = body_b.velocity_at(offset_b) - body_a.velocity_at(offset_a);
            let approach = relative.dot(hit.normal);
            // 低速接触不反弹，避免静置时永远抖动。
            let restitution = body_a.restitution.max(body_b.restitution);
            let restitution_bias = if approach < -1.0 {
                -restitution * approach
            } else {
                0.0
            };
            self.contacts.push(Contact {
                a,
                b,
                normal: hit.normal,
                depth: hit.depth,
                point: hit.point,
                normal_impulse: 0.0,
                tangent_impulse: 0.0,
                restitution_bias,
                offset_a,
                offset_b,
            });
            // 休眠体被快速物体撞到时必须醒来，否则会像静态地面一样挡住对方。
            if awake_speed > 0.5 {
                self.bodies[a].wake();
                self.bodies[b].wake();
            }
        }
    }

    fn solve_contacts(&mut self, dt: f32) {
        if self.contacts.is_empty() {
            return;
        }
        let beta = self.penetration_beta;
        let slop = self.penetration_slop;
        for _ in 0..self.solver_iterations {
            for index in 0..self.contacts.len() {
                let contact = self.contacts[index];
                let (a, b) = (contact.a, contact.b);
                // 接触对恒按 (min, max) 存储，可直接切成两段互不重叠的切片。
                let (left, right) = self.bodies.split_at_mut(b);
                let body_a = &mut left[a];
                let body_b = &mut right[0];

                let inv_ia = body_a.world_inv_inertia();
                let inv_ib = body_b.world_inv_inertia();
                let normal = contact.normal;
                let relative =
                    body_b.velocity_at(contact.offset_b) - body_a.velocity_at(contact.offset_a);
                let normal_speed = relative.dot(normal);

                let angular_a = inv_ia.mul_vec3(contact.offset_a.cross(normal));
                let angular_b = inv_ib.mul_vec3(contact.offset_b.cross(normal));
                let effective = body_a.inv_mass
                    + body_b.inv_mass
                    + normal.dot(angular_a.cross(contact.offset_a))
                    + normal.dot(angular_b.cross(contact.offset_b));
                if effective <= 1e-9 {
                    continue;
                }
                // 穿透修正：把重叠量转成目标分离速度。
                let bias = if beta > 0.0 {
                    beta / dt * (contact.depth - slop).max(0.0)
                } else {
                    0.0
                };
                let target = -normal_speed + bias + contact.restitution_bias;
                let lambda = target / effective;
                let accumulated = (contact.normal_impulse + lambda).max(0.0);
                let applied = accumulated - contact.normal_impulse;

                // 摩擦：切向冲量受法向冲量上限约束（库仑锥）。
                let tangent = (relative - normal * normal_speed).normalize();
                let mut friction_applied = Vec3::ZERO;
                if tangent != Vec3::ZERO {
                    let angular_ta = inv_ia.mul_vec3(contact.offset_a.cross(tangent));
                    let angular_tb = inv_ib.mul_vec3(contact.offset_b.cross(tangent));
                    let effective_t = body_a.inv_mass
                        + body_b.inv_mass
                        + tangent.dot(angular_ta.cross(contact.offset_a))
                        + tangent.dot(angular_tb.cross(contact.offset_b));
                    if effective_t > 1e-9 {
                        let lambda_t = -relative.dot(tangent) / effective_t;
                        let limit = body_a.friction.max(body_b.friction) * accumulated;
                        let accumulated_t =
                            (contact.tangent_impulse + lambda_t).clamp(-limit, limit);
                        friction_applied = tangent * (accumulated_t - contact.tangent_impulse);
                        self.contacts[index].tangent_impulse = accumulated_t;
                    }
                }
                self.contacts[index].normal_impulse = accumulated;

                let impulse = normal * applied;
                if body_a.is_dynamic() {
                    body_a.linear_velocity = body_a.linear_velocity - impulse * body_a.inv_mass;
                    body_a.angular_velocity = body_a.angular_velocity
                        - inv_ia.mul_vec3(contact.offset_a.cross(impulse))
                        - inv_ia.mul_vec3(contact.offset_a.cross(friction_applied));
                }
                if body_b.is_dynamic() {
                    body_b.linear_velocity = body_b.linear_velocity + impulse * body_b.inv_mass;
                    body_b.angular_velocity = body_b.angular_velocity
                        + inv_ib.mul_vec3(contact.offset_b.cross(impulse))
                        + inv_ib.mul_vec3(contact.offset_b.cross(friction_applied));
                }
            }
        }
    }

    fn integrate_positions(&mut self, dt: f32) {
        for body in &mut self.bodies {
            if !body.is_dynamic() || body.sleeping {
                continue;
            }
            if !body.linear_velocity.is_finite() || !body.angular_velocity.is_finite() {
                // 数值爆炸时直接归零，避免 NaN 污染整场模拟。
                body.linear_velocity = Vec3::ZERO;
                body.angular_velocity = Vec3::ZERO;
                continue;
            }
            body.position = body.position + body.linear_velocity * dt;
            body.rotation = body.rotation.integrate(body.angular_velocity, dt);
            body.enforce_constraints();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::Shape;

    fn ground(world: &mut PhysicsWorld) -> usize {
        let mut body = RigidBody::fixed(Shape::cuboid(Vec3::new(10.0, 0.5, 10.0)));
        body.position = Vec3::new(0.0, -0.5, 0.0);
        world.add_body(body)
    }

    #[test]
    fn planar_labels_collide_without_depth_escape_or_rotation() {
        let mut world = PhysicsWorld::new();
        world.gravity = Vec3::new(0.0, 0.0, 20.0);
        world.allow_sleep = false;
        let make = |x, vx| {
            RigidBody::dynamic(Shape::cuboid(Vec3::new(40.0, 17.0, 0.5)), 1.0)
                .at(Vec3::new(x, 0.0, 0.0))
                .with_velocity(Vec3::new(vx, 0.0, 10.0), Vec3::Y)
                .with_material(0.0, 0.55)
                .planar(0.0)
        };
        let a = world.add_body(make(-70.0, 80.0));
        let b = world.add_body(make(70.0, -80.0));
        for _ in 0..120 {
            world.step(1.0 / 120.0);
        }
        assert!(world.bodies[a].linear_velocity.x < 0.0);
        assert!(world.bodies[b].linear_velocity.x > 0.0);
        for body in &world.bodies {
            assert_eq!(body.position.z, 0.0);
            assert_eq!(body.angular_velocity, Vec3::ZERO);
            assert_eq!(body.rotation, crate::Quat::IDENTITY);
        }
    }

    #[test]
    fn planar_label_bounces_off_fixed_wall() {
        let mut world = PhysicsWorld::new();
        world.gravity = Vec3::ZERO;
        world.allow_sleep = false;
        world.add_body(
            RigidBody::fixed(Shape::cuboid(Vec3::new(10.0, 200.0, 1.0)))
                .at(Vec3::new(100.0, 0.0, 0.0))
                .planar(0.0),
        );
        let label = world.add_body(
            RigidBody::dynamic(Shape::cuboid(Vec3::new(30.0, 17.0, 0.5)), 1.0)
                .with_velocity(Vec3::new(200.0, 0.0, 0.0), Vec3::ZERO)
                .with_material(0.0, 0.55)
                .planar(0.0),
        );
        for _ in 0..120 {
            world.step(1.0 / 120.0);
            assert!(world.bodies[label].position.x < 62.0);
        }
        assert!(world.bodies[label].linear_velocity.x < 0.0);
    }

    #[test]
    fn planar_acceleration_and_impulses_obey_constraints() {
        let mut body = RigidBody::dynamic(Shape::cube(1.0), 2.0).planar(3.0);
        body.accelerate(Vec3::new(4.0, 6.0, 8.0), 0.5);
        body.apply_impulse(Vec3::new(2.0, 0.0, 20.0), Vec3::Y);
        assert_eq!(body.linear_velocity, Vec3::new(3.0, 3.0, 0.0));
        assert_eq!(body.angular_velocity, Vec3::ZERO);
        assert_eq!(body.position.z, 3.0);
    }

    #[test]
    fn sphere_settles_on_ground() {
        let mut world = PhysicsWorld::new();
        let ground_index = ground(&mut world);
        let ball = world
            .add_body(RigidBody::dynamic(Shape::sphere(0.5), 1.0).at(Vec3::new(0.0, 3.0, 0.0)));
        for _ in 0..240 {
            world.step(1.0 / 120.0);
        }
        let body = &world.bodies[ball];
        assert!(
            (body.position.y - 0.5).abs() < 0.05,
            "球应停在地面上，实际 y = {}",
            body.position.y
        );
        assert!(body.speed() < 0.2, "静止后速度应很小：{}", body.speed());
        assert!(
            world.bodies[ground_index].position.y == -0.5,
            "地面不应移动"
        );
    }

    #[test]
    fn head_on_collision_conserves_momentum() {
        let mut world = PhysicsWorld::new();
        world.gravity = Vec3::ZERO;
        let a = world.add_body(
            RigidBody::dynamic(Shape::sphere(0.5), 1.0)
                .at(Vec3::new(-2.0, 0.0, 0.0))
                .with_velocity(Vec3::new(2.0, 0.0, 0.0), Vec3::ZERO)
                .with_material(0.0, 0.5),
        );
        let b = world.add_body(
            RigidBody::dynamic(Shape::sphere(0.5), 1.0)
                .at(Vec3::new(2.0, 0.0, 0.0))
                .with_velocity(Vec3::new(-2.0, 0.0, 0.0), Vec3::ZERO)
                .with_material(0.0, 0.5),
        );
        let before = world.bodies[a].linear_velocity.x + world.bodies[b].linear_velocity.x;
        for _ in 0..240 {
            world.step(1.0 / 120.0);
        }
        let total = world.bodies[a].linear_velocity.x + world.bodies[b].linear_velocity.x;
        assert!(
            (total - before).abs() < 1e-3,
            "动量应守恒：{before} -> {total}"
        );
        // 等质量弹性碰撞后速度交换。
        assert!(
            world.bodies[a].linear_velocity.x < -0.5,
            "A 应被弹回：{}",
            world.bodies[a].linear_velocity.x
        );
        assert!(world.bodies[b].linear_velocity.x > 0.5);
    }

    #[test]
    fn sleeping_bodies_stop_and_can_be_woken() {
        let mut world = PhysicsWorld::new();
        ground(&mut world);
        let ball = world
            .add_body(RigidBody::dynamic(Shape::sphere(0.5), 1.0).at(Vec3::new(0.0, 1.0, 0.0)));
        for _ in 0..600 {
            world.step(1.0 / 120.0);
        }
        assert!(world.bodies[ball].sleeping, "静止后应进入休眠");
        let resting = world.bodies[ball].position;
        world.bodies[ball].wake();
        world.bodies[ball].linear_velocity = Vec3::new(0.0, 3.0, 0.0);
        let mut peak = resting.y;
        for _ in 0..120 {
            world.step(1.0 / 120.0);
            peak = peak.max(world.bodies[ball].position.y);
        }
        // 1 秒内先上升到约 0.9 米再落回，因此看峰值而不是末值。
        assert!(
            peak > resting.y + 0.2,
            "唤醒后应能继续运动：{} -> {peak}",
            resting.y
        );
    }

    #[test]
    fn identical_inputs_produce_identical_state() {
        let run = || {
            let mut world = PhysicsWorld::new();
            ground(&mut world);
            for i in 0..3 {
                world.add_body(RigidBody::dynamic(Shape::sphere(0.3), 1.0).at(Vec3::new(
                    i as f32 * 0.2,
                    2.0 + i as f32 * 0.4,
                    0.0,
                )));
            }
            for _ in 0..180 {
                world.step(1.0 / 120.0);
            }
            world
                .bodies
                .iter()
                .map(|body| body.position.to_array())
                .collect::<Vec<_>>()
        };
        assert_eq!(run(), run(), "固定步长下结果必须可复现");
    }
}
