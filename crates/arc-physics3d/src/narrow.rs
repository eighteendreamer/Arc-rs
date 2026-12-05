//! 窄相分派：常见组合走解析解，其余交给 GJK/EPA。
//!
//! 球-球与球-盒在引擎里几乎总是解析求解：GJK/EPA 对曲面只能逼近，
//! 同样迭代次数下法线会有几度误差，解析解既精确又更省。

use crate::gjk::{self, Convex, Penetration};
use crate::math::Vec3;
use crate::shape::Shape;

/// 求一对凸体的接触；`None` 表示分离或无法得到稳定接触。
pub fn contact(a: &Convex, b: &Convex) -> Option<Penetration> {
    match (a.shape, b.shape) {
        (Shape::Sphere { radius: ra }, Shape::Sphere { radius: rb }) => {
            sphere_sphere(a.position, *ra, b.position, *rb)
        }
        (Shape::Sphere { radius }, Shape::Cuboid { half_extents }) => {
            // 解析解给的是「盒面 → 球心」，A 是球时 A → B 需取反。
            sphere_cuboid(a.position, *radius, b, *half_extents).map(|hit| Penetration {
                normal: -hit.normal,
                depth: hit.depth,
                point: hit.point,
            })
        }
        (Shape::Cuboid { half_extents }, Shape::Sphere { radius }) => {
            sphere_cuboid(b.position, *radius, a, *half_extents)
        }
        _ => {
            let tetra = gjk::intersect(a, b)?;
            gjk::penetration(a, b, tetra)
        }
    }
}

/// XY 平面矩形 SAT：不把薄片厚度当成最短分离轴，避免标签沿 Z 脱离。
/// 旋转限于绕 Z 轴；三维物体继续走原来的 GJK/EPA。
pub(crate) fn planar_contact(a: &Convex, b: &Convex) -> Option<Penetration> {
    let (Shape::Cuboid { half_extents: ha }, Shape::Cuboid { half_extents: hb }) =
        (a.shape, b.shape)
    else {
        return contact(a, b);
    };
    let axes_a = [a.rotation.rotate(Vec3::X), a.rotation.rotate(Vec3::Y)];
    let axes_b = [b.rotation.rotate(Vec3::X), b.rotation.rotate(Vec3::Y)];
    let delta = b.position - a.position;
    let mut depth = f32::INFINITY;
    let mut normal = Vec3::X;
    for axis in axes_a.into_iter().chain(axes_b) {
        let axis = Vec3::new(axis.x, axis.y, 0.0).normalize();
        if axis == Vec3::ZERO {
            continue;
        }
        let ra = ha.x * axes_a[0].dot(axis).abs() + ha.y * axes_a[1].dot(axis).abs();
        let rb = hb.x * axes_b[0].dot(axis).abs() + hb.y * axes_b[1].dot(axis).abs();
        let distance = delta.dot(axis);
        let overlap = ra + rb - distance.abs();
        if overlap <= 0.0 {
            return None;
        }
        if overlap < depth {
            depth = overlap;
            normal = if distance < 0.0 { -axis } else { axis };
        }
    }
    Some(Penetration {
        normal,
        depth,
        point: (a.position + b.position) * 0.5,
    })
}

fn sphere_sphere(
    center_a: Vec3,
    radius_a: f32,
    center_b: Vec3,
    radius_b: f32,
) -> Option<Penetration> {
    let delta = center_b - center_a;
    let distance = delta.length();
    let total = radius_a + radius_b;
    if distance >= total {
        return None;
    }
    let normal = if distance > 1e-6 {
        delta / distance
    } else {
        Vec3::X
    };
    let depth = total - distance;
    Some(Penetration {
        normal,
        depth,
        // 接触点取重叠区中点，等价于两球表面之间的位置。
        point: center_a + normal * (radius_a - depth * 0.5),
    })
}

