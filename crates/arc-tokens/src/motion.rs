//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Motion tokens from `registry/motion-tokens.ts` and `registry/foundation.css`,
//! including Motion's exact `visualDuration + bounce` → `(stiffness, damping)` formula.

use std::time::Duration;

use gpui_kit::{
    Pixels, SpringConfig,
    base::{Easing, LinearStop, Spring},
    px,
};

/// Motion's minimum damping ratio guard (`springDefaults.minDamping`).
const MIN_DAMPING_RATIO: f64 = 0.05;
const ROOT_ITERATIONS: usize = 12;

/// Cubic-bezier control points `(x1, y1, x2, y2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezierSpec {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezierSpec {
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub fn to_base_easing(self) -> Easing {
        Easing::cubic_bezier(self.x1, self.y1, self.x2, self.y2)
            .expect("Arc cubic-bezier token has valid control points")
    }
}

/// Resolved physical parameters of a spring (`stiffness`, `damping`, `mass`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringPhysics {
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    /// Motion ignores inherited velocity for time-defined springs (`visualDuration` / `duration`).
    pub is_time_defined: bool,
}

impl SpringPhysics {
    pub fn damping_ratio(self) -> f32 {
        self.damping / (2.0 * (self.stiffness * self.mass).sqrt())
    }

    pub fn undamped_angular_freq(self) -> f32 {
        (self.stiffness / self.mass).sqrt()
    }

    /// Natural period `2π / ω₀`, used by `gpui_kit::base::Spring::new(response)`.
    pub fn response(self) -> Duration {
        let omega0 = self.undamped_angular_freq();
        if omega0 <= 0.0 || !omega0.is_finite() {
            return Duration::ZERO;
        }
        Duration::from_secs_f32(std::f32::consts::TAU / omega0)
    }

    pub fn to_gpui_config(self) -> SpringConfig {
        SpringConfig::new(self.stiffness, self.damping, self.mass)
    }

    pub fn to_base_spring(self) -> Spring {
        Spring::new(self.response()).with_damping(self.damping_ratio())
    }
}

/// Spring specification supporting both Arc/Motion forms:
/// - Physics-defined (`stiffness`, `damping`, `mass`)
/// - Time-defined (`visual_duration_secs`, `bounce`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpringSpec {
    Physics {
        stiffness: f32,
        damping: f32,
        mass: f32,
    },
    Visual {
        visual_duration_secs: f32,
        bounce: f32,
    },
}

impl SpringSpec {
    pub const fn physics(stiffness: f32, damping: f32) -> Self {
        Self::Physics {
            stiffness,
            damping,
            mass: 1.0,
        }
    }

    pub const fn physics_with_mass(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self::Physics {
            stiffness,
            damping,
            mass,
        }
    }

    pub const fn visual(visual_duration_secs: f32, bounce: f32) -> Self {
        Self::Visual {
            visual_duration_secs,
            bounce,
        }
    }

    /// Motion 的 `duration`（非 visualDuration）+ bounce，单位秒。
    /// 调用方须在指定时长结束时落到目标；该类弹簧从静止开始。
    pub fn duration(duration_secs: f32, bounce: f32) -> Self {
        let t = if duration_secs.is_finite() {
            duration_secs.clamp(0.01, 10.0)
        } else {
            0.3
        } as f64;
        let bounce = if bounce.is_finite() {
            bounce.clamp(-0.95, 0.95)
        } else {
            0.0
        };
        let z = bounce_to_damping_ratio(f64::from(bounce));
        let mut w = 5.0 / t;
        // Motion findSpring: 从零速度求包络达到0.001的频率，11次Newton迭代。
        for _ in 1..ROOT_ITERATIONS {
            let decay = (-w * z.min(1.0) * t).exp();
            let (envelope, derivative) = if z < 1.0 {
                let root = (1.0 - z * z).sqrt();
                let env = 0.001 - z / root * decay;
                (env, z * z * t * decay / root)
            } else {
                let decay = (-w * t).exp();
                (-0.001 + decay * (w * t + 1.0), -w * t * t * decay)
            };
            w -= envelope / derivative;
        }
        w *= overdamped_freq_scale(z, w * t);
        if !w.is_finite() || w <= 0.0 {
            return Self::physics(100.0, 10.0);
        }
        Self::physics((w * w) as f32, (2.0 * z * w) as f32)
    }

