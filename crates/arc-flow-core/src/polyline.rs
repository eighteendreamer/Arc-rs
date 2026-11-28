//! 折线工具：按弧长截取前缀（连线“绘入”）、带相位的虚线切段（运行中边的流动虚线）。
//! 本地设计。GPUI 的 `PathBuilder::dash_array` 没有相位参数，流动虚线需自行切段。

use crate::geometry::Vec2;

/// 折线总长。
pub fn polyline_length(points: &[Vec2]) -> f32 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// 截取从起点算起 `progress`（0..=1）比例弧长的前缀。
pub fn trim_polyline(points: &[Vec2], progress: f32) -> Vec<Vec2> {
    let progress = progress.clamp(0.0, 1.0);
    if points.len() < 2 || progress >= 1.0 {
        return points.to_vec();
    }
    let mut left = polyline_length(points) * progress;
    let mut out = vec![points[0]];
    for w in points.windows(2) {
        let seg = w[0].distance(w[1]);
        if seg >= left {
            if seg > 0.0 {
                out.push(w[0].lerp(w[1], left / seg));
            }
            break;
        }
        left -= seg;
        out.push(w[1]);
    }
    out
}

/// 把折线切成虚线段。`phase` 为图案沿线向前推进的距离（取模），
/// 正值让虚线从源端流向目标端。
pub fn dash_polyline(points: &[Vec2], dash: f32, gap: f32, phase: f32) -> Vec<Vec<Vec2>> {
    let period = dash + gap;
    if points.len() < 2 || dash <= 0.0 || period <= 0.0 {
        return vec![points.to_vec()];
    }
    // 图案起点位于 -phase：pos 处于“实线”当且仅当 (pos + period - phase mod period) < dash。
    let shift = (period - phase.rem_euclid(period)).rem_euclid(period);
    let mut out: Vec<Vec<Vec2>> = Vec::new();
    let mut current: Vec<Vec2> = Vec::new();
    let mut pos = 0.0_f32; // 当前段起点的弧长
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let seg = a.distance(b);
        if seg <= 0.0 {
            continue;
        }
        let mut s = 0.0_f32; // 段内已处理长度
        while s < seg {
            let k = (pos + s + shift).rem_euclid(period);
            let on = k < dash;
            let to_boundary = if on { dash - k } else { period - k };
            let step = to_boundary.min(seg - s).max(f32::EPSILON);
            let p0 = a.lerp(b, s / seg);
            let p1 = a.lerp(b, ((s + step) / seg).min(1.0));
            if on {
                if current.is_empty() {
                    current.push(p0);
                }
                current.push(p1);
            } else if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            s += step;
        }
        pos += seg;
    }
    if current.len() >= 2 {
        out.push(current);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        a.distance(b) < 1e-3
    }

    #[test]
    fn trims_by_arc_length_across_corners() {
        let pts = [
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(10.0, 10.0),
        ];
        let half = trim_polyline(&pts, 0.5);
        assert_eq!(half.len(), 2);
        assert!(close(half[1], Vec2::new(10.0, 0.0)));
        let three_q = trim_polyline(&pts, 0.75);
        assert!(close(*three_q.last().unwrap(), Vec2::new(10.0, 5.0)));
        assert_eq!(trim_polyline(&pts, 1.0), pts.to_vec());
        assert!(trim_polyline(&pts, 0.0).iter().all(|p| close(*p, pts[0])));
    }

    #[test]
    fn dashes_follow_phase_towards_target() {
        let pts = [Vec2::new(0.0, 0.0), Vec2::new(22.0, 0.0)];
        // 6 实 5 空：[0,6] [11,17]，末尾 [22,22] 为空段
        let d0 = dash_polyline(&pts, 6.0, 5.0, 0.0);
        assert_eq!(d0.len(), 2);
        assert!(close(d0[0][0], Vec2::new(0.0, 0.0)) && close(d0[0][1], Vec2::new(6.0, 0.0)));
        assert!(close(d0[1][0], Vec2::new(11.0, 0.0)));
        // 相位 +2：整体向目标端推进 2。
        let d2 = dash_polyline(&pts, 6.0, 5.0, 2.0);
        let starts: Vec<f32> = d2.iter().map(|s| s[0].x.round()).collect();
        let ends: Vec<f32> = d2.iter().map(|s| s.last().unwrap().x.round()).collect();
        assert_eq!(starts, vec![2.0, 13.0]);
        assert_eq!(ends, vec![8.0, 19.0]);
        // 跨拐角的实线保持连续（同一段内包含拐点）。
        let corner = [
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
        ];
        let dc = dash_polyline(&corner, 6.0, 5.0, 0.0);
        assert_eq!(dc.len(), 1);
        assert_eq!(dc[0].len(), 3);
    }
}
