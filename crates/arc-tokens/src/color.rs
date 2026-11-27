//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! OKLCH / Oklab color conversion and light/dark + 8-accent palettes from `foundation.css`.

use gpui_kit::{Background, Hsla, Rgba, linear_color_stop, linear_gradient};

/// Light or dark color scheme (`:root` vs `:root[data-theme="dark"]`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

impl ThemeMode {
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

/// The 8 accent palettes defined in `foundation.css`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum Accent {
    #[default]
    Neutral,
    Violet,
    Blue,
    Green,
    Amber,
    Orange,
    Coral,
    Rose,
}

impl Accent {
    pub const ALL: [Accent; 8] = [
        Accent::Neutral,
        Accent::Violet,
        Accent::Blue,
        Accent::Green,
        Accent::Amber,
        Accent::Orange,
        Accent::Coral,
        Accent::Rose,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Violet => "violet",
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Amber => "amber",
            Self::Orange => "orange",
            Self::Coral => "coral",
            Self::Rose => "rose",
        }
    }
}

/// Two-stop linear gradient specification matching `foundation.css`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientSpec {
    pub angle_deg: f32,
    pub from: Hsla,
    pub to: Hsla,
}

impl GradientSpec {
    pub fn to_background(self) -> Background {
        linear_gradient(
            self.angle_deg,
            linear_color_stop(self.from, 0.0),
            linear_color_stop(self.to, 1.0),
        )
    }
}

/// Four-series chart color palette from `foundation.css`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartSeries {
    pub series_1: Hsla,
    pub series_2: Hsla,
    pub series_3: Hsla,
    pub series_4: Hsla,
}

/// Convert OKLCH (`l` in `0.0..=1.0`, `c >= 0.0`, `h_deg` in degrees, `alpha` in `0.0..=1.0`)
/// to GPUI `Hsla` using the CSS Color 4 Oklab → linear sRGB → sRGB matrices.
pub fn oklch(l: f32, c: f32, h_deg: f32, alpha: f32) -> Hsla {
    let h_rad = h_deg.to_radians();
    let a = c * h_rad.cos();
    let b = c * h_rad.sin();
    oklab_to_hsla(l, a, b, alpha)
}

/// Parse a 24-bit RGB hex literal (e.g. `0x7747ff`) with alpha in `0.0..=1.0`.
pub fn hex(rgb: u32, alpha: f32) -> Hsla {
    let r = ((rgb >> 16) & 0xff) as f32 / 255.0;
    let g = ((rgb >> 8) & 0xff) as f32 / 255.0;
    let b = (rgb & 0xff) as f32 / 255.0;
    Rgba {
        r,
        g,
        b,
        a: alpha.clamp(0.0, 1.0),
    }
    .into()
}