    /// Convert to explicit physics while keeping `is_time_defined = false` so callers
    /// can hand off gesture velocity (matching `elastic-slider`'s `physical(...)` helper).
    pub fn as_physical(self) -> Self {
        let resolved = self.resolve();
        Self::Physics {
            stiffness: resolved.stiffness,
            damping: resolved.damping,
            mass: resolved.mass,
        }
    }

    /// Resolve to `(stiffness, damping, mass)` using Motion's exact formula from
    /// `motion-dom/dist/es/animation/generators/spring.mjs`.
    pub fn resolve(self) -> SpringPhysics {
        match self {
            Self::Physics {
                stiffness,
                damping,
                mass,
            } => SpringPhysics {
                stiffness,
                damping,
                mass,
                is_time_defined: false,
            },
            Self::Visual {
                visual_duration_secs,
                bounce,
            } => {
                let (stiffness, damping) =
                    resolve_visual_spring(f64::from(visual_duration_secs), f64::from(bounce));
                SpringPhysics {
                    stiffness: stiffness as f32,
                    damping: damping as f32,
                    mass: 1.0,
                    is_time_defined: true,
                }
            }
        }
    }

    pub fn to_gpui_config(self) -> SpringConfig {
        self.resolve().to_gpui_config()
    }

    pub fn to_base_spring(self) -> Spring {
        self.resolve().to_base_spring()
    }
}

/// Maps `bounce` in `(-1, 1)` to a damping ratio identically to Motion / SwiftUI.
fn bounce_to_damping_ratio(bounce: f64) -> f64 {
    if bounce < 0.0 {
        1.0 / (1.0 + bounce).max(MIN_DAMPING_RATIO)
    } else {
        (1.0 - bounce).max(MIN_DAMPING_RATIO)
    }
}

/// Scales an overdamped spring's undamped frequency identically to Motion's `overdampedFreqScale`.
fn overdamped_freq_scale(damping_ratio: f64, critical_freq_time: f64) -> f64 {
    if !damping_ratio.is_finite() || damping_ratio <= 1.0 {
        return 1.0;
    }
    let root = (damping_ratio * damping_ratio - 1.0).sqrt();
    let slow = damping_ratio - root;
    let fast = damping_ratio + root;
    let target = 2.0 * root * (-critical_freq_time).exp() * (1.0 + critical_freq_time);
    let mut result = critical_freq_time;
    for _ in 1..ROOT_ITERATIONS {
        let envelope = fast * (-slow * result).exp() - slow * (-fast * result).exp() - target;
        let derivative = (-fast * result).exp() - (-slow * result).exp();
        result -= envelope / derivative;
    }
    result / critical_freq_time
}

/// Exact port of Motion's `getSpringOptions` visualDuration + bounce resolution:
/// ```js
/// const dampingRatio = bounceToDampingRatio(bounce || 0);
/// const root = ((2 * Math.PI) / (visualDuration * 1.2))
///     * overdampedFreqScale(dampingRatio, (2 * Math.PI) / 1.2);
/// stiffness = root * root;
/// damping = 2 * dampingRatio * Math.sqrt(stiffness);
/// ```
pub fn resolve_visual_spring(visual_duration_secs: f64, bounce: f64) -> (f64, f64) {
    let damping_ratio = bounce_to_damping_ratio(bounce);
    let critical_freq_time = std::f64::consts::TAU / 1.2;
    let root = (std::f64::consts::TAU / (visual_duration_secs * 1.2))
        * overdamped_freq_scale(damping_ratio, critical_freq_time);
    let stiffness = root * root;
    let damping = 2.0 * damping_ratio * stiffness.sqrt();
    (stiffness, damping)
}

/// Duration tokens from `motion-tokens.ts` and `foundation.css`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DurationTokens {
    pub instant: Duration,
    pub fast: Duration,
    pub exit: Duration,
    pub standard: Duration,
    pub considered: Duration,
    /// `--duration-spring: 580ms` from `foundation.css`
    pub spring: Duration,
}

