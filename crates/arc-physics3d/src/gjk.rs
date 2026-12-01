//! 窄相：GJK 求交 + EPA 求穿透深度。
//!
//! 只用支撑映射，因此球、盒、凸包共用同一套代码，新增形状不必改这里。
//! 约定返回的法线从 A 指向 B，深度为正，可直接交给冲量求解器。

use crate::math::{Quat, Vec3};
use crate::shape::Shape;

/// 世界空间的凸体视图：形状 + 位姿。
#[derive(Clone, Copy)]
pub struct Convex<'a> {
    pub shape: &'a Shape,
    pub position: Vec3,
    pub rotation: Quat,
}

impl<'a> Convex<'a> {
    pub fn new(shape: &'a Shape, position: Vec3, rotation: Quat) -> Self {
        Self {
            shape,
            position,
            rotation,
        }
    }

    /// 世界空间支撑点：把方向转到局部空间取极值，再变回世界。
    pub fn support(&self, direction: Vec3) -> Vec3 {
        let local = self.rotation.inverse_rotate(direction);
        self.position + self.rotation.rotate(self.shape.support(local))
    }
}

/// 穿透信息：`normal` 由 A 指向 B，`depth` 为重叠深度。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penetration {
    pub normal: Vec3,
    pub depth: f32,
    /// 世界空间接触点（重叠区域内的近似最深点）。
    pub point: Vec3,
}

/// GJK：判断两个凸体是否相交，相交时返回包住原点的四面体。
pub fn intersect(a: &Convex, b: &Convex) -> Option<[Vec3; 4]> {
    let mut direction = b.position - a.position;
    if direction.length_squared() < 1e-12 {
        direction = Vec3::X;
    }
    let mut simplex: Vec<Vec3> = vec![a.support(direction) - b.support(-direction)];
    direction = -simplex[0];
    for _ in 0..64 {
        if direction.length_squared() < 1e-14 {
            // 原点落在单纯形上：退化为接触，仍按相交处理。
            return expand_to_tetra(a, b, simplex);
        }
        let point = a.support(direction) - b.support(-direction);
        if point.dot(direction) < 0.0 {
            return None;
        }
        simplex.push(point);
        if update_simplex(&mut simplex, &mut direction) {
            return expand_to_tetra(a, b, simplex);
        }
    }
    None
}

/// GJK 终止时单纯形可能只有 1–3 个点，EPA 需要四面体：
/// 沿若干候选方向补点，直到形成非退化四面体。
fn expand_to_tetra(a: &Convex, b: &Convex, mut simplex: Vec<Vec3>) -> Option<[Vec3; 4]> {
    let candidates = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
    for direction in candidates {
        if simplex.len() >= 4 {
            break;
        }
        let point = a.support(direction) - b.support(-direction);
        if !simplex
            .iter()
            .any(|existing| (*existing - point).length_squared() < 1e-12)
        {
            simplex.push(point);
        }
    }
    if simplex.len() < 4 {
        return None;
    }
    let tetra = [simplex[0], simplex[1], simplex[2], simplex[3]];
    // 只接受真正包住原点的四面体：否则 EPA 会在错误种子上无限膨胀。
    tetra_contains_origin(&tetra).then_some(tetra)
}

/// 原点是否在四面体内（四个面同侧判定）。
fn tetra_contains_origin(tetra: &[Vec3; 4]) -> bool {
    let faces = [
        (0usize, 1usize, 2usize, 3usize),
        (0, 2, 1, 3),
        (0, 3, 1, 2),
        (1, 3, 2, 0),
    ];
    for (a, b, c, opposite) in faces {
        let pa = tetra[a];
        let normal = (tetra[b] - pa).cross(tetra[c] - pa);
        if normal.length_squared() < 1e-16 {
            return false;
        }
        let origin_side = normal.dot(-pa);
        let opposite_side = normal.dot(tetra[opposite] - pa);
        if origin_side * opposite_side < 0.0 {
            return false;
        }
    }
    true
}

