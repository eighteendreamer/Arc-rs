//! 物理所需的最小线性代数：三维向量、四元数与 3×3 矩阵。

use std::ops::{Add, Div, Mul, Neg, Sub};

/// 三维向量。物理量（速度、冲量、法线）统一用它，避免与渲染层的 `[f32; 3]` 耦合。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub const fn splat(value: f32) -> Self {
        Self::new(value, value, value)
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// 零向量返回零向量，避免产生 NaN。
    pub fn normalize(self) -> Self {
        let length = self.length();
        if length > 1e-12 && length.is_finite() {
            self / length
        } else {
            Self::ZERO
        }
    }

    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs())
    }

    pub fn min(self, other: Self) -> Self {
        Self::new(
            self.x.min(other.x),
            self.y.min(other.y),
            self.z.min(other.z),
        )
    }

    pub fn max(self, other: Self) -> Self {
        Self::new(
            self.x.max(other.x),
            self.y.max(other.y),
            self.z.max(other.z),
        )
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn from_array(value: [f32; 3]) -> Self {
        Self::new(value[0], value[1], value[2])
    }
}

impl Add for Vec3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        Self::new(self.x * scale, self.y * scale, self.z * scale)
    }
}

impl Div<f32> for Vec3 {
    type Output = Self;
    fn div(self, scale: f32) -> Self {
        Self::new(self.x / scale, self.y / scale, self.z / scale)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

/// 单位四元数表示姿态。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Quat {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let axis = axis.normalize();
        if axis == Vec3::ZERO || !angle.is_finite() {
            return Self::IDENTITY;
        }
        let half = angle * 0.5;
        let sin = half.sin();
        Self {
            x: axis.x * sin,
            y: axis.y * sin,
            z: axis.z * sin,
            w: half.cos(),
        }
    }

    pub fn normalized(self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if length > 1e-12 && length.is_finite() {
            Self {
                x: self.x / length,
                y: self.y / length,
                z: self.z / length,
                w: self.w / length,
            }
        } else {
            Self::IDENTITY
        }
    }

    /// 四元数复合：先 `self` 后 `other`（与本文件 `rotate` 的约定一致）。
    pub fn compose(self, other: Self) -> Self {
        Self {
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        }
        .normalized()
    }

    pub fn conjugate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    pub fn rotate(self, value: Vec3) -> Vec3 {
        // v' = v + 2 * q_v × (q_v × v + w * v)
        let qv = Vec3::new(self.x, self.y, self.z);
        let t = qv.cross(value) * 2.0;
        value + t * self.w + qv.cross(t)
    }

    pub fn inverse_rotate(self, value: Vec3) -> Vec3 {
        self.conjugate().rotate(value)
    }

    pub fn to_matrix(self) -> Mat3 {
        let (x, y, z, w) = (self.x, self.y, self.z, self.w);
        Mat3::from_columns(
            Vec3::new(
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y + z * w),
                2.0 * (x * z - y * w),
            ),
            Vec3::new(
                2.0 * (x * y - z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z + x * w),
            ),
            Vec3::new(
                2.0 * (x * z + y * w),
                2.0 * (y * z - x * w),
                1.0 - 2.0 * (x * x + y * y),
            ),
        )
    }

    /// 按角速度积分姿态：`q' = q + 0.5·(ω,0)·q·dt`。
    pub fn integrate(self, angular_velocity: Vec3, dt: f32) -> Self {
        let omega = Self {
            x: angular_velocity.x,
            y: angular_velocity.y,
            z: angular_velocity.z,
            w: 0.0,
        };
        let derivative = omega.compose(self);
        Self {
            x: self.x + derivative.x * 0.5 * dt,
            y: self.y + derivative.y * 0.5 * dt,
            z: self.z + derivative.z * 0.5 * dt,
            w: self.w + derivative.w * 0.5 * dt,
        }
        .normalized()
    }
}

/// 列主序 3×3 矩阵。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub columns: [Vec3; 3],
}

impl Mat3 {
    pub const ZERO: Self = Self {
        columns: [Vec3::ZERO; 3],
    };

    pub const fn from_columns(a: Vec3, b: Vec3, c: Vec3) -> Self {
        Self { columns: [a, b, c] }
    }

    pub fn from_diagonal(diagonal: Vec3) -> Self {
        Self::from_columns(
            Vec3::new(diagonal.x, 0.0, 0.0),
            Vec3::new(0.0, diagonal.y, 0.0),
            Vec3::new(0.0, 0.0, diagonal.z),
        )
    }

    pub fn transpose(self) -> Self {
        let [a, b, c] = self.columns;
        Self::from_columns(
            Vec3::new(a.x, b.x, c.x),
            Vec3::new(a.y, b.y, c.y),
            Vec3::new(a.z, b.z, c.z),
        )
    }

    pub fn mul_vec3(self, value: Vec3) -> Vec3 {
        self.columns[0] * value.x + self.columns[1] * value.y + self.columns[2] * value.z
    }

    pub fn mul_mat3(self, other: Self) -> Self {
        Self::from_columns(
            self.mul_vec3(other.columns[0]),
            self.mul_vec3(other.columns[1]),
            self.mul_vec3(other.columns[2]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_rotation_matches_matrix() {
        let rotation = Quat::from_axis_angle(Vec3::new(0.3, 1.0, -0.2), 0.9);
        let value = Vec3::new(0.4, -1.2, 2.5);
        let by_quat = rotation.rotate(value);
        let by_matrix = rotation.to_matrix().mul_vec3(value);
        for axis in 0..3 {
            assert!((by_quat.to_array()[axis] - by_matrix.to_array()[axis]).abs() < 1e-5);
        }
        // 逆旋转可还原。
        let back = rotation.inverse_rotate(by_quat);
        assert!((back - value).length() < 1e-5);
        // 旋转不改变长度。
        assert!((by_quat.length() - value.length()).abs() < 1e-5);
    }

    #[test]
    fn quaternion_integration_stays_normalized() {
        let mut rotation = Quat::IDENTITY;
        for _ in 0..200 {
            rotation = rotation.integrate(Vec3::new(1.0, 0.5, -0.3), 1.0 / 120.0);
        }
        let norm = (rotation.x * rotation.x
            + rotation.y * rotation.y
            + rotation.z * rotation.z
            + rotation.w * rotation.w)
            .sqrt();
        assert!((norm - 1.0).abs() < 1e-4);
    }
}
