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

/// ThemeSwitch 按钮尺寸来自上游 CSS；场景参数为原生局部演示设计。
pub struct ThemeSwitchTokens;
impl ThemeSwitchTokens {
    pub const ICON_BUTTON: Pixels = px(38.0);
    pub const ICON_SLOT: Pixels = px(20.0);
    pub const ICON_SIZE: Pixels = px(18.0);
    pub const ICON_ENTER_SCALE: f32 = 0.7;
    pub const ICON_ANGLE: f32 = 30.0;
    pub const REVEAL_SCALE: f32 = 1.08;
    pub const ECLIPSE_X: f32 = -2.0;
    pub const SPLIT_X: f32 = 1.0;
    pub const RISE_Y: f32 = -2.0;
    pub const SCENE_HEIGHT: Pixels = px(156.0);
    pub const SCENE_WIDTH: Pixels = px(520.0);
    pub const MASK_BAND: Pixels = px(1.0);
}

/// SplitButton 上游结构与过渡参数（split-button.module.css / .tsx）。
pub struct SplitButtonTokens;

impl SplitButtonTokens {
    pub const TRIGGER_WIDTH: Pixels = px(38.0);
    pub const SECONDARY_TRIGGER_WIDTH: Pixels = px(32.0);
    pub const SECONDARY_MIN_WIDTH: Pixels = px(142.0);
    pub const MENU_MIN_WIDTH: Pixels = px(192.0);
    pub const MENU_PADDING: Pixels = px(5.0);
    pub const ITEM_PADDING: Pixels = px(11.0);
    pub const ITEM_GAP: Pixels = px(10.0);
    pub const MENU_EXIT: std::time::Duration = std::time::Duration::from_millis(130);
    pub const MORPH_WINDOW: f64 = 0.7;
    pub const GLYPH_DELAY_CAP: f64 = 0.1;
    pub const ENTER_Y: Pixels = px(5.0);
    pub const EXIT_Y: Pixels = px(-4.0);
    pub const PRESS_SCALE: f32 = 0.97;
}

/// AiOrb 参考图的本地点阵参数；动态节奏为本地设计，不冒称上游动画参数。
pub struct AiOrbTokens;

impl AiOrbTokens {
    pub const SIZE: f32 = 48.0;
    pub const MIN_SIZE: f32 = 16.0;
    pub const PARTICLES: usize = 256;
    pub const SPARSE_STRIDE: usize = 6;
    pub const SPIRAL_BANDS: usize = 4;
    pub const RADIUS: f32 = 0.44;
    pub const DOT_RADIUS: f32 = 0.016;
    pub const DEPTH_SIZE: [f32; 2] = [0.45, 1.25];
    pub const DEPTH_ALPHA: [f32; 2] = [0.06, 0.82];
    pub const CAMERA: f32 = 5.0;
    pub const TILT: f32 = 0.28;
    pub const TRANSITION_SECS: f32 = 0.24;
    pub const PERIOD_SECS: [f32; 15] = [
        20., 9., 7., 16., 13., 12., 11., 18., 16., 5., 4., 14., 12., 13., 24.,
    ];
    pub const BREATH: f32 = 0.025;
    pub const GYRO_TILT: f32 = 0.38;
    pub const SPOT_SHARPNESS: f32 = 20.0;
    pub const SPOT_DOT_GAIN: f32 = 0.85;
    pub const WAITING_FOCUS_GAIN: f32 = 1.6;
    pub const SPIRAL_ROLL: f32 = -0.85;
    pub fn preview_background() -> gpui_kit::Hsla {
        crate::hex(0x090909, 1.0)
    }
    pub const RETRY_RIPPLE: f32 = 0.055;
    pub const SURGE_RIPPLE: f32 = 0.055;
    pub const COMPACT_SCALE: f32 = 0.08;
    pub const SQUEEZE_SCALE: f32 = 0.17;
    pub const FUSE_SCALE: f32 = 0.14;
    pub const PREVIEW_ROW_HEIGHT: Pixels = px(112.0);
    pub const PREVIEW_MIN_WIDTH: Pixels = px(620.0);
    pub const PREVIEW_LABEL: Pixels = px(12.0);
    pub const PREVIEW_FONT: &'static str = "Times New Roman";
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

