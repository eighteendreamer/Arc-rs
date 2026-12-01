//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Shared chart primitives: nice scales, monotone cubic Hermite splines, polyline/area/arc
//! path builders, compact number formatting, and unified semantic series palettes.

use std::f32::consts::{FRAC_PI_2, TAU};

use arc_tokens::{ArcColors, oklab_mix};
use gpui_kit::{Hsla, Path, PathBuilder, Pixels, Point, point, px};

/// Semantic tone for single-series charts (`Sparkline`, `Gauge`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChartTone {
    #[default]
    Accent,
    Success,
    Warning,
    Danger,
}

impl ChartTone {
    pub fn color(self, colors: &ArcColors) -> Hsla {
        match self {
            Self::Accent => colors.accent,
            Self::Success => colors.success,
            Self::Warning => colors.warning,
            Self::Danger => colors.danger,
        }
    }
}

/// Resolve series color from the Arc semantic `--series-1..4` tokens followed by quiet neutral steps.
pub fn chart_series_color(colors: &ArcColors, index: usize) -> Hsla {
    match index {
        0 => colors.series.series_1,
        1 => colors.series.series_2,
        2 => colors.series.series_3,
        3 => colors.series.series_4,
        n => {
            const STEPS: [f32; 3] = [0.56, 0.42, 0.32];
            let weight = STEPS[(n - 4) % STEPS.len()];
            oklab_mix(colors.foreground, colors.surface, weight)
        }
    }
}

/// Subtle neutral color for grouped "Other" segments or reference series.
pub fn chart_other_color(colors: &ArcColors) -> Hsla {
    oklab_mix(colors.foreground, colors.surface, 0.26)
}

/// Nice axis scale covering `[min, max]` in at most `max_rows` (default 4) evenly spaced steps.
#[derive(Clone, Debug, PartialEq)]
pub struct NiceScale {
    pub min: f64,
    pub max: f64,
    pub ticks: Vec<f64>,
}

fn clean_float(v: f64) -> f64 {
    if v.abs() < 1e-12 {
        0.0
    } else {
        (v * 1e9).round() / 1e9
    }
}

/// Compute clean gridlines using `{1, 2, 2.5, 5, 10}` steps covering `[min(0, low), max(high, low + 1)]`.
pub fn nice_scale(low: f64, high: f64, max_rows: usize) -> NiceScale {
    let rows_limit = max_rows.max(2) as f64;
    let lo = low.min(0.0);
    let hi = high.max(lo + 1.0);
    let span = (hi - lo).max(1e-9);
    let magnitude = 10f64.powf((span / rows_limit).log10().floor());

    for factor in [1.0, 2.0, 2.5, 5.0, 10.0] {
        let step = factor * magnitude;
        let bottom = (lo / step).floor() * step;
        let top = (hi / step).ceil() * step;
        let rows = (top - bottom) / step;
        if rows <= rows_limit + 1e-9 {
            let mut ticks = Vec::new();
            let mut v = bottom;
            let count = rows.round() as usize;
            for _ in 0..=count {
                ticks.push(clean_float(v));
                v += step;
            }
            return NiceScale {
                min: clean_float(bottom),
                max: clean_float(top),
                ticks,
            };
        }
    }
    NiceScale {
        min: clean_float(lo),
        max: clean_float(hi),
        ticks: vec![clean_float(lo), clean_float(hi)],
    }
}

/// Compute clean positive-only gridlines for bar charts using `{1, 2, 3, 5, 10}` steps from `0`.
pub fn nice_scale_positive(max: f64) -> NiceScale {
    let safe = max.max(1.0);
    let magnitude = 10f64.powf((safe / 4.0).log10().floor());
    for factor in [1.0, 2.0, 3.0, 5.0, 10.0] {
        let step = factor * magnitude;
        let rows = (safe / step).ceil() as usize;
        if rows <= 4 {
            let ticks = (0..=rows).map(|r| clean_float(r as f64 * step)).collect();
            return NiceScale {
                min: 0.0,
                max: clean_float(rows as f64 * step),
                ticks,
            };
        }
    }
    NiceScale {
        min: 0.0,
        max: clean_float(safe),
        ticks: vec![0.0, clean_float(safe)],
    }
}

