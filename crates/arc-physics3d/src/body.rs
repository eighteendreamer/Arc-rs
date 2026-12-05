//! 刚体：位姿、速度、质量属性与冲量接口。

use crate::math::{Mat3, Quat, Vec3};
use crate::shape::Shape;

/// 单个刚体。`inv_mass == 0` 表示静态（无限质量）。
#[derive(Clone, Debug)]
pub struct RigidBody {
    pub shape: Shape,
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    /// 质量倒数；静态刚体为 0。
    pub inv_mass: f32,
    /// 局部空间惯性张量倒数（对角）。
    pub inv_inertia_local: Vec3,
    pub restitution: f32,
    pub friction: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub sleeping: bool,
    /// 平面 UI 刚体的固定 Z；接触法线只在 XY 平面内求解。
    pub planar_z: Option<f32>,
    /// 锁定所有旋转，但保留创建时的视觉倾角。
    pub rotation_locked: bool,
    sleep_timer: f32,
}

impl RigidBody {
    /// 动态刚体；质量小于等于 0 时退化为静态，避免除零。
    pub fn dynamic(shape: Shape, mass: f32) -> Self {
        if !mass.is_finite() || mass <= 0.0 {
            return Self::fixed(shape);
        }
        let inertia = shape.unit_inertia_diagonal() * mass;
        Self {
            shape,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            inv_mass: 1.0 / mass,
            inv_inertia_local: Vec3::new(invert(inertia.x), invert(inertia.y), invert(inertia.z)),
            restitution: 0.2,
            friction: 0.6,
            linear_damping: 0.05,
            angular_damping: 0.1,
            sleeping: false,
            planar_z: None,
            rotation_locked: false,
            sleep_timer: 0.0,
        }
    }

    /// 静态刚体：参与碰撞，但不会被冲量推动。
    pub fn fixed(shape: Shape) -> Self {
        Self {
            shape,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            inv_mass: 0.0,
            inv_inertia_local: Vec3::ZERO,
            restitution: 0.0,
            friction: 0.8,
            linear_damping: 0.0,
            angular_damping: 0.0,
            sleeping: true,
            planar_z: None,
            rotation_locked: false,
            sleep_timer: f32::INFINITY,
        }
    }

    pub fn at(mut self, position: Vec3) -> Self {
        self.position = position;
        self
    }

    pub fn with_velocity(mut self, linear: Vec3, angular: Vec3) -> Self {
        self.linear_velocity = linear;
        self.angular_velocity = angular;
        self
    }

    pub fn with_material(mut self, friction: f32, restitution: f32) -> Self {
        self.friction = friction.clamp(0.0, 2.0);
        self.restitution = restitution.clamp(0.0, 1.0);
        self
    }

    /// 约束到 XY 平面并锁定旋转，适用于可拖拽标签、卡片等 UI 刚体。
    pub fn planar(mut self, z: f32) -> Self {
        let z = if z.is_finite() { z } else { 0.0 };
        self.planar_z = Some(z);
        self.rotation_locked = true;
        self.position.z = z;
        self.linear_velocity.z = 0.0;
        self.angular_velocity = Vec3::ZERO;
        self
    }

    /// 施加质心加速度；调用方以真实秒数传入时间，避免与质量耦合。
    pub fn accelerate(&mut self, acceleration: Vec3, dt: f32) {
        if self.is_dynamic() && acceleration.is_finite() && dt.is_finite() && dt > 0.0 {
            self.wake();
            self.linear_velocity = self.linear_velocity + acceleration * dt;
            self.enforce_constraints();
        }
    }

    pub(crate) fn enforce_constraints(&mut self) {
        if let Some(z) = self.planar_z {
            self.position.z = z;
            self.linear_velocity.z = 0.0;
        }
        if self.rotation_locked {
            self.angular_velocity = Vec3::ZERO;
        }
    }

    pub fn is_dynamic(&self) -> bool {
        self.inv_mass > 0.0
    }

    /// 世界空间逆惯性张量：`R · diag(inv_I_local) · Rᵀ`。
    pub fn world_inv_inertia(&self) -> Mat3 {
        if self.rotation_locked {
            return Mat3::from_diagonal(Vec3::ZERO);
        }
        let rotation = self.rotation.to_matrix();
        rotation
            .mul_mat3(Mat3::from_diagonal(self.inv_inertia_local))
            .mul_mat3(rotation.transpose())
    }