impl DurationTokens {
    pub const DEFAULT: Self = Self {
        instant: Duration::from_millis(120),
        fast: Duration::from_millis(160),
        exit: Duration::from_millis(180),
        standard: Duration::from_millis(240),
        considered: Duration::from_millis(480),
        spring: Duration::from_millis(580),
    };
}

impl Default for DurationTokens {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Cubic-bezier & CSS spring easing curves from `motion-tokens.ts` and `foundation.css`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EaseTokens {
    pub enter: CubicBezierSpec,
    pub exit: CubicBezierSpec,
    pub standard: CubicBezierSpec,
    pub in_out: CubicBezierSpec,
}

impl EaseTokens {
    pub const DEFAULT: Self = Self {
        enter: CubicBezierSpec::new(0.16, 1.0, 0.3, 1.0),
        exit: CubicBezierSpec::new(0.7, 0.0, 0.84, 0.0),
        standard: CubicBezierSpec::new(0.22, 1.0, 0.36, 1.0),
        in_out: CubicBezierSpec::new(0.65, 0.0, 0.35, 1.0),
    };

    /// `--ease-spring` 37-stop critically-damped `linear(...)` curve from `foundation.css`.
    pub const SPRING_LINEAR_STOPS: [f32; 37] = [
        0.0, 0.0213, 0.0739, 0.1443, 0.2235, 0.305, 0.3849, 0.4606, 0.5305, 0.594, 0.6508, 0.7011,
        0.7452, 0.7836, 0.8168, 0.8454, 0.8699, 0.8907, 0.9084, 0.9234, 0.9361, 0.9467, 0.9557,
        0.9632, 0.9694, 0.9747, 0.979, 0.9826, 0.9857, 0.9882, 0.9902, 0.992, 0.9934, 0.9946,
        0.9955, 0.9963, 1.0,
    ];