/// 球 A 对盒 B：把球心转到盒的局部空间求最近点。
fn sphere_cuboid(
    center: Vec3,
    radius: f32,
    cuboid: &Convex,
    half_extents: Vec3,
) -> Option<Penetration> {
    let local = cuboid.rotation.inverse_rotate(center - cuboid.position);
    let clamped = Vec3::new(
        local.x.clamp(-half_extents.x, half_extents.x),
        local.y.clamp(-half_extents.y, half_extents.y),
        local.z.clamp(-half_extents.z, half_extents.z),
    );
    let inside = local == clamped;
    let delta_local = local - clamped;
    let distance = delta_local.length();

    let (normal_local, depth) = if inside {
        // 球心在盒内：沿穿透最浅的轴推出。
        let gaps = [
            half_extents.x - local.x.abs(),
            half_extents.y - local.y.abs(),
            half_extents.z - local.z.abs(),
        ];
        let axis = (0..3).min_by(|x, y| gaps[*x].total_cmp(&gaps[*y]))?;
        let sign = if local.to_array()[axis] >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let normal = match axis {
            0 => Vec3::new(sign, 0.0, 0.0),
            1 => Vec3::new(0.0, sign, 0.0),
            _ => Vec3::new(0.0, 0.0, sign),
        };
        (normal, radius + gaps[axis])
    } else {
        if distance >= radius {
            return None;
        }
        (delta_local / distance, radius - distance)
    };

    let normal = cuboid.rotation.rotate(normal_local);
    Some(Penetration {
        normal,
        depth,
        point: cuboid.position + cuboid.rotation.rotate(clamped),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Quat;

    fn at(shape: &Shape, position: Vec3) -> Convex<'_> {
        Convex::new(shape, position, Quat::IDENTITY)
    }

    #[test]
    fn sphere_sphere_is_analytic() {
        let a = Shape::sphere(1.0);
        let b = Shape::sphere(1.0);
        let hit = contact(&at(&a, Vec3::ZERO), &at(&b, Vec3::new(1.5, 0.0, 0.0))).unwrap();
        assert!((hit.depth - 0.5).abs() < 1e-6);
        assert!((hit.normal - Vec3::X).length() < 1e-6);
        assert!(contact(&at(&a, Vec3::ZERO), &at(&b, Vec3::new(2.5, 0.0, 0.0))).is_none());
    }

    #[test]
    fn sphere_on_box_top_is_exact() {
        let sphere = Shape::sphere(0.5);
        let block = Shape::cuboid(Vec3::new(2.0, 0.5, 2.0));
        // 以盒为 A、球为 B：A → B 即「由盒指向球」，也就是 +Y。
        let hit = contact(
            &at(&block, Vec3::ZERO),
            &at(&sphere, Vec3::new(0.0, 0.9, 0.0)),
        )
        .unwrap();
        assert!((hit.depth - 0.1).abs() < 1e-6, "{}", hit.depth);
        assert!((hit.normal - Vec3::Y).length() < 1e-6, "{:?}", hit.normal);
    }

    #[test]
    fn sphere_inside_box_pushes_out_of_nearest_face() {
        let sphere = Shape::sphere(0.2);
        let block = Shape::cuboid(Vec3::new(1.0, 1.0, 1.0));
        let hit = contact(
            &at(&block, Vec3::ZERO),
            &at(&sphere, Vec3::new(0.0, 0.9, 0.0)),
        )
        .unwrap();
        assert!((hit.normal - Vec3::Y).length() < 1e-6, "{:?}", hit.normal);
        assert!(hit.depth > 0.2);
    }

    #[test]
    fn box_pair_falls_back_to_gjk() {
        let a = Shape::cube(0.5);
        let b = Shape::cube(0.5);
        let hit = contact(&at(&a, Vec3::ZERO), &at(&b, Vec3::new(0.8, 0.0, 0.0))).unwrap();
        assert!((hit.depth - 0.2).abs() < 0.05, "{}", hit.depth);
        assert!((hit.normal - Vec3::X).length() < 0.05, "{:?}", hit.normal);
    }
}