/// CSS `color-mix(in oklab, a weight_a, b (1 - weight_a))` with premultiplied alpha interpolation.
pub fn oklab_mix(a: Hsla, b: Hsla, weight_a: f32) -> Hsla {
    let wa = weight_a.clamp(0.0, 1.0);
    let wb = 1.0 - wa;
    let (la, aa, ba, alpha_a) = hsla_to_oklab(a);
    let (lb, ab, bb, alpha_b) = hsla_to_oklab(b);

    let out_alpha = alpha_a * wa + alpha_b * wb;
    if out_alpha <= 1e-6 {
        return Hsla::transparent_black();
    }
    let l = (la * alpha_a * wa + lb * alpha_b * wb) / out_alpha;
    let oa = (aa * alpha_a * wa + ab * alpha_b * wb) / out_alpha;
    let ob = (ba * alpha_a * wa + bb * alpha_b * wb) / out_alpha;
    oklab_to_hsla(l, oa, ob, out_alpha)
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn oklab_to_hsla(l: f32, a: f32, b: f32, alpha: f32) -> Hsla {
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;

    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;

    let r_lin = 4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3;
    let g_lin = -1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3;
    let b_lin = -0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3;

    Rgba {
        r: linear_to_srgb(r_lin),
        g: linear_to_srgb(g_lin),
        b: linear_to_srgb(b_lin),
        a: alpha.clamp(0.0, 1.0),
    }
    .into()
}

fn hsla_to_oklab(color: Hsla) -> (f32, f32, f32, f32) {
    let rgba: Rgba = color.into();
    let r = srgb_to_linear(rgba.r);
    let g = srgb_to_linear(rgba.g);
    let b = srgb_to_linear(rgba.b);

    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();

    let ok_l = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let ok_a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let ok_b = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    (ok_l, ok_a, ok_b, rgba.a)
}

fn hsla_to_oklch(color: Hsla) -> (f32, f32, f32, f32) {
    let (l, a, b, alpha) = hsla_to_oklab(color);
    let c = a.hypot(b);
    let h = if c < 1e-6 {
        0.0
    } else {
        b.atan2(a).to_degrees().rem_euclid(360.0)
    };
    (l, c, h, alpha)
}

/// Complete resolved semantic color tokens matching `foundation.css`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcColors {
    // Neutral ramp (0 = pure white .. 11 = deepest neutral)
    pub neutral: [Hsla; 12],

    // Surfaces & text
    pub background: Hsla,
    pub surface: Hsla,
    pub surface_raised: Hsla,
    pub surface_muted: Hsla,
    pub foreground: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,

    // Borders
    pub border: Hsla,
    pub border_subtle: Hsla,
    pub border_strong: Hsla,

    // Accent
    pub accent: Hsla,
    pub accent_strong: Hsla,
    pub accent_subtle: Hsla,
    pub accent_foreground: Hsla,

    // Selection controls (switch, checkbox, radio, slider)
    pub control_on: Hsla,
    pub control_glyph: Hsla,
    pub control_track: Hsla,
    pub control_track_hover: Hsla,
    pub control_thumb: Hsla,
    pub control_thumb_on: Hsla,
    pub control_on_subtle: Hsla,
    pub control_fill: Hsla,

    // Focus
    pub focus_ring: Hsla,
    pub focus_outline: Hsla,

    // Categorical palette
    pub tone_teal: Hsla,
    pub tone_sky: Hsla,
    pub tone_orchid: Hsla,
    pub tone_violet: Hsla,
    pub tone_rose: Hsla,
    pub tone_amber: Hsla,
    pub tone_green: Hsla,

    // Status roles
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    pub info: Hsla,

    // Brand gradients
    pub arc_gradient_from: Hsla,
    pub arc_gradient_to: Hsla,
    pub arc_gradient: GradientSpec,
    pub arc_gradient_foreground: Hsla,
    pub arc_gradient_soft: GradientSpec,
    pub arc_gradient_line: GradientSpec,
    pub arc_gradient_ink: GradientSpec,

    // Chart series
    pub series: ChartSeries,
}

