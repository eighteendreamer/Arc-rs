//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Motion primitives layered over `gpui_kit::base::motion`:
//! 1. CubicBezier easing
//! 2. Spring adapter (stiffness/damping & visualDuration/bounce)
//! 3. MotionValue + map + velocity
//! 4. Presence convention
//! 5. Layout (FLIP + window-level `layoutId` registry)
//! 6. Transform (hybrid translate/scale/SVG/path)
//! 7. Blur / backdrop unified fallback
//! 8. Gradients & edge-fade mask
//! 9. Drag gesture + rubber-band + Motion inertia
//! 10. `in_view` scroll visibility
//! 11. Path truncation (`pathLength`) & morphing (`icon-morph`)
//! 12. Reduced motion + MotionClock (0.25x slow-mo) + curve tracing

pub mod alpha_mask;
pub mod bezier;
pub mod blur;
pub mod clock;
pub mod drag;
pub mod exponential;
pub mod gradient;
pub mod in_view;
pub mod layout;
pub mod path;
pub mod presence;
pub mod reduced_motion;
pub mod scroll;
pub use scroll::scroll_chain_handler;
pub mod spring;
pub mod trace;
pub mod transform;
pub use exponential::ExponentialSmoother;
pub mod tween;
pub use tween::{ScalarTween, TweenEase};
pub mod value;

pub use bezier::CubicBezier;
pub use blur::{BackdropFallback, BlurEffect, BlurFallback};
pub use clock::{MotionClock, motion_now, set_time_scale, time_scale};
pub use drag::{
    DragConstraints, DragSample, DragTracker, InertiaConfig, InertiaSolver, project_deceleration,
    rubber_band, rubber_band_signed,
};
pub use gradient::{
    ConicGradientSpec, EdgeFadeMask, EdgeFadeSide, GradientStop, RadialGradientSpec,
    paint_conic_gradient, paint_radial_gradient,
};
pub use in_view::{InViewConfig, InViewState, InViewTracker, intersection_ratio};
pub use layout::{
    LayoutFlipSample, LayoutRegistry, LayoutSnapshot, LayoutTarget, sample_shared_layout,
};
pub use path::{PathPoint, PolylinePath};
pub use presence::{ArcPresence, ArcPresenceConfig, ArcPresenceSample};
pub use reduced_motion::{ReducedMotionChoice, is_reduced_motion, set_reduced_motion};
pub use spring::{
    SpringChannelState, SpringSample, SpringSolver, arc_measured_spring, arc_spring,
    arc_spring_with_options, arc_transition,
};
pub use trace::{CurveSample, CurveTrace, max_curve_error_pct};
pub use transform::{
    Transform2D, TransformOrigin, scaled_bounds, scaled_corners, svg_transform_matrix,
};
pub use value::{MotionValue, map_range};