/// Format an integer or float with thousands separators (`12345.6` -> `"12,345.6"`).
pub fn format_grouped(value: f64, max_decimals: usize) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let neg = value < 0.0;
    let abs = value.abs();
    let formatted = if max_decimals == 0 || (abs - abs.round()).abs() < 1e-6 {
        format!("{:.0}", abs.round())
    } else {
        let s = format!("{:.prec$}", abs, prec = max_decimals);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    let (int_part, frac_part) = match formatted.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (formatted.as_str(), None),
    };
    let bytes = int_part.as_bytes();
    let mut out = String::with_capacity(formatted.len() + bytes.len() / 3 + 1);
    if neg && abs >= 0.5f64 * 10f64.powi(-(max_decimals as i32)) {
        out.push('-');
    }
    for (idx, &b) in bytes.iter().enumerate() {
        if idx > 0 && (bytes.len() - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    if let Some(f) = frac_part
        && !f.is_empty()
    {
        out.push('.');
        out.push_str(f);
    }
    out
}

/// Format a number compactly for axis ticks (`1200` -> `"1.2K"`, `1_500_000` -> `"1.5M"`).
pub fn format_compact(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let abs = value.abs();
    let (scaled, suffix) = if abs >= 1_000_000_000.0 {
        (value / 1_000_000_000.0, "B")
    } else if abs >= 1_000_000.0 {
        (value / 1_000_000.0, "M")
    } else if abs >= 1_000.0 {
        (value / 1_000.0, "K")
    } else {
        return format_grouped(value, 1);
    };
    let s = format!("{:.1}", scaled);
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    format!("{trimmed}{suffix}")
}

/// Format a share in `0.0..=1.0` as percentage (`"<1%"` for tiny non-zero shares).
pub fn format_share(share: f64) -> String {
    if share > 0.0 && share < 0.01 {
        "<1%".to_string()
    } else {
        format!("{}%", (share.clamp(0.0, 1.0) * 100.0).round() as i64)
    }
}

/// Sample a series of values into dense `(x_norm, y_value)` points in `x ∈ [0, 1]`.
/// When `smooth` is true, uses Fritsch-Carlson monotone cubic Hermite interpolation so
/// curves never overshoot past neighboring data points.
pub fn sample_monotone_curve(values: &[f64], smooth: bool, max_samples: usize) -> Vec<(f64, f64)> {
    if values.is_empty() {
        return Vec::new();
    }
    if values.len() == 1 {
        return vec![(0.0, values[0]), (1.0, values[0])];
    }
    let last = values.len() - 1;
    let step = 1.0 / last as f64;
    if !smooth {
        return values
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64 * step, v))
            .collect();
    }

    let mut slopes = Vec::with_capacity(last);
    for i in 0..last {
        slopes.push((values[i + 1] - values[i]) / step);
    }

    let mut tangents = vec![0.0f64; values.len()];
    if last == 1 {
        tangents[0] = slopes[0];
        tangents[1] = slopes[0];
    } else {
        for i in 1..last {
            let s0 = slopes[i - 1];
            let s1 = slopes[i];
            if s0 * s1 > 0.0 {
                let sign = s0.signum() + s1.signum();
                let m = s0.abs().min(s1.abs()).min((s0 + s1).abs() * 0.25);
                tangents[i] = sign * m;
            }
        }
        tangents[0] = (3.0 * slopes[0] - tangents[1]) * 0.5;
        tangents[last] = (3.0 * slopes[last - 1] - tangents[last - 1]) * 0.5;
    }

    let per_seg = ((max_samples.max(last) as f64 / last as f64).round() as usize).clamp(1, 16);
    let mut out = Vec::with_capacity(last * per_seg + 1);
    for i in 0..last {
        let low = values[i].min(values[i + 1]);
        let high = values[i].max(values[i + 1]);
        for s in 0..per_seg {
            let t = s as f64 / per_seg as f64;
            let t2 = t * t;
            let t3 = t2 * t;
            let y = (2.0 * t3 - 3.0 * t2 + 1.0) * values[i]
                + (t3 - 2.0 * t2 + t) * step * tangents[i]
                + (3.0 * t2 - 2.0 * t3) * values[i + 1]
                + (t3 - t2) * step * tangents[i + 1];
            out.push(((i as f64 + t) * step, y.clamp(low, high)));
        }
    }
    out.push((1.0, values[last]));
    out
}