impl ArcColors {
    /// Resolve all color tokens for a given theme mode and accent palette.
    pub fn resolve(mode: ThemeMode, accent_kind: Accent) -> Self {
        let neutral = [
            oklch(1.000, 0.0, 0.0, 1.0), // --neutral-0
            oklch(0.990, 0.0, 0.0, 1.0), // --neutral-1
            oklch(0.978, 0.0, 0.0, 1.0), // --neutral-2
            oklch(0.958, 0.0, 0.0, 1.0), // --neutral-3
            oklch(0.915, 0.0, 0.0, 1.0), // --neutral-4
            oklch(0.840, 0.0, 0.0, 1.0), // --neutral-5
            oklch(0.720, 0.0, 0.0, 1.0), // --neutral-6
            oklch(0.590, 0.0, 0.0, 1.0), // --neutral-7
            oklch(0.460, 0.0, 0.0, 1.0), // --neutral-8
            oklch(0.340, 0.0, 0.0, 1.0), // --neutral-9
            oklch(0.230, 0.0, 0.0, 1.0), // --neutral-10
            oklch(0.150, 0.0, 0.0, 1.0), // --neutral-11
        ];

        let (
            background,
            surface,
            surface_raised,
            surface_muted,
            foreground,
            text_secondary,
            text_muted,
            border,
            border_subtle,
            border_strong,
            control_track,
            control_track_hover,
            control_thumb,
            tone_teal,
            tone_sky,
            tone_orchid,
            tone_violet,
            tone_rose,
            tone_amber,
            tone_green,
            arc_gradient_from,
            arc_gradient_to,
            arc_gradient_foreground,
            arc_gradient_soft,
            arc_gradient_line,
            arc_gradient_ink,
        ) = match mode {
            ThemeMode::Light => (
                neutral[0],
                neutral[0],
                neutral[0],
                neutral[2],
                neutral[11],
                neutral[8],
                neutral[7],
                oklch(0.935, 0.0, 0.0, 1.0),
                oklch(0.965, 0.0, 0.0, 1.0),
                oklch(0.820, 0.0, 0.0, 1.0),
                oklch(0.895, 0.0, 0.0, 1.0),
                oklch(0.860, 0.0, 0.0, 1.0),
                oklch(1.000, 0.0, 0.0, 1.0),
                oklch(0.500, 0.095, 182.0, 1.0),
                oklch(0.510, 0.110, 240.0, 1.0),
                oklch(0.520, 0.170, 322.0, 1.0),
                oklch(0.510, 0.160, 290.0, 1.0),
                oklch(0.530, 0.180, 10.0, 1.0),
                oklch(0.550, 0.120, 68.0, 1.0),
                oklch(0.500, 0.120, 162.0, 1.0),
                oklch(0.900, 0.045, 300.0, 1.0),
                oklch(0.920, 0.045, 65.0, 1.0),
                oklch(0.220, 0.010, 300.0, 1.0),
                GradientSpec {
                    angle_deg: 135.0,
                    from: oklch(0.975, 0.016, 300.0, 1.0),
                    to: oklch(0.980, 0.016, 65.0, 1.0),
                },
                GradientSpec {
                    angle_deg: 100.0,
                    from: oklch(0.830, 0.060, 300.0, 1.0),
                    to: oklch(0.860, 0.060, 65.0, 1.0),
                },
                GradientSpec {
                    angle_deg: 100.0,
                    from: oklch(0.470, 0.100, 300.0, 1.0),
                    to: oklch(0.500, 0.090, 55.0, 1.0),
                },
            ),
            ThemeMode::Dark => (
                oklch(0.190, 0.0, 0.0, 1.0),
                oklch(0.215, 0.0, 0.0, 1.0),
                oklch(0.240, 0.0, 0.0, 1.0),
                oklch(0.260, 0.0, 0.0, 1.0),
                oklch(0.960, 0.0, 0.0, 1.0),
                oklch(0.770, 0.0, 0.0, 1.0),
                oklch(0.640, 0.0, 0.0, 1.0),
                oklch(0.290, 0.0, 0.0, 1.0),
                oklch(0.250, 0.0, 0.0, 1.0),
                oklch(0.400, 0.0, 0.0, 1.0),
                oklch(0.330, 0.0, 0.0, 1.0),
                oklch(0.370, 0.0, 0.0, 1.0),
                oklch(0.970, 0.0, 0.0, 1.0),
                oklch(0.790, 0.130, 182.0, 1.0),
                oklch(0.790, 0.095, 236.0, 1.0),
                oklch(0.760, 0.150, 322.0, 1.0),
                oklch(0.740, 0.125, 290.0, 1.0),
                oklch(0.710, 0.155, 8.0, 1.0),
                oklch(0.830, 0.120, 78.0, 1.0),
                oklch(0.790, 0.140, 162.0, 1.0),
                oklch(0.380, 0.050, 300.0, 1.0),
                oklch(0.400, 0.045, 60.0, 1.0),
                oklch(0.960, 0.005, 300.0, 1.0),
                GradientSpec {
                    angle_deg: 135.0,
                    from: oklch(0.235, 0.016, 300.0, 1.0),
                    to: oklch(0.240, 0.014, 65.0, 1.0),
                },
                GradientSpec {
                    angle_deg: 100.0,
                    from: oklch(0.480, 0.060, 300.0, 1.0),
                    to: oklch(0.520, 0.055, 65.0, 1.0),
                },
                GradientSpec {
                    angle_deg: 100.0,
                    from: oklch(0.820, 0.070, 300.0, 1.0),
                    to: oklch(0.860, 0.065, 70.0, 1.0),
                },
            ),
        };

        let (accent, accent_strong, accent_subtle, accent_foreground) = match (mode, accent_kind) {
            (ThemeMode::Light, Accent::Neutral) => (
                oklch(0.33, 0.0, 0.0, 1.0),
                oklch(0.24, 0.0, 0.0, 1.0),
                oklch(0.33, 0.0, 0.0, 0.10),
                background,
            ),
            (ThemeMode::Light, Accent::Violet) => (
                hex(0x7747ff, 1.0),
                hex(0x5528ce, 1.0),
                hex(0x7747ff, 0.13),
                background,
            ),
            (ThemeMode::Light, Accent::Blue) => (
                hex(0x0562ef, 1.0),
                hex(0x074db7, 1.0),
                hex(0x0562ef, 0.12),
                background,
            ),
            (ThemeMode::Light, Accent::Green) => (
                hex(0x0db879, 1.0),
                hex(0x087c54, 1.0),
                hex(0x0db879, 0.13),
                hex(0x102016, 1.0),
            ),
            (ThemeMode::Light, Accent::Amber) => (
                hex(0xf3ad20, 1.0),
                hex(0x9c6300, 1.0),
                hex(0xf3ad20, 0.16),
                hex(0x20190d, 1.0),
            ),
            (ThemeMode::Light, Accent::Orange) => (
                hex(0xf48120, 1.0),
                hex(0xaa4700, 1.0),
                hex(0xf48120, 0.13),
                hex(0x17130f, 1.0),
            ),
            (ThemeMode::Light, Accent::Coral) => (
                hex(0xf15f55, 1.0),
                hex(0xb92c27, 1.0),
                hex(0xf15f55, 0.14),
                hex(0x21110f, 1.0),
            ),
            (ThemeMode::Light, Accent::Rose) => (
                hex(0xed4e9d, 1.0),
                hex(0xae2570, 1.0),
                hex(0xed4e9d, 0.14),
                hex(0x250f1b, 1.0),
            ),
            (ThemeMode::Dark, Accent::Neutral) => (
                oklch(0.80, 0.0, 0.0, 1.0),
                oklch(0.91, 0.0, 0.0, 1.0),
                oklch(0.80, 0.0, 0.0, 0.13),
                background,
            ),
            (ThemeMode::Dark, Accent::Violet) => (
                hex(0xa78bff, 1.0),
                hex(0xc7b7ff, 1.0),
                hex(0x7747ff, 0.22),
                background,
            ),
            (ThemeMode::Dark, Accent::Blue) => (
                hex(0x6ba3ff, 1.0),
                hex(0xa4c7ff, 1.0),
                hex(0x0562ef, 0.22),
                background,
            ),
            (ThemeMode::Dark, Accent::Green) => (
                hex(0x53dca6, 1.0),
                hex(0x93efd0, 1.0),
                hex(0x0db879, 0.20),
                hex(0x102016, 1.0),
            ),
            (ThemeMode::Dark, Accent::Amber) => (
                hex(0xffcb62, 1.0),
                hex(0xffe0a1, 1.0),
                hex(0xf3ad20, 0.20),
                hex(0x20190d, 1.0),
            ),
            (ThemeMode::Dark, Accent::Orange) => (
                hex(0xffad5e, 1.0),
                hex(0xffd0a0, 1.0),
                hex(0xf48120, 0.20),
                hex(0x17130f, 1.0),
            ),
            (ThemeMode::Dark, Accent::Coral) => (
                hex(0xff9386, 1.0),
                hex(0xffc1ba, 1.0),
                hex(0xf15f55, 0.20),
                hex(0x21110f, 1.0),
            ),
            (ThemeMode::Dark, Accent::Rose) => (
                hex(0xff8bc5, 1.0),
                hex(0xffc0df, 1.0),
                hex(0xed4e9d, 0.20),
                hex(0x250f1b, 1.0),
            ),
        };

        let white = hex(0xffffff, 1.0);
        let (control_on, control_thumb_on, control_glyph, control_fill) = match (mode, accent_kind)
        {
            (ThemeMode::Light, Accent::Neutral) => {
                let on = oklch(0.23, 0.0, 0.0, 1.0);
                (on, oklch(1.0, 0.0, 0.0, 1.0), oklch(1.0, 0.0, 0.0, 1.0), on)
            }
            (ThemeMode::Light, Accent::Violet) => {
                let on = hex(0x7747ff, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Light, Accent::Blue) => {
                let on = hex(0x0562ef, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Light, Accent::Green) => {
                let on = hex(0x10a870, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Light, Accent::Amber) => {
                let on = hex(0xeda11a, 1.0);
                (on, white, hex(0x2a1c03, 1.0), on)
            }
            (ThemeMode::Light, Accent::Orange) => {
                let on = hex(0xf07818, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Light, Accent::Coral) => {
                let on = hex(0xec564b, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Light, Accent::Rose) => {
                let on = hex(0xe64494, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Dark, Accent::Neutral) => (
                oklch(0.93, 0.0, 0.0, 1.0),
                oklch(0.19, 0.0, 0.0, 1.0),
                oklch(0.19, 0.0, 0.0, 1.0),
                oklch(0.62, 0.0, 0.0, 1.0),
            ),
            (ThemeMode::Dark, Accent::Violet) => {
                let on = hex(0x8a66ff, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Dark, Accent::Blue) => {
                let on = hex(0x3b82f6, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Dark, Accent::Green) => {
                let on = hex(0x1fae78, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Dark, Accent::Amber) => {
                let on = hex(0xe8a52a, 1.0);
                (on, white, hex(0x241803, 1.0), on)
            }
            (ThemeMode::Dark, Accent::Orange) => {
                let on = hex(0xef873a, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Dark, Accent::Coral) => {
                let on = hex(0xec6a60, 1.0);
                (on, white, white, on)
            }
            (ThemeMode::Dark, Accent::Rose) => {
                let on = hex(0xe457a0, 1.0);
                (on, white, white, on)
            }
        };

        let control_on_subtle = oklab_mix(control_on, Hsla::transparent_black(), 0.10);
        let focus_outline = oklab_mix(accent_strong, Hsla::transparent_black(), 0.72);
        let series = resolve_chart_series(mode, accent);

        Self {
            neutral,
            background,
            surface,
            surface_raised,
            surface_muted,
            foreground,
            text_secondary,
            text_muted,
            border,
            border_subtle,
            border_strong,
            accent,
            accent_strong,
            accent_subtle,
            accent_foreground,
            control_on,
            control_glyph,
            control_track,
            control_track_hover,
            control_thumb,
            control_thumb_on,
            control_on_subtle,
            control_fill,
            focus_ring: Hsla::transparent_black(),
            focus_outline,
            tone_teal,
            tone_sky,
            tone_orchid,
            tone_violet,
            tone_rose,
            tone_amber,
            tone_green,
            success: tone_green,
            warning: tone_amber,
            danger: tone_rose,
            info: tone_sky,
            arc_gradient_from,
            arc_gradient_to,
            arc_gradient: GradientSpec {
                angle_deg: 100.0,
                from: arc_gradient_from,
                to: arc_gradient_to,
            },
            arc_gradient_foreground,
            arc_gradient_soft,
            arc_gradient_line,
            arc_gradient_ink,
            series,
        }
    }
}

/// Computes `--series-1` .. `--series-4` using the exact relative-color OKLCH formula
/// from `foundation.css` lines 183–196.
fn resolve_chart_series(mode: ThemeMode, accent: Hsla) -> ChartSeries {
    let (l, c, h, _) = hsla_to_oklch(accent);
    let has_chroma = if c > 0.02 { 1.0_f32 } else { 0.0_f32 };
    let fallback_c = 0.15_f32;
    let fallback_h = 250.0_f32;

    match mode {
        ThemeMode::Light => {
            let base_l = l * has_chroma + 0.58 * (1.0 - has_chroma);
            let base_c = c * has_chroma + fallback_c * (1.0 - has_chroma);
            let base_h = h * has_chroma + fallback_h * (1.0 - has_chroma);
            ChartSeries {
                series_1: oklch(base_l, base_c, base_h, 1.0),
                series_2: oklch((base_l - 0.25).clamp(0.45, 0.76), 0.19, base_h + 57.0, 1.0),
                series_3: oklch((base_l + 0.14).clamp(0.45, 0.76), 0.18, base_h + 184.0, 1.0),
                series_4: oklch(base_l.clamp(0.45, 0.76), 0.21, base_h + 292.0, 1.0),
            }
        }
        ThemeMode::Dark => {
            let base_l = l * has_chroma + 0.73 * (1.0 - has_chroma);
            let base_c = c * has_chroma + fallback_c * (1.0 - has_chroma);
            let base_h = h * has_chroma + fallback_h * (1.0 - has_chroma);
            ChartSeries {
                series_1: oklch(base_l, base_c, base_h, 1.0),
                series_2: oklch(
                    (base_l - 0.19).clamp(0.485, 0.665),
                    0.21,
                    base_h + 66.0,
                    1.0,
                ),
                series_3: oklch(
                    (base_l + 0.02).clamp(0.485, 0.665),
                    0.21,
                    base_h + 175.0,
                    1.0,
                ),
                series_4: oklch(
                    (base_l - 0.10).clamp(0.485, 0.665),
                    0.18,
                    base_h + 270.0,
                    1.0,
                ),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklch_white_and_black_are_exact() {
        let white: Rgba = oklch(1.0, 0.0, 0.0, 1.0).into();
        assert!((white.r - 1.0).abs() < 1e-4);
        assert!((white.g - 1.0).abs() < 1e-4);
        assert!((white.b - 1.0).abs() < 1e-4);

        let black: Rgba = oklch(0.0, 0.0, 0.0, 1.0).into();
        assert!(black.r.abs() < 1e-4);
        assert!(black.g.abs() < 1e-4);
        assert!(black.b.abs() < 1e-4);
    }

    #[test]
    fn neutral_ramp_is_monotonically_darker() {
        let light = ArcColors::resolve(ThemeMode::Light, Accent::Neutral);
        for i in 0..11 {
            let a: Rgba = light.neutral[i].into();
            let b: Rgba = light.neutral[i + 1].into();
            assert!(
                a.r > b.r,
                "neutral[{i}] should be lighter than neutral[{}]",
                i + 1
            );
        }
    }

    #[test]
    fn dark_neutral_inverts_control_thumb_on() {
        let dark = ArcColors::resolve(ThemeMode::Dark, Accent::Neutral);
        let track: Rgba = dark.control_on.into();
        let thumb: Rgba = dark.control_thumb_on.into();
        assert!(
            track.r > 0.85,
            "dark neutral control_on should be near white"
        );
        assert!(
            thumb.r < 0.15,
            "dark neutral control_thumb_on should be dark"
        );
    }

    #[test]
    fn oklab_mix_with_transparent_preserves_rgb_and_scales_alpha() {
        let solid = hex(0x7747ff, 1.0);
        let mixed = oklab_mix(solid, Hsla::transparent_black(), 0.72);
        let a: Rgba = solid.into();
        let m: Rgba = mixed.into();
        assert!((m.a - 0.72).abs() < 1e-3);
        assert!((m.r - a.r).abs() < 1e-2);
        assert!((m.g - a.g).abs() < 1e-2);
        assert!((m.b - a.b).abs() < 1e-2);
    }

    #[test]
    fn all_accents_resolve_in_light_and_dark() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for accent in Accent::ALL {
                let colors = ArcColors::resolve(mode, accent);
                assert!(colors.accent.a > 0.99);
                assert!(colors.series.series_1.a > 0.99);
                assert!(colors.series.series_4.a > 0.99);
            }
        }
    }
}
