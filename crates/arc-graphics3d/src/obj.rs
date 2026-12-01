//! OBJ 几何子集：v/vn/vt、正负索引、三角形/凸共面四边形及 o/g 分组。
//! 顶点按 (位置, 法线) 去重后输出索引网格，共享顶点不再重复展开。
//! 不读取外部文件；mtllib/usemtl/s 不应用。UV 仅校验引用，不上传或采样纹理。

use crate::{Mesh3d, Vertex3d};
use std::{collections::HashMap, error::Error, fmt};

#[derive(Clone, Debug)]
pub struct ObjPart3d {
    pub name: String,
    pub mesh: Mesh3d,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjError3d {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ObjError3d {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OBJ 第 {} 行：{}", self.line, self.message)
    }
}
impl Error for ObjError3d {}

/// 解析内存文本；无 GPU、无文件系统副作用。缺少法线时按面生成硬边法线。
/// 大模型限制输入 16MiB、展开后 100 万顶点；越界、退化及不支持的面明确报错。
pub fn parse_obj(source: &str) -> Result<Vec<ObjPart3d>, ObjError3d> {
    let error = |line, message: &str| ObjError3d {
        line,
        message: message.into(),
    };
    if source.len() > 16 * 1024 * 1024 {
        return Err(error(0, "输入超过 16MiB"));
    }
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uv_count = 0;
    let mut parts = Vec::new();
    let mut name = "default".to_string();
    let mut vertices = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    // (位置, 法线) 位模式去重：显式法线可跨面共享，面法线天然按面区分。
    let mut dedupe: HashMap<([u32; 3], [u32; 3]), u32> = HashMap::new();
    let mut total = 0usize;
    for (line_index, line) in source.lines().enumerate() {
        let number = line_index + 1;
        let words: Vec<_> = line
            .split('#')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect();
        let Some(&kind) = words.first() else { continue };
        let values = &words[1..];
        let fail = |message: &str| error(number, message);
        let vector = || -> Result<[f32; 3], ObjError3d> {
            if values.len() != 3 {
                return Err(fail("坐标必须是 3 个有限数值"));
            }
            let mut v = [0.0f32; 3];
            for (i, text) in values.iter().enumerate() {
                v[i] = text.parse().map_err(|_| fail("无效数值"))?;
                if !v[i].is_finite() {
                    return Err(fail("坐标必须有限"));
                }
            }
            Ok(v)
        };
        match kind {
            "v" => positions.push(vector()?),
            "vn" => normals.push(normalize(vector()?).ok_or_else(|| fail("法线长度为零或溢出"))?),
            "vt" => {
                if values.is_empty()
                    || values.len() > 3
                    || values
                        .iter()
                        .any(|v| v.parse::<f32>().map_or(true, |v| !v.is_finite()))
                {
                    return Err(fail("无效纹理坐标"));
                }
                uv_count += 1;
            }
            "o" | "g" => {
                if !indices.is_empty() {
                    parts.push(ObjPart3d {
                        name: name.clone(),
                        mesh: Mesh3d::indexed(
                            std::mem::take(&mut vertices),
                            std::mem::take(&mut indices),
                        ),
                    });
                    dedupe.clear();
                }
                name = if values.is_empty() {
                    "unnamed".into()
                } else {
                    values.join(" ")
                };
            }
            "f" => {
                if !(3..=4).contains(&values.len()) {
                    return Err(fail("仅支持三角形和凸共面四边形"));
                }
                let mut face = Vec::new();
                for reference in values {
                    let refs: Vec<_> = reference.split('/').collect();
                    if refs.len() > 3
                        || refs[0].is_empty()
                        || (refs.len() == 2 && refs[1].is_empty())
                        || (refs.len() == 3 && refs[2].is_empty())
                    {
                        return Err(fail("无效面索引"));
                    }
                    let index = |text: &str, count: usize| -> Result<usize, ObjError3d> {
                        let i = text.parse::<i64>().map_err(|_| fail("无效索引"))?;
                        let resolved = if i > 0 { i - 1 } else { count as i64 + i };
                        if i == 0 || resolved < 0 || resolved >= count as i64 {
                            return Err(fail("索引为零或越界"));
                        }
                        Ok(resolved as usize)
                    };
                    let position = positions[index(refs[0], positions.len())?];
                    if let Some(uv) = refs.get(1).filter(|uv| !uv.is_empty()) {
                        index(uv, uv_count)?;
                    }
                    let normal = refs
                        .get(2)
                        .filter(|n| !n.is_empty())
                        .map(|n| index(n, normals.len()).map(|i| normals[i]))
                        .transpose()?;
                    face.push((position, normal));
                }
                let a = face[0].0;
                let normal = normalize(cross(sub(face[1].0, a), sub(face[2].0, a)))
                    .ok_or_else(|| fail("退化三角形"))?;
                if face.len() == 4 {
                    let edge_scale = face.iter().map(|v| length(sub(v.0, a))).fold(0.0, f32::max);
                    if dot(sub(face[3].0, a), normal).abs() > edge_scale * 1e-5
                        || (0..4).any(|i| {
                            dot(
                                cross(
                                    sub(face[(i + 1) % 4].0, face[i].0),
                                    sub(face[(i + 2) % 4].0, face[(i + 1) % 4].0),
                                ),
                                normal,
                            ) <= 0.0
                        })
                    {
                        return Err(fail("四边形必须凸且共面"));
                    }
                }
                for triangle in 1..face.len() - 1 {
                    for i in [0, triangle, triangle + 1] {
                        let position = face[i].0;
                        let vertex_normal = face[i].1.unwrap_or(normal);
                        let key = (position.map(f32::to_bits), vertex_normal.map(f32::to_bits));
                        let index = match dedupe.get(&key) {
                            Some(&existing) => existing,
                            None => {
                                let index = vertices.len() as u32;
                                vertices.push(Vertex3d {
                                    position,
                                    normal: vertex_normal,
                                });
                                dedupe.insert(key, index);
                                index
                            }
                        };
                        indices.push(index);
                    }
                    total += 3;
                }
                if total > 1_000_000 {
                    return Err(fail("展开顶点超过 100 万"));
                }
            }
            "mtllib" | "usemtl" | "s" => {}
            _ => return Err(fail("不支持的 OBJ 指令")),
        }
    }
    if !indices.is_empty() {
        parts.push(ObjPart3d {
            name,
            mesh: Mesh3d::indexed(vertices, indices),
        });
    }
    if parts.is_empty() {
        return Err(error(0, "没有可渲染三角形"));
    }
    Ok(parts)
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn length(v: [f32; 3]) -> f32 {
    dot(v, v).sqrt()
}
fn normalize(v: [f32; 3]) -> Option<[f32; 3]> {
    let n = length(v);
    (n.is_finite() && n > 0.0).then(|| v.map(|v| v / n))
}