/// Evaluate a sampled `(x, y)` curve at any `x ∈ [0, 1]` using binary search + linear interpolation.
pub fn sample_curve_at(curve: &[(f64, f64)], x: f64) -> f64 {
    if curve.is_empty() {
        return 0.0;
    }
    if x <= curve[0].0 {
        return curve[0].1;
    }
    let last = curve.len() - 1;
    if x >= curve[last].0 {
        return curve[last].1;
    }
    let mut lo = 0usize;
    let mut hi = last;
    while hi - lo > 1 {
        let mid = (lo + hi) >> 1;
        if curve[mid].0 < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (x0, y0) = curve[lo];
    let (x1, y1) = curve[hi];
    if (x1 - x0).abs() <= 1e-12 {
        y1
    } else {
        y0 + (y1 - y0) * ((x - x0) / (x1 - x0))
    }
}

/// Slice a screen-space polyline by arc-length progress `t ∈ [0.0, 1.0]`, returning the prefix points.
pub fn slice_polyline_by_progress(pts: &[Point<Pixels>], progress: f32) -> Vec<Point<Pixels>> {
    let p = progress.clamp(0.0, 1.0);
    if pts.len() < 2 || p <= 0.0005 {
        return Vec::new();
    }
    if p >= 0.9995 {
        return pts.to_vec();
    }
    let mut seg_lens = Vec::with_capacity(pts.len() - 1);
    let mut total = 0.0f32;
    for w in pts.windows(2) {
        let dx: f32 = (w[1].x - w[0].x).into();
        let dy: f32 = (w[1].y - w[0].y).into();
        let d = dx.hypot(dy);
        seg_lens.push(d);
        total += d;
    }
    let mut remaining = total * p;
    let mut out = vec![pts[0]];
    for (i, &len) in seg_lens.iter().enumerate() {
        if remaining <= len || i + 1 == seg_lens.len() {
            let frac = if len > 1e-4 {
                (remaining / len).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let x0: f32 = pts[i].x.into();
            let y0: f32 = pts[i].y.into();
            let x1: f32 = pts[i + 1].x.into();
            let y1: f32 = pts[i + 1].y.into();
            out.push(point(px(x0 + (x1 - x0) * frac), px(y0 + (y1 - y0) * frac)));
            break;
        }
        out.push(pts[i + 1]);
        remaining -= len;
    }
    out
}

/// Build a stroked polyline path in GPUI.
pub fn build_polyline_stroke(pts: &[Point<Pixels>], stroke_width: f32) -> Option<Path> {
    if pts.len() < 2 {
        return None;
    }
    let mut pb = PathBuilder::stroke(px(stroke_width));
    pb.move_to(pts[0]);
    for &p in &pts[1..] {
        pb.line_to(p);
    }
    pb.build().ok()
}

/// Build a dashed polyline as individual short dash paths.
pub fn build_dashed_polyline(
    pts: &[Point<Pixels>],
    stroke_width: f32,
    dash_px: f32,
    gap_px: f32,
) -> Vec<Path> {
    if pts.len() < 2 {
        return Vec::new();
    }
    let mut paths = Vec::new();
    let period = (dash_px + gap_px).max(2.0);
    let mut dist = 0.0f32;
    for w in pts.windows(2) {
        let x0: f32 = w[0].x.into();
        let y0: f32 = w[0].y.into();
        let x1: f32 = w[1].x.into();
        let y1: f32 = w[1].y.into();
        let seg = (x1 - x0).hypot(y1 - y0);
        if seg <= 1e-4 {
            continue;
        }
        let mut cursor = 0.0f32;
        while cursor < seg {
            let phase = (dist + cursor) % period;
            if phase < dash_px {
                let take = (dash_px - phase).min(seg - cursor);
                let t0 = cursor / seg;
                let t1 = (cursor + take) / seg;
                let mut pb = PathBuilder::stroke(px(stroke_width));
                pb.move_to(point(px(x0 + (x1 - x0) * t0), px(y0 + (y1 - y0) * t0)));
                pb.line_to(point(px(x0 + (x1 - x0) * t1), px(y0 + (y1 - y0) * t1)));
                if let Ok(path) = pb.build() {
                    paths.push(path);
                }
                cursor += take;
            } else {
                cursor += (period - phase).min(seg - cursor);
            }
        }
        dist += seg;
    }
    paths
}

/// Build a closed area fill path beneath a polyline down to `baseline_y`.
pub fn build_area_fill(pts: &[Point<Pixels>], baseline_y: Pixels) -> Option<Path> {
    if pts.len() < 2 {
        return None;
    }
    let mut pb = PathBuilder::fill();
    pb.move_to(pts[0]);
    for &p in &pts[1..] {
        pb.line_to(p);
    }
    let last = *pts.last().unwrap();
    pb.line_to(point(last.x, baseline_y));
    pb.line_to(point(pts[0].x, baseline_y));
    pb.close();
    pb.build().ok()
}

/// Build a closed ribbon/band fill path bounded by an `upper` polyline (left to right)
/// and a `lower` polyline (right to left). Used by `Streamgraph` and `BrushChart`.
pub fn build_band_fill(upper: &[Point<Pixels>], lower: &[Point<Pixels>]) -> Option<Path> {
    if upper.len() < 2 || lower.len() < 2 {
        return None;
    }
    let mut pb = PathBuilder::fill();
    pb.move_to(upper[0]);
    for &p in &upper[1..] {
        pb.line_to(p);
    }
    for &p in lower.iter().rev() {
        pb.line_to(p);
    }
    pb.close();
    pb.build().ok()
}

/// Build a filled circle path centered at `(cx, cy)` with radius `r`.
pub fn build_circle_fill(cx: f32, cy: f32, r: f32, steps: usize) -> Option<Path> {
    if r <= 0.1 {
        return None;
    }
    let n = steps.max(12);
    let mut pb = PathBuilder::fill();
    for i in 0..n {
        let a = (i as f32 / n as f32) * TAU;
        let pt = point(px(cx + r * a.cos()), px(cy + r * a.sin()));
        if i == 0 {
            pb.move_to(pt);
        } else {
            pb.line_to(pt);
        }
    }
    pb.close();
    pb.build().ok()
}

/// Build a stroked circular arc sampled smoothly between `start_deg` and `end_deg`
/// (clockwise from 12 o'clock, matching Arc `Gauge` convention: `-135°` to `+135°`).
pub fn build_clock_arc_stroke(
    cx: f32,
    cy: f32,
    radius: f32,
    start_deg: f32,
    end_deg: f32,
    stroke_width: f32,
    segments: usize,
) -> Option<Path> {
    if (end_deg - start_deg).abs() < 0.05 {
        return None;
    }
    let n = segments.max(8);
    let mut pb = PathBuilder::stroke(px(stroke_width));
    for i in 0..=n {
        let deg = start_deg + (end_deg - start_deg) * (i as f32 / n as f32);
        let rad = deg.to_radians();
        let x = cx + radius * rad.sin();
        let y = cy - radius * rad.cos();
        let pt = point(px(x), px(y));
        if i == 0 {
            pb.move_to(pt);
        } else {
            pb.line_to(pt);
        }
    }
    pb.build().ok()
}

/// Build a filled annular sector polygon between normalized turns `[t0, t1]` (`0.0` at 12 o'clock,
/// clockwise) with outer radius `outer_r`, inner radius `inner_r`, and angular gap inset `gap_px`.
pub fn build_annular_sector_fill(
    cx: f32,
    cy: f32,
    outer_r: f32,
    inner_r: f32,
    t0: f32,
    t1: f32,
    gap_px: f32,
) -> Option<Path> {
    let turns = (t1 - t0).clamp(0.0, 1.0);
    if turns <= 1e-4 || outer_r <= inner_r + 0.5 {
        return None;
    }
    let a0 = t0 * TAU - FRAC_PI_2;
    let a1 = t1 * TAU - FRAC_PI_2;
    let gap_half = if turns >= 0.999 {
        0.0
    } else {
        (gap_px * 0.5).min(((1.0 - turns) * TAU * outer_r) * 0.5)
    };

    let d_out = if outer_r > 1.0 {
        (gap_half / outer_r).min((a1 - a0) * 0.45)
    } else {
        0.0
    };
    let d_in = if inner_r > 1.0 {
        (gap_half / inner_r).min((a1 - a0) * 0.45)
    } else {
        0.0
    };

    let oa0 = a0 + d_out;
    let oa1 = a1 - d_out;
    let ia0 = a0 + d_in;
    let ia1 = a1 - d_in;
    if oa1 <= oa0 + 1e-4 {
        return None;
    }

    let steps = ((turns * 72.0).ceil() as usize).clamp(8, 96);
    let mut pb = PathBuilder::fill();
    for i in 0..=steps {
        let a = oa0 + (oa1 - oa0) * (i as f32 / steps as f32);
        let pt = point(px(cx + outer_r * a.cos()), px(cy + outer_r * a.sin()));
        if i == 0 {
            pb.move_to(pt);
        } else {
            pb.line_to(pt);
        }
    }
    if ia1 > ia0 + 1e-4 {
        for i in (0..=steps).rev() {
            let a = ia0 + (ia1 - ia0) * (i as f32 / steps as f32);
            pb.line_to(point(
                px(cx + inner_r * a.cos()),
                px(cy + inner_r * a.sin()),
            ));
        }
    } else {
        let mid = (a0 + a1) * 0.5;
        let tip_r = inner_r.max(gap_half / ((a1 - a0) * 0.5).sin().max(0.05));
        pb.line_to(point(
            px(cx + tip_r.min(outer_r) * mid.cos()),
            px(cy + tip_r.min(outer_r) * mid.sin()),
        ));
    }
    pb.close();
    pb.build().ok()
}

/// Lightweight damped harmonic oscillator for per-instance interactive chart animations
/// (swell, morph, lift, presence, reveal) integrated directly in component state.
#[derive(Clone, Copy, Debug)]
pub struct ChartSpring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
}

impl ChartSpring {
    pub const fn new(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub fn position(&self) -> f32 {
        self.value
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 0.002 && self.velocity.abs() < 0.01
    }

    pub fn is_settled_at(&self, target: f32, eps: f32) -> bool {
        (self.value - target).abs() <= eps && self.velocity.abs() <= eps * 4.0
    }

    /// Semi-implicit Euler step derived from `(visual_duration_secs, bounce)`.
    pub fn step_to(&mut self, target: f32, duration_secs: f32, bounce: f32, dt_secs: f32) {
        self.target = target;
        let dt = dt_secs.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return;
        }
        let dur = duration_secs.max(0.05);
        let omega = std::f32::consts::TAU / (dur * 1.2);
        let stiffness = omega * omega;
        let damping = 2.0 * (1.0 - bounce.clamp(-0.5, 0.85)) * omega;
        // Sub-step for numerical stability
        let steps = 4usize;
        let h = dt / steps as f32;
        for _ in 0..steps {
            let accel = -stiffness * (self.value - target) - damping * self.velocity;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
        if (self.value - target).abs() < 0.001 && self.velocity.abs() < 0.005 {
            self.value = target;
            self.velocity = 0.0;
        }
    }

    pub fn step(&mut self, duration_secs: f32, bounce: f32, dt_secs: f32) {
        let t = self.target;
        self.step_to(t, duration_secs, bounce, dt_secs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_math_scales_formatting_and_monotone_curve() {
        let sc = nice_scale(0.0, 93.0, 4);
        assert_eq!(sc.min, 0.0);
        assert_eq!(sc.max, 100.0);
        assert_eq!(sc.ticks, vec![0.0, 25.0, 50.0, 75.0, 100.0]);

        let pos = nice_scale_positive(64.0);
        assert_eq!(pos.min, 0.0);
        assert!(pos.max >= 64.0 && pos.ticks.len() <= 5);

        assert_eq!(format_grouped(12_345.0, 0), "12,345");
        assert_eq!(format_grouped(-4200.5, 1), "-4,200.5");
        assert_eq!(format_compact(1_260.0), "1.3K");
        assert_eq!(format_compact(2_000_000.0), "2M");
        assert_eq!(format_share(0.004), "<1%");
        assert_eq!(format_share(0.376), "38%");

        let curve = sample_monotone_curve(&[10.0, 50.0, 20.0, 20.0, 80.0], true, 64);
        assert!(curve.len() >= 5);
        // Monotone clamp guarantees no point swings outside [10, 80]
        assert!(curve.iter().all(|&(_, y)| (10.0..=80.0).contains(&y)));
        assert!((sample_curve_at(&curve, 0.0) - 10.0).abs() < 1e-6);
        assert!((sample_curve_at(&curve, 1.0) - 80.0).abs() < 1e-6);
    }
}