/// 经典 GJK 单纯形更新；返回 `true` 表示原点被四面体包住。
fn update_simplex(simplex: &mut Vec<Vec3>, direction: &mut Vec3) -> bool {
    let a = simplex[simplex.len() - 1];
    let ao = -a;
    match simplex.len() {
        2 => {
            let b = simplex[0];
            let ab = b - a;
            if ab.dot(ao) > 0.0 {
                *direction = ab.cross(ao).cross(ab);
            } else {
                simplex.clear();
                simplex.push(a);
                *direction = ao;
            }
            false
        }
        3 => {
            let b = simplex[1];
            let c = simplex[0];
            let ab = b - a;
            let ac = c - a;
            let abc = ab.cross(ac);
            if abc.cross(ac).dot(ao) > 0.0 {
                if ac.dot(ao) > 0.0 {
                    simplex.clear();
                    simplex.extend([c, a]);
                    *direction = ac.cross(ao).cross(ac);
                } else {
                    simplex.clear();
                    simplex.push(a);
                    *direction = ao;
                }
                false
            } else if ab.cross(abc).dot(ao) > 0.0 {
                simplex.clear();
                simplex.extend([b, a]);
                *direction = ab.cross(ao).cross(ab);
                false
            } else {
                if abc.dot(ao) > 0.0 {
                    *direction = abc;
                } else {
                    simplex.clear();
                    simplex.extend([b, c, a]);
                    *direction = -abc;
                }
                false
            }
        }
        4 => {
            let b = simplex[2];
            let c = simplex[1];
            let d = simplex[0];
            let ab = b - a;
            let ac = c - a;
            let ad = d - a;
            let abc = ab.cross(ac);
            let acd = ac.cross(ad);
            let adb = ad.cross(ab);
            if abc.dot(ao) > 0.0 {
                simplex.clear();
                simplex.extend([c, b, a]);
                *direction = abc;
                return false;
            }
            if acd.dot(ao) > 0.0 {
                simplex.clear();
                simplex.extend([d, c, a]);
                *direction = acd;
                return false;
            }
            if adb.dot(ao) > 0.0 {
                simplex.clear();
                simplex.extend([b, d, a]);
                *direction = adb;
                return false;
            }
            true
        }
        _ => false,
    }
}

/// EPA：在 GJK 四面体基础上扩张多面体，求最小穿透向量。
pub fn penetration(a: &Convex, b: &Convex, tetra: [Vec3; 4]) -> Option<Penetration> {
    let mut vertices: Vec<Vec3> = tetra.to_vec();
    let mut faces: Vec<Face> = Vec::with_capacity(64);
    for (i, j, k) in [(0u32, 1u32, 2u32), (0, 3, 1), (0, 2, 3), (1, 3, 2)] {
        faces.push(Face::new(&vertices, i, j, k)?);
    }
    for _ in 0..32 {
        let index = faces
            .iter()
            .enumerate()
            .min_by(|(_, x), (_, y)| x.distance.total_cmp(&y.distance))?
            .0;
        let face = faces[index];
        let point = a.support(face.normal) - b.support(-face.normal);
        let distance = point.dot(face.normal);
        if distance - face.distance < 1e-4 {
            // 接触点取该面离原点最近的点。
            let contact = closest_point_on_triangle(
                vertices[face.a as usize],
                vertices[face.b as usize],
                vertices[face.c as usize],
            );
            return Some(Penetration {
                normal: face.normal,
                depth: face.distance.max(0.0),
                point: contact,
            });
        }
        // 删除从新点可见的面，留下的边界构成地平线。
        let mut horizon: Vec<(u32, u32)> = Vec::new();
        let mut kept: Vec<Face> = Vec::with_capacity(faces.len() + 8);
        for existing in faces.drain(..) {
            let visible = existing.normal.dot(point - vertices[existing.a as usize]) > 1e-6;
            if visible {
                for edge in existing.edges() {
                    push_or_cancel(&mut horizon, edge);
                }
            } else {
                kept.push(existing);
            }
        }
        faces = kept;
        let new_index = vertices.len() as u32;
        vertices.push(point);
        for (i, j) in horizon {
            if let Some(face) = Face::new(&vertices, i, j, new_index) {
                faces.push(face);
            }
        }
        if faces.is_empty() {
            return None;
        }
        if faces.len() > 512 {
            // 退化几何（大量共面三角形）会让多面体膨胀，此时取当前最近面收尾。
            let face = faces
                .iter()
                .min_by(|x, y| x.distance.total_cmp(&y.distance))
                .copied()?;
            return Some(Penetration {
                normal: face.normal,
                depth: face.distance.max(0.0),
                point: closest_point_on_triangle(
                    vertices[face.a as usize],
                    vertices[face.b as usize],
                    vertices[face.c as usize],
                ),
            });
        }
    }
    let face = faces
        .iter()
        .min_by(|x, y| x.distance.total_cmp(&y.distance))
        .copied()?;
    Some(Penetration {
        normal: face.normal,
        depth: face.distance.max(0.0),
        point: closest_point_on_triangle(
            vertices[face.a as usize],
            vertices[face.b as usize],
            vertices[face.c as usize],
        ),
    })
}

/// 一条边在可见面集合中恰好出现两次时属于内部边，抵消后只剩地平线。
fn push_or_cancel(edges: &mut Vec<(u32, u32)>, (i, j): (u32, u32)) {
    if let Some(position) = edges.iter().position(|edge| *edge == (j, i)) {
        edges.swap_remove(position);
    } else {
        edges.push((i, j));
    }
}

