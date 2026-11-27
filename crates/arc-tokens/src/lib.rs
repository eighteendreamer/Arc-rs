//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Design and motion tokens for Arc-rs (`foundation.css` + `motion-tokens.ts`).

pub mod color;
pub mod motion;
pub mod scale;
pub mod theme;

pub use color::{Accent, ArcColors, ChartSeries, GradientSpec, ThemeMode, hex, oklab_mix, oklch};
pub use motion::{
    ArcMotionTokens, BlurTokens, CubicBezierSpec, DurationTokens, EaseTokens, SpringPhysics,
    SpringSpec, SpringTokens, StaggerTokens, resolve_visual_spring,
};
pub use scale::{ControlHeights, FocusTokens, Radii, Shadows, Spacing, Typography};
pub use theme::{ActiveArcTheme, ArcTheme, install_arc_theme};