    /// 原生 canvas 不会像 CSS 自动钳制圆角；按实际绘制尺寸解析胶囊半径。
    /// 普通 `.rounded(Self::PILL)` 仍可保留，由样式布局层处理。
    pub fn pill_for_size(size: gpui_kit::Size<Pixels>) -> gpui_kit::Corners<Pixels> {
        gpui_kit::Corners::all(Self::PILL.min(size.width.min(size.height).max(px(0.0)) * 0.5))
    }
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
            // Noto Sans has no CJK coverage; the CJK-capable family ships as
            // fonts-noto-cjk on mainstream distros and includes full Latin.
            "Noto Sans CJK SC"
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
            "Noto Sans CJK SC"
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

/// 命令面板的紧凑布局；结构尺寸来自 Arc command-palette.module.css。
pub struct CommandPaletteTokens;

impl CommandPaletteTokens {
    pub const ROW: Pixels = ControlHeights::MD;
    pub const PANEL_RADIUS: Pixels = px(26.0);
    /// 本地安全留白：矩形滚动裁剪的四角须完全落在面板圆角内（含滚动中间态）。
    pub const RESULTS_INSET: Pixels = Spacing::S2;
    pub const MAX_WIDTH: Pixels = px(640.0);
    pub const KEYCAP: Pixels = Spacing::S5;
    pub const ICON: Pixels = Spacing::S4;
    pub const HIGHLIGHT_ENTER: std::time::Duration = std::time::Duration::from_millis(80);
    pub const HIGHLIGHT_EXIT: std::time::Duration = std::time::Duration::from_millis(100);
    pub const EXIT_Y: Pixels = px(-4.0);
    pub const HEADING: Pixels = Spacing::S6;
    pub const MAX_RESULTS: Pixels = px(342.0);
    pub const NARROW_WIDTH: Pixels = px(480.0);
    pub const EMPTY_HEIGHT: Pixels = px(128.0);
    pub const ENTER_Y: Pixels = px(6.0);
    pub const ENTER_SCALE: f32 = 0.98;
    pub const CLEAR_SCALE: f32 = 0.6;
    pub const GLIDE_ROWS: usize = 6;
}

/// 音乐播放器结构尺寸：本地设计，按用户提供的横向播放器参考图设定。
pub struct MusicPlayerTokens;
impl MusicPlayerTokens {
    pub const WIDTH: Pixels = px(744.0);
    pub const COVER: Pixels = px(228.0);
    pub const COMPACT_COVER: Pixels = px(160.0);
    pub const STACK_BELOW: f32 = 480.0;
    pub const COMPACT_BELOW: f32 = 660.0;
    pub const RADIUS: Pixels = px(28.0);
    pub const COVER_RADIUS: Pixels = px(22.0);
    pub const PLAY_SIZE: Pixels = px(64.0);
    pub const RAIL_THICKNESS: f32 = 6.0;
    pub const RAIL_ACTIVE_THICKNESS: f32 = 10.0;
}

/// P7 区块结构尺寸，来自各区块 module.css；控件保持全局紧凑比例。
pub struct BlockTokens;
impl BlockTokens {
    pub const NOTIFICATIONS_WIDTH: Pixels = px(424.0);
    pub const NOTIFICATIONS_HEIGHT: Pixels = px(590.0);
    pub const FEED_HEIGHT: Pixels = px(560.0);
    pub const PAGE_HEIGHT: Pixels = px(640.0);
    pub const PAGE_BODY_MIN: Pixels = px(600.0);
    pub const STACK_BELOW: f32 = 640.0;
    pub const CONDENSE_AT: f32 = 16.0;
    pub const EXPAND_AT: f32 = 4.0;
    pub const LEAD_MIN: f32 = 240.0;
    pub const LEAD_RETURN: f32 = 272.0;
    /// 页面头部宽度低于此值把 Follow / Share 收进溢出菜单。
    pub const ACTIONS_COLLAPSE: f32 = 520.0;
    /// 回到此宽度以上再展开，避免阈值处来回折叠。
    pub const ACTIONS_RETURN: f32 = 560.0;
    /// OTP 槽位 42×48、间距 8px，来自 otp-input.module.css。
    pub const OTP_WIDTH: Pixels = px(42.0);
    pub const OTP_HEIGHT: Pixels = px(48.0);
    pub const OTP_GAP: Pixels = px(8.0);
    pub const ROW_HEIGHT: Pixels = px(56.0);
    pub const FEATURE_WIDTH: Pixels = px(180.0);
    pub const DETAIL_HEIGHT: Pixels = px(160.0);
    pub const PANEL_WIDTH: Pixels = px(480.0);
    pub const FEED_WIDTH: Pixels = px(920.0);
    /// changelog-feed.module.css 的行栅格与月份条结构尺寸。
    pub const FEED_META_COL: Pixels = px(104.0);
    pub const FEED_CHEV_COL: Pixels = px(20.0);
    pub const FEED_ROW_GAP: Pixels = px(24.0);
    pub const FEED_MONTH_MIN_H: Pixels = px(60.0);
    pub const ART_WIDTH: f32 = 320.0;
    pub const ART_HEIGHT: f32 = 216.0;
    pub const ENTER_Y: Pixels = px(6.0);
    pub const PRESS_SCALE: f32 = 0.97;
    pub const EMPTY_WAITS_MS: [u64; 4] = [0, 1400, 1100, 1200];
    /// empty-states.module.css 的分段条和文案入场尺寸。
    pub const EMPTY_TABS_WIDTH: Pixels = px(460.0);
    pub const EMPTY_TABS_GAP: Pixels = px(2.0);
    pub const EMPTY_TABS_PADDING: Pixels = px(3.0);
    pub const EMPTY_TABS_RADIUS: Pixels = px(12.0);
    pub const EMPTY_TAB_RADIUS: Pixels = px(9.0);
    pub const EMPTY_TAB_HEIGHT: Pixels = px(30.0);
    pub const EMPTY_TAB_PADDING_MIN: f32 = 8.0;
    pub const EMPTY_TAB_PADDING_MAX: f32 = 14.0;
    pub const EMPTY_TAB_PADDING_RATIO: f32 = 0.026;
    pub const EMPTY_TABS_COMPACT_AT: f32 = 420.0;
    pub const EMPTY_TAB_COMPACT_PADDING: Pixels = px(6.0);
    pub const EMPTY_COPY_ENTER_Y: f32 = 8.0;
}

/// 通知中心的结构尺寸，逐项对应 notification-center.module.css；不改全局紧凑刻度。
pub struct NotificationTokens;
impl NotificationTokens {
    pub const TRIGGER: Pixels = px(42.0);
    pub const TRIGGER_RADIUS: Pixels = px(12.0);
    pub const BELL: Pixels = px(19.0);
    pub const BELL_TILT_DEG: f32 = -12.0;
    pub const BADGE: Pixels = px(20.0);
    pub const BADGE_OFFSET: Pixels = px(-6.0);
    pub const PANEL_RADIUS: Pixels = px(26.0);
    pub const PANEL_GAP: Pixels = px(12.0);
    pub const PANEL_TRAVEL: f32 = 6.0;
    pub const NARROW: f32 = 380.0;
    pub const HEADER_TOP: Pixels = px(23.0);
    pub const HEADER_BOTTOM: Pixels = px(18.0);
    pub const COUNT: Pixels = px(21.0);
    pub const COUNT_RADIUS: Pixels = px(7.0);
    pub const CLOSE: Pixels = px(30.0);
    pub const TOOLBAR: Pixels = px(52.0);
    pub const TOOLBAR_BOTTOM: Pixels = px(13.0);
    pub const TAB: Pixels = px(31.0);
    pub const TAB_WIDTH: Pixels = px(61.0);
    pub const TAB_GAP: Pixels = px(3.0);
    pub const TAB_RADIUS: Pixels = px(9.0);
    pub const LIST_X: Pixels = px(11.0);
    pub const LIST_TOP: Pixels = px(9.0);
    pub const ITEM_PAD: Pixels = px(10.0);
    pub const ITEM_RADIUS: Pixels = px(14.0);
    pub const VISUAL: Pixels = px(36.0);
    pub const VISUAL_GAP: Pixels = px(11.0);
    pub const EVENT_ICON: Pixels = px(18.0);
    pub const DETAILS_INDENT: Pixels = px(47.0);
    pub const DOT: Pixels = px(6.0);
    pub const ACTION: Pixels = px(30.0);
    pub const ACTION_RADIUS: Pixels = px(10.0);
    pub const EMPTY: Pixels = px(190.0);
    pub const FOOTER: Pixels = px(46.0);
    pub const FOOTER_X: Pixels = px(22.0);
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

#[cfg(test)]
mod radii_tests {
    use super::*;

    #[test]
    fn canvas_pill_radius_fits_tracks_ticks_and_short_fills() {
        for (width, height, expected) in [
            (300.0, 6.0, 3.0),
            (1.0, 6.0, 0.5),
            (4.0, 4.0, 2.0),
            (330.0, 4.5, 2.25),
            (0.0, 6.0, 0.0),
        ] {
            let corners = Radii::pill_for_size(gpui_kit::size(px(width), px(height)));
            assert_eq!(corners, gpui_kit::Corners::all(px(expected)));
        }
    }
}
