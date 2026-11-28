//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Spacing, radii, control heights, typography, shadows, and focus outline tokens from `foundation.css`.

use gpui_kit::{BoxShadow, Pixels, point, px};

use crate::color::{ThemeMode, oklch};

/// Spacing scale (`--space-1` .. `--space-24`, assuming 1rem = 16px).
pub struct Spacing;

impl Spacing {
    pub const S1: Pixels = px(4.0);
    pub const S2: Pixels = px(8.0);
    pub const S3: Pixels = px(12.0);
    pub const S4: Pixels = px(16.0);
    pub const S5: Pixels = px(20.0);
    pub const S6: Pixels = px(24.0);
    pub const S8: Pixels = px(32.0);
    pub const S10: Pixels = px(40.0);
    pub const S12: Pixels = px(48.0);
    pub const S16: Pixels = px(64.0);
    pub const S20: Pixels = px(80.0);
    pub const S24: Pixels = px(96.0);
}

/// Corner radii (`--radius-*`, compact shadcn/ui-aligned scale).
pub struct Radii;

impl Radii {
    /// Control radius for buttons, inputs, checkboxes, and triggers (`8px`, shadcn `rounded-md/lg`).
    pub const CONTROL: Pixels = px(8.0);
    /// Panel radius for menus, popovers, cards, and dropdown trays (`10px`, shadcn `rounded-xl` compact).
    pub const PANEL: Pixels = px(10.0);
    /// Surface radius for dialogs, sheets, and large containers (`12px`).
    pub const SURFACE: Pixels = px(12.0);
    /// Full pill / circle radius (`9999px`).
    pub const PILL: Pixels = px(9999.0);
}

/// Control heights (`--control-height-*`, compact shadcn/ui-aligned scale).
pub struct ControlHeights;

impl ControlHeights {
    /// Small control height (`32px`, shadcn `h-8`).
    pub const SM: Pixels = px(32.0);
    /// Default control height (`36px`, shadcn `h-9`).
    pub const MD: Pixels = px(36.0);
    /// Large control height (`40px`, shadcn `h-10`).
    pub const LG: Pixels = px(40.0);
}

/// Typography tokens (`--font-*`, `--text-*`, `--tracking-*`, `--leading-*`).
pub struct Typography;

impl Typography {
    pub const FONT_DISPLAY: &'static str = "Geist Variable";
    pub const FONT_BODY: &'static str = "Inter Variable";

    /// Display family that actually exists on the running platform. Arc's `Geist` is not bundled,
    /// so asking for it only ever produced a silent fallback (and, on Windows, synthetic weights).
    pub fn display_family() -> &'static str {
        #[cfg(target_os = "windows")]
        {
            "Segoe UI Variable Display"
        }
        #[cfg(target_os = "macos")]
        {
            ".AppleSystemUIFont"
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            "Noto Sans"
        }
    }

    /// Body family matching [`Self::display_family`].
    pub fn body_family() -> &'static str {
        #[cfg(target_os = "windows")]
        {
            "Segoe UI Variable Text"
        }
        #[cfg(target_os = "macos")]
        {
            ".AppleSystemUIFont"
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            "Noto Sans"
        }
    }

    pub const TEXT_XS: Pixels = px(12.0);
    pub const TEXT_SM: Pixels = px(14.0);
    pub const TEXT_BASE: Pixels = px(16.0);
    pub const TEXT_LG: Pixels = px(18.0);
    pub const TEXT_XL: Pixels = px(22.0);
    pub const TEXT_2XL: Pixels = px(28.0);
    pub const TEXT_3XL: Pixels = px(36.0);
    pub const TEXT_4XL: Pixels = px(52.0);
    pub const TEXT_5XL: Pixels = px(72.0);

    pub const TRACKING_DISPLAY: f32 = -0.03;
    pub const TRACKING_BODY: f32 = -0.01;
    pub const LEADING_DISPLAY: f32 = 1.1;
    pub const LEADING_BODY: f32 = 1.4;
}

/// Keyboard focus outline defaults from `foundation.css`.
pub struct FocusTokens;

impl FocusTokens {
    pub const OUTLINE_WIDTH: Pixels = px(2.0);
    pub const OUTLINE_OFFSET: Pixels = px(2.0);
}

/// Elevation and control shadows matching `foundation.css`.
pub struct Shadows;

impl Shadows {
    pub fn resting(mode: ThemeMode) -> Vec<BoxShadow> {
        let alpha = match mode {
            ThemeMode::Light => 0.035,
            ThemeMode::Dark => 0.18,
        };
        vec![BoxShadow {
            color: oklch(0.0, 0.0, 0.0, alpha),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(2.0),
            spread_radius: px(0.0),
            inset: false,
        }]
    }

    pub fn raised(mode: ThemeMode) -> Vec<BoxShadow> {
        match mode {
            ThemeMode::Light => vec![
                BoxShadow {
                    color: oklch(0.0, 0.0, 0.0, 0.065),
                    offset: point(px(0.0), px(6.0)),
                    blur_radius: px(18.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
                BoxShadow {
                    color: oklch(0.0, 0.0, 0.0, 0.035),
                    offset: point(px(0.0), px(1.0)),
                    blur_radius: px(3.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
            ],
            ThemeMode::Dark => vec![BoxShadow {
                color: oklch(0.0, 0.0, 0.0, 0.22),
                offset: point(px(0.0), px(8.0)),
                blur_radius: px(22.0),
                spread_radius: px(0.0),
                inset: false,
            }],
        }
    }

    pub fn floating(mode: ThemeMode) -> Vec<BoxShadow> {
        match mode {
            ThemeMode::Light => vec![
                BoxShadow {
                    color: oklch(0.0, 0.0, 0.0, 0.105),
                    offset: point(px(0.0), px(20.0)),
                    blur_radius: px(48.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
                BoxShadow {
                    color: oklch(0.0, 0.0, 0.0, 0.045),
                    offset: point(px(0.0), px(3.0)),
                    blur_radius: px(10.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
            ],
            ThemeMode::Dark => vec![BoxShadow {
                color: oklch(0.0, 0.0, 0.0, 0.34),
                offset: point(px(0.0), px(22.0)),
                blur_radius: px(55.0),
                spread_radius: px(0.0),
                inset: false,
            }],
        }
    }

    pub fn control_thumb(mode: ThemeMode) -> Vec<BoxShadow> {
        let (a0, a1, a2) = match mode {
            ThemeMode::Light => (0.07, 0.14, 0.06),
            ThemeMode::Dark => (0.30, 0.35, 0.20),
        };
        vec![
            BoxShadow {
                color: oklch(0.0, 0.0, 0.0, a0),
                offset: point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(0.5),
                inset: false,
            },
            BoxShadow {
                color: oklch(0.0, 0.0, 0.0, a1),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
                inset: false,
            },
            BoxShadow {
                color: oklch(0.0, 0.0, 0.0, a2),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(6.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ]
    }
}