#[derive(Clone, Copy, Debug)]
struct Face {
    a: u32,
    b: u32,
    c: u32,
    normal: Vec3,
    distance: f32,
}

impl Face {
    fn new(vertices: &[Vec3], a: u32, b: u32, c: u32) -> Option<Self> {
        let pa = *vertices.get(a as usize)?;
        let pb = *vertices.get(b as usize)?;
        let pc = *vertices.get(c as usize)?;
        let normal = (pb - pa).cross(pc - pa);
        if normal.length_squared() < 1e-16 {
            return None;
        }
        let normal = normal.normalize();
        let distance = normal.dot(pa);
        if distance >= 0.0 {
            Some(Self {
                a,
                b,
                c,
                normal,
                distance,
            })
        } else {
            Some(Self {
                a,
                b: c,
                c: b,
                normal: -normal,
                distance: -distance,
            })
        }
    }

    fn edges(&self) -> [(u32, u32); 3] {
        [(self.a, self.b), (self.b, self.c), (self.c, self.a)]
    }
}

/// 三角形上离原点最近的点；退化为边/顶点时按同样规则收敛。
fn closest_point_on_triangle(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = -a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = -b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return a + ab * v;
    }
    let cp = -c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return a + ac * w;
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return b + (c - b) * w;
    }
    let denom = va + vb + vc;
    if denom.abs() < 1e-12 {
        return a;
    }
    let v = vb / denom;
    let w = vc / denom;
    a + ab * v + ac * w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere(radius: f32) -> Shape {
        Shape::sphere(radius)
    }

    fn at(shape: &Shape, position: Vec3) -> Convex<'_> {
        Convex::new(shape, position, Quat::IDENTITY)
    }

    #[test]
    fn separated_spheres_report_no_intersection() {
        let a = sphere(1.0);
        let b = sphere(1.0);
        assert!(intersect(&at(&a, Vec3::ZERO), &at(&b, Vec3::new(2.5, 0.0, 0.0))).is_none());
        assert!(intersect(&at(&a, Vec3::ZERO), &at(&b, Vec3::new(1.5, 0.0, 0.0))).is_some());
    }

    #[test]
    fn sphere_penetration_matches_analytic() {
        let a = sphere(1.0);
        let b = sphere(1.0);
        let ca = at(&a, Vec3::ZERO);
        let cb = at(&b, Vec3::new(1.5, 0.0, 0.0));
        let tetra = intersect(&ca, &cb).expect("两球重叠");
        let hit = penetration(&ca, &cb, tetra).expect("应得到穿透信息");
        assert!((hit.depth - 0.5).abs() < 0.05, "深度 {}", hit.depth);
        // EPA 用多面体逼近曲面，球面法线有几度误差；工程路径对球用解析解
        // （`narrow::contact`），这里只验证方向正确。
        assert!(
            (hit.normal - Vec3::X).length() < 0.15,
            "法线应由 A 指向 B：{:?}",
            hit.normal
        );
        assert!(hit.point.is_finite());
    }

    #[test]
    fn box_penetration_reports_face_axis() {
        let a = Shape::cube(1.0);
        let b = Shape::cube(1.0);
        let ca = at(&a, Vec3::ZERO);
        let cb = at(&b, Vec3::new(0.0, 1.5, 0.0));
        let tetra = intersect(&ca, &cb).expect("两盒重叠");
        let hit = penetration(&ca, &cb, tetra).expect("应得到穿透信息");
        assert!((hit.depth - 0.5).abs() < 0.05, "深度 {}", hit.depth);
        assert!(
            (hit.normal - Vec3::Y).length() < 0.05,
            "法线应为 +Y：{:?}",
            hit.normal
        );
    }

    #[test]
    fn rotated_box_gap_is_detected() {
        let a = Shape::cube(0.5);
        let b = Shape::cube(0.5);
        let rotation = Quat::from_axis_angle(Vec3::Z, std::f32::consts::FRAC_PI_4);
        let ca = Convex::new(&a, Vec3::ZERO, Quat::IDENTITY);
        // 旋转后沿 X 的半宽为 0.5·√2 ≈ 0.707，两盒半宽之和约 1.207：
        // 中心距 1.5 分离，1.15 重叠。
        let cb = Convex::new(&b, Vec3::new(1.5, 0.0, 0.0), rotation);
        assert!(intersect(&ca, &cb).is_none());
        let cb = Convex::new(&b, Vec3::new(1.15, 0.0, 0.0), rotation);
        assert!(intersect(&ca, &cb).is_some());
    }
}
