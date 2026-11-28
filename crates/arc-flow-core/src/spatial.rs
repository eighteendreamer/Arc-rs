//! 均匀网格空间索引（本地设计）。
//!
//! 方案 §6.3 原计划用 R-tree（rstar）；节点尺寸相近、增量更新频繁（拖拽逐帧移动）的场景下，
//! 均匀网格插入 / 删除为 O(覆盖格数)，无需重建，且无额外依赖，因此先采用网格。
//! 若后续出现尺寸差异极大的节点（例如巨型分组）导致性能问题，再评估 R-tree。

use crate::geometry::{Rect, Vec2};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(Clone, Debug)]
pub struct SpatialGrid<K: Copy + Eq + Hash> {
    cell: f32,
    cells: HashMap<(i32, i32), Vec<K>>,
    rects: HashMap<K, Rect>,
}

impl<K: Copy + Eq + Hash> SpatialGrid<K> {
    /// `cell` 建议取典型节点尺寸的 2–4 倍（默认 256）。
    pub fn new(cell: f32) -> Self {
        Self {
            cell: cell.max(1.0),
            cells: HashMap::new(),
            rects: HashMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.rects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rects.is_empty()
    }

    pub fn clear(&mut self) {
        self.cells.clear();
        self.rects.clear();
    }

    fn range(&self, r: &Rect) -> (i32, i32, i32, i32) {
        let f = |v: f32| (v / self.cell).floor() as i32;
        (f(r.min.x), f(r.min.y), f(r.max.x), f(r.max.y))
    }

    /// 插入或更新。
    pub fn insert(&mut self, key: K, rect: Rect) {
        if let Some(old) = self.rects.get(&key)
            && self.range(old) == self.range(&rect)
        {
            self.rects.insert(key, rect);
            return;
        }
        self.remove(key);
        let (x0, y0, x1, y1) = self.range(&rect);
        for x in x0..=x1 {
            for y in y0..=y1 {
                self.cells.entry((x, y)).or_default().push(key);
            }
        }
        self.rects.insert(key, rect);
    }

    pub fn remove(&mut self, key: K) {
        let Some(rect) = self.rects.remove(&key) else {
            return;
        };
        let (x0, y0, x1, y1) = self.range(&rect);
        for x in x0..=x1 {
            for y in y0..=y1 {
                if let Some(v) = self.cells.get_mut(&(x, y)) {
                    v.retain(|k| *k != key);
                    if v.is_empty() {
                        self.cells.remove(&(x, y));
                    }
                }
            }
        }
    }

    pub fn rect(&self, key: K) -> Option<Rect> {
        self.rects.get(&key).copied()
    }

    /// 与 `area` 相交的键（无序、去重）。
    pub fn query(&self, area: &Rect) -> Vec<K> {
        let (x0, y0, x1, y1) = self.range(area);
        // 查询区域远大于已占格数时直接扫全部，避免缩小到全景时遍历海量空格。
        let span = (x1 - x0 + 1) as i64 * (y1 - y0 + 1) as i64;
        if span > self.cells.len() as i64 {
            return self
                .rects
                .iter()
                .filter(|(_, r)| r.intersects(area))
                .map(|(k, _)| *k)
                .collect();
        }
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for x in x0..=x1 {
            for y in y0..=y1 {
                for k in self.cells.get(&(x, y)).into_iter().flatten() {
                    if seen.insert(*k) && self.rects[k].intersects(area) {
                        out.push(*k);
                    }
                }
            }
        }
        out
    }

    pub fn query_point(&self, p: Vec2, tolerance: f32) -> Vec<K> {
        self.query(&Rect { min: p, max: p }.inflate(tolerance))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size2;

    fn r(x: f32, y: f32) -> Rect {
        Rect::from_origin_size(Vec2::new(x, y), Size2::new(100.0, 40.0))
    }

    #[test]
    fn insert_move_query() {
        let mut g = SpatialGrid::new(256.0);
        g.insert(1u32, r(0.0, 0.0));
        g.insert(2, r(1000.0, 1000.0));
        g.insert(3, r(-600.0, 0.0));
        let mut hits = g.query(&Rect::from_corners(
            Vec2::new(-10.0, -10.0),
            Vec2::new(50.0, 50.0),
        ));
        hits.sort();
        assert_eq!(hits, vec![1]);
        g.insert(1, r(1050.0, 1000.0));
        let mut hits = g.query_point(Vec2::new(1060.0, 1010.0), 2.0);
        hits.sort();
        assert_eq!(hits, vec![1, 2]);
        g.remove(2);
        assert_eq!(
            g.query_point(Vec2::new(1010.0, 1010.0), 0.0),
            Vec::<u32>::new()
        );
        assert_eq!(g.len(), 2);
    }

    #[test]
    fn matches_brute_force() {
        let mut g = SpatialGrid::new(128.0);
        let rects: Vec<Rect> = (0..400)
            .map(|i| {
                r(
                    ((i * 37) % 2000) as f32 - 1000.0,
                    ((i * 91) % 1500) as f32 - 700.0,
                )
            })
            .collect();
        for (i, rc) in rects.iter().enumerate() {
            g.insert(i, *rc);
        }
        for area in [
            Rect::from_corners(Vec2::new(-100.0, -100.0), Vec2::new(300.0, 200.0)),
            Rect::from_corners(Vec2::new(-5000.0, -5000.0), Vec2::new(5000.0, 5000.0)),
            Rect::from_corners(Vec2::new(512.0, 0.0), Vec2::new(513.0, 1.0)),
        ] {
            let mut got = g.query(&area);
            got.sort();
            let want: Vec<usize> = rects
                .iter()
                .enumerate()
                .filter(|(_, rc)| rc.intersects(&area))
                .map(|(i, _)| i)
                .collect();
            assert_eq!(got, want);
        }
    }
}