    /// 施加冲量：线性速度与角速度同时更新。
    pub fn apply_impulse(&mut self, impulse: Vec3, r: Vec3) {
        if !self.is_dynamic() {
            return;
        }
        self.wake();
        self.linear_velocity = self.linear_velocity + impulse * self.inv_mass;
        self.angular_velocity =
            self.angular_velocity + self.world_inv_inertia().mul_vec3(r.cross(impulse));
        self.enforce_constraints();
    }

    /// 接触点相对速度：`v + ω × r`。
    pub fn velocity_at(&self, r: Vec3) -> Vec3 {
        self.linear_velocity + self.angular_velocity.cross(r)
    }

    /// 世界空间 AABB：用旋转后的半尺寸包住局部盒（凸包同样适用）。
    pub fn aabb(&self) -> (Vec3, Vec3) {
        let (min, max) = self.shape.local_bounds();
        let half = (max - min) * 0.5;
        let center = (max + min) * 0.5;
        let matrix = self.rotation.to_matrix();
        // |R| · half：与旋转方向无关的保守包围。
        let absolute = Mat3::from_columns(
            matrix.columns[0].abs(),
            matrix.columns[1].abs(),
            matrix.columns[2].abs(),
        );
        let extent = absolute.mul_vec3(half);
        let center = self.position + self.rotation.rotate(center);
        (center - extent, center + extent)
    }

    pub fn wake(&mut self) {
        if self.is_dynamic() {
            self.sleeping = false;
            self.sleep_timer = 0.0;
        }
    }

    /// 休眠累积；速度持续低于阈值一段时间后停止积分。
    pub(crate) fn update_sleep(&mut self, dt: f32, threshold: f32, delay: f32) {
        if !self.is_dynamic() {
            return;
        }
        let motion = self.linear_velocity.length_squared() + self.angular_velocity.length_squared();
        if motion < threshold * threshold {
            self.sleep_timer += dt;
            if self.sleep_timer >= delay {
                self.sleeping = true;
                self.linear_velocity = Vec3::ZERO;
                self.angular_velocity = Vec3::ZERO;
            }
        } else {
            self.sleeping = false;
            self.sleep_timer = 0.0;
        }
    }

    pub fn speed(&self) -> f32 {
        self.linear_velocity.length()
    }
}

fn invert(value: f32) -> f32 {
    if value > 1e-9 && value.is_finite() {
        1.0 / value
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_body_ignores_impulses() {
        let mut body = RigidBody::fixed(Shape::cube(1.0));
        body.apply_impulse(Vec3::new(100.0, 0.0, 0.0), Vec3::Y);
        assert_eq!(body.linear_velocity, Vec3::ZERO);
        assert_eq!(body.angular_velocity, Vec3::ZERO);
    }

    #[test]
    fn impulse_changes_linear_and_angular_velocity() {
        let mut body = RigidBody::dynamic(Shape::cube(0.5), 2.0);
        body.apply_impulse(Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.5, 0.0, 0.0));
        assert!((body.linear_velocity.y - 2.0).abs() < 1e-5);
        assert!(body.angular_velocity.z.abs() > 1e-3);
    }

    #[test]
    fn zero_mass_becomes_static() {
        let body = RigidBody::dynamic(Shape::sphere(1.0), 0.0);
        assert!(!body.is_dynamic());
    }

    #[test]
    fn rotated_aabb_covers_corners() {
        let mut body = RigidBody::dynamic(Shape::cuboid(Vec3::new(1.0, 0.5, 0.25)), 1.0);
        body.rotation = Quat::from_axis_angle(Vec3::Y, std::f32::consts::FRAC_PI_4);
        let (_min, max) = body.aabb();
        // 绕 Y 旋转 45° 后，XZ 半宽为 (1 + 0.25)/√2 ≈ 0.884。
        assert!((max.x - 0.884).abs() < 0.02, "{max:?}");
        assert!((max.y - 0.5).abs() < 1e-5);
    }
}
