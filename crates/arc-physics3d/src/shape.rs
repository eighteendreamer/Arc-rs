//! 凸形状与支撑映射。
//!
//! 窄相统一走「支撑函数」接口：球、盒、任意凸包都只需回答
//! 「沿某个方向最远的点」，GJK/EPA 因此不需要为每种形状写特例。

use crate::math::Vec3;

/// 参与碰撞的凸形状（局部空间）。
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Sphere { radius: f32 },
    Cuboid { half_extents: Vec3 },
    ConvexHull { points: Vec<Vec3> },
}

impl Shape {
    pub fn sphere(radius: f32) -> Self {
        Self::Sphere {
            radius: radius.max(0.0),
        }
    }

    pub fn cuboid(half_extents: Vec3) -> Self {
        Self::Cuboid {
            half_extents: Vec3::new(
                half_extents.x.abs(),
                half_extents.y.abs(),
                half_extents.z.abs(),
            ),
        }
    }

    /// 以包围盒近似的立方体，便于快速构造测试场景。
    pub fn cube(half_extent: f32) -> Self {
        Self::cuboid(Vec3::splat(half_extent))
    }

    pub fn hull(points: Vec<Vec3>) -> Self {
        Self::ConvexHull { points }
    }

    /// 沿 `direction`（局部空间）最远的点。
    pub fn support(&self, direction: Vec3) -> Vec3 {
        match self {
            Self::Sphere { radius } => {
                let unit = direction.normalize();
                if unit == Vec3::ZERO {
                    Vec3::new(*radius, 0.0, 0.0)
                } else {
                    unit * *radius
                }
            }
            Self::Cuboid { half_extents } => Vec3::new(
                if direction.x >= 0.0 {
                    half_extents.x
                } else {
                    -half_extents.x
                },
                if direction.y >= 0.0 {
                    half_extents.y
                } else {
                    -half_extents.y
                },
                if direction.z >= 0.0 {
                    half_extents.z
                } else {
                    -half_extents.z
                },
            ),
            Self::ConvexHull { points } => points
                .iter()
                .copied()
                .max_by(|a, b| a.dot(direction).total_cmp(&b.dot(direction)))
                .unwrap_or(Vec3::ZERO),
        }
    }

    /// 局部空间 AABB。
    pub fn local_bounds(&self) -> (Vec3, Vec3) {
        match self {
            Self::Sphere { radius } => (-Vec3::splat(*radius), Vec3::splat(*radius)),
            Self::Cuboid { half_extents } => (-*half_extents, *half_extents),
            Self::ConvexHull { points } => {
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for point in points {
                    min = min.min(*point);
                    max = max.max(*point);
                }
                if points.is_empty() {
                    (Vec3::ZERO, Vec3::ZERO)
                } else {
                    (min, max)
                }
            }
        }
    }

    /// 体积，用于从密度估算质量。
    pub fn volume(&self) -> f32 {
        match self {
            Self::Sphere { radius } => 4.0 / 3.0 * std::f32::consts::PI * radius.powi(3),
            Self::Cuboid { half_extents } => 8.0 * half_extents.x * half_extents.y * half_extents.z,
            Self::ConvexHull { .. } => {
                // 凸包体积用包围盒近似；精确体积需要凸包面信息，这里不做。
                let (min, max) = self.local_bounds();
                let extent = max - min;
                (extent.x * extent.y * extent.z).abs()
            }
        }
    }

    /// 单位质量下的惯性张量对角分量（局部空间）。
    pub fn unit_inertia_diagonal(&self) -> Vec3 {
        match self {
            Self::Sphere { radius } => {
                let value = 0.4 * radius * radius;
                Vec3::splat(value)
            }
            Self::Cuboid { half_extents } => {
                let (x, y, z) = (
                    half_extents.x * 2.0,
                    half_extents.y * 2.0,
                    half_extents.z * 2.0,
                );
                Vec3::new(
                    (y * y + z * z) / 12.0,
                    (x * x + z * z) / 12.0,
                    (x * x + y * y) / 12.0,
                )
            }
            Self::ConvexHull { .. } => {
                let (min, max) = self.local_bounds();
                let extent = max - min;
                Vec3::new(
                    (extent.y * extent.y + extent.z * extent.z) / 12.0,
                    (extent.x * extent.x + extent.z * extent.z) / 12.0,
                    (extent.x * extent.x + extent.y * extent.y) / 12.0,
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuboid_support_points_along_axes() {
        let shape = Shape::cuboid(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(shape.support(Vec3::X), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(shape.support(-Vec3::Y), Vec3::new(1.0, -2.0, 3.0));
    }

    #[test]
    fn sphere_support_is_on_surface() {
        let shape = Shape::sphere(2.0);
        let point = shape.support(Vec3::new(0.0, 3.0, 4.0));
        assert!((point.length() - 2.0).abs() < 1e-5);
        assert!((point.x).abs() < 1e-5);
    }

    #[test]
    fn hull_support_picks_extreme_vertex() {
        let shape = Shape::hull(vec![
            Vec3::ZERO,
            Vec3::new(0.0, 3.0, 0.0),
            Vec3::new(0.0, 0.0, -4.0),
        ]);
        assert_eq!(shape.support(Vec3::Y), Vec3::new(0.0, 3.0, 0.0));
        assert_eq!(shape.support(-Vec3::Z), Vec3::new(0.0, 0.0, -4.0));
    }
}
