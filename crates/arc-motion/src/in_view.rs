//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Scroll-viewport intersection visibility (`in_view`) for one-shot or continuous enter animations.

use gpui_kit::{Bounds, Pixels};

/// Computes the visible fraction (`0.0..=1.0`) of `element` inside `viewport`.
pub fn intersection_ratio(element: Bounds<Pixels>, viewport: Bounds<Pixels>) -> f32 {
    let ew = f32::from(element.size.width).max(0.0);
    let eh = f32::from(element.size.height).max(0.0);
    let area = ew * eh;
    if area <= 0.0 {
        return 0.0;
    }

    let inter = element.intersect(&viewport);
    let iw = f32::from(inter.size.width).max(0.0);
    let ih = f32::from(inter.size.height).max(0.0);
    ((iw * ih) / area).clamp(0.0, 1.0)
}

/// Configuration for [`InViewTracker`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InViewConfig {
    /// Minimum visible ratio in `0.0..=1.0` required to consider the element in view.
    pub amount: f32,
    /// When `true`, once triggered the element stays in view permanently.
    pub once: bool,
}

impl Default for InViewConfig {
    fn default() -> Self {
        Self {
            amount: 0.2,
            once: true,
        }
    }
}

/// Result of evaluating [`InViewTracker::evaluate`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InViewState {
    pub in_view: bool,
    pub ratio: f32,
    /// True on the exact evaluation where `in_view` transitions from `false` → `true`.
    pub just_entered: bool,
}

/// Tracks whether an element has entered its scroll viewport.
#[derive(Clone, Copy, Debug, Default)]
pub struct InViewTracker {
    config: InViewConfig,
    entered: bool,
}

impl InViewTracker {
    pub const fn new(config: InViewConfig) -> Self {
        Self {
            config,
            entered: false,
        }
    }

    pub fn evaluate(&mut self, element: Bounds<Pixels>, viewport: Bounds<Pixels>) -> InViewState {
        let ratio = intersection_ratio(element, viewport);
        let threshold = self.config.amount.clamp(0.0, 1.0);
        let visible_now = if threshold <= 0.0 {
            ratio > 0.0
        } else {
            ratio >= threshold
        };

        let prev = self.entered;
        let in_view = if self.config.once {
            self.entered = self.entered || visible_now;
            self.entered
        } else {
            self.entered = visible_now;
            visible_now
        };

        InViewState {
            in_view,
            ratio,
            just_entered: !prev && in_view,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{bounds, point, px, size};

    use super::*;

    #[test]
    fn in_view_once_latches_when_threshold_crossed() {
        let viewport = bounds(point(px(0.0), px(0.0)), size(px(400.0), px(300.0)));
        let mut tracker = InViewTracker::new(InViewConfig {
            amount: 0.25,
            once: true,
        });

        // Completely below viewport
        let off = bounds(point(px(0.0), px(350.0)), size(px(100.0), px(100.0)));
        let s0 = tracker.evaluate(off, viewport);
        assert!(!s0.in_view);
        assert!(!s0.just_entered);

        // 10% visible -> below 0.25 threshold
        let partial = bounds(point(px(0.0), px(290.0)), size(px(100.0), px(100.0)));
        let s1 = tracker.evaluate(partial, viewport);
        assert!(!s1.in_view);
        assert!((s1.ratio - 0.1).abs() < 1e-4);

        // 50% visible -> triggers once
        let half = bounds(point(px(0.0), px(250.0)), size(px(100.0), px(100.0)));
        let s2 = tracker.evaluate(half, viewport);
        assert!(s2.in_view);
        assert!(s2.just_entered);

        // Scrolled back out -> remains true because `once: true`
        let s3 = tracker.evaluate(off, viewport);
        assert!(s3.in_view);
        assert!(!s3.just_entered);
    }
}