    pub fn spring_linear_easing() -> Easing {
        Easing::linear_stops(Self::SPRING_LINEAR_STOPS.into_iter().map(LinearStop::new))
            .expect("static Arc --ease-spring stops are valid")
    }
}

impl Default for EaseTokens {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Spring presets from `motion-tokens.ts`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringTokens {
    pub responsive: SpringSpec,
    pub gentle: SpringSpec,
    pub snappy: SpringSpec,
    pub smooth: SpringSpec,
    pub morph: SpringSpec,
}

impl SpringTokens {
    pub const DEFAULT: Self = Self {
        responsive: SpringSpec::physics(520.0, 44.0),
        gentle: SpringSpec::physics(340.0, 34.0),
        snappy: SpringSpec::visual(0.26, 0.0),
        smooth: SpringSpec::visual(0.40, 0.0),
        morph: SpringSpec::visual(0.42, 0.0),
    };
}

impl Default for SpringTokens {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Stagger step tokens from `motion-tokens.ts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaggerTokens {
    pub char: Duration,
    pub word: Duration,
    pub line: Duration,
    pub item: Duration,
}

impl StaggerTokens {
    pub const DEFAULT: Self = Self {
        char: Duration::from_millis(16),
        word: Duration::from_millis(40),
        line: Duration::from_millis(80),
        item: Duration::from_millis(35),
    };
}

impl Default for StaggerTokens {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Blur radii tokens (in px) from `motion-tokens.ts`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlurTokens {
    pub subtle: Pixels,
    pub soft: Pixels,
    pub text: Pixels,
}

impl BlurTokens {
    pub const DEFAULT: Self = Self {
        subtle: px(2.0),
        soft: px(4.0),
        text: px(8.0),
    };
}

impl Default for BlurTokens {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Aggregated Arc motion tokens matching `motionTokens` in `motion-tokens.ts`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcMotionTokens {
    pub duration: DurationTokens,
    pub ease: EaseTokens,
    pub spring: SpringTokens,
    pub stagger: StaggerTokens,
    pub blur: BlurTokens,
}

impl ArcMotionTokens {
    pub const DEFAULT: Self = Self {
        duration: DurationTokens::DEFAULT,
        ease: EaseTokens::DEFAULT,
        spring: SpringTokens::DEFAULT,
        stagger: StaggerTokens::DEFAULT,
        blur: BlurTokens::DEFAULT,
    };
}

impl Default for ArcMotionTokens {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_springs_match_motion_envelope_not_visual_duration() {
        for duration in [0.2, 0.3, 0.4, 1.0] {
            let p = SpringSpec::duration(duration, 0.).resolve();
            let w = f64::from(p.stiffness).sqrt();
            let t = f64::from(duration);
            assert!(((-w * t).exp() * (1. + w * t) - 0.001).abs() < 1e-7);
            assert!((p.damping_ratio() - 1.).abs() < 1e-5);
            for bounce in [0.2, 0.55, 0.8] {
                let p = SpringSpec::duration(duration, bounce).resolve();
                let z = 1. - f64::from(bounce);
                let w = f64::from(p.stiffness).sqrt();
                assert!((z / (1. - z * z).sqrt() * (-w * z * t).exp() - 0.001).abs() < 1e-7);
            }
        }
        let p = SpringSpec::duration(f32::NAN, f32::NAN).resolve();
        assert!(p.stiffness.is_finite() && p.damping.is_finite());
    }

    #[test]
    fn visual_duration_zero_bounce_matches_motion_formula() {
        // Motion: root = 2*pi / (visualDuration * 1.2); stiffness = root^2; damping = 2 * root
        for vd in [0.26_f64, 0.40_f64, 0.42_f64] {
            let root = std::f64::consts::TAU / (vd * 1.2);
            let expected_k = root * root;
            let expected_c = 2.0 * root;
            let (k, c) = resolve_visual_spring(vd, 0.0);
            assert!(
                (k - expected_k).abs() < 1e-9,
                "stiffness mismatch for vd={vd}: got {k}, expected {expected_k}"
            );
            assert!(
                (c - expected_c).abs() < 1e-9,
                "damping mismatch for vd={vd}: got {c}, expected {expected_c}"
            );
        }
    }

    #[test]
    fn visual_duration_positive_and_negative_bounce_match_motion() {
        // ElasticSlider snapBack: visualDuration=0.5, bounce=0.42
        let (k, c) = resolve_visual_spring(0.5, 0.42);
        let root = std::f64::consts::TAU / (0.5 * 1.2);
        assert!((k - root * root).abs() < 1e-6);
        assert!((c - 2.0 * (1.0 - 0.42) * root).abs() < 1e-6);

        // Overdamped (bounce = -0.3): dampingRatio = 1 / 0.7 > 1, frequency is scaled up
        let (k_crit, _) = resolve_visual_spring(0.4, 0.0);
        let (k_over, c_over) = resolve_visual_spring(0.4, -0.3);
        assert!(
            k_over > k_crit,
            "overdamped spring should scale up undamped freq"
        );
        let zeta = c_over / (2.0 * k_over.sqrt());
        assert!((zeta - (1.0 / 0.7)).abs() < 1e-6);
    }

    #[test]
    fn spring_specs_convert_cleanly_to_gpui_and_base() {
        let tokens = ArcMotionTokens::DEFAULT;
        let snappy = tokens.spring.snappy.resolve();
        assert!(snappy.is_time_defined);
        assert!((snappy.damping_ratio() - 1.0).abs() < 1e-4);

        let responsive = tokens.spring.responsive.resolve();
        assert!(!responsive.is_time_defined);
        assert_eq!(responsive.stiffness, 520.0);
        assert_eq!(responsive.damping, 44.0);

        let cfg = tokens.spring.morph.to_gpui_config();
        assert!(cfg.stiffness > 150.0 && cfg.stiffness < 160.0);
        let _base = tokens.spring.morph.to_base_spring();
    }

    #[test]
    fn spring_linear_easing_builds_and_samples_endpoints() {
        let ease = EaseTokens::spring_linear_easing();
        assert!((ease.sample(0.0) - 0.0).abs() < 1e-5);
        assert!((ease.sample(1.0) - 1.0).abs() < 1e-5);
        assert!(ease.sample(0.5) > 0.8);
    }
}
