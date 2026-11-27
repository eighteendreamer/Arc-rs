//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Global `ArcTheme` state and GPUI Kit `Theme::motion` synchronization.

use gpui_kit::{
    App, Global,
    component::{Theme, ThemeMode as KitThemeMode},
};

use crate::{
    color::{Accent, ArcColors, ThemeMode},
    motion::ArcMotionTokens,
};

/// Active Arc design tokens stored as a GPUI `Global`.
#[derive(Clone, Debug)]
pub struct ArcTheme {
    pub mode: ThemeMode,
    pub accent: Accent,
    pub colors: ArcColors,
    pub motion: ArcMotionTokens,
}

impl Global for ArcTheme {}

impl Default for ArcTheme {
    fn default() -> Self {
        Self::new(ThemeMode::Light, Accent::Neutral)
    }
}

impl ArcTheme {
    pub fn new(mode: ThemeMode, accent: Accent) -> Self {
        Self {
            mode,
            accent,
            colors: ArcColors::resolve(mode, accent),
            motion: ArcMotionTokens::DEFAULT,
        }
    }

    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn try_global(cx: &App) -> Option<&Self> {
        cx.try_global::<Self>()
    }

    pub fn set_mode(&mut self, mode: ThemeMode) {
        if self.mode != mode {
            self.mode = mode;
            self.colors = ArcColors::resolve(self.mode, self.accent);
        }
    }

    pub fn set_accent(&mut self, accent: Accent) {
        if self.accent != accent {
            self.accent = accent;
            self.colors = ArcColors::resolve(self.mode, self.accent);
        }
    }
}

/// Extension trait for concise `cx.arc_theme()` access on `App`.
pub trait ActiveArcTheme {
    fn arc_theme(&self) -> &ArcTheme;
}

impl ActiveArcTheme for App {
    #[inline]
    fn arc_theme(&self) -> &ArcTheme {
        ArcTheme::global(self)
    }
}

/// Installs `ArcTheme` globally and projects Arc's motion tokens and theme mode
/// onto `gpui_kit::component::Theme` (`cx.theme().motion_tokens()`) + `gpui_base::Theme`
/// so reused GPUI Kit components share Arc's exact timing and spring feel.
pub fn install_arc_theme(mode: ThemeMode, accent: Accent, cx: &mut App) {
    let arc_theme = ArcTheme::new(mode, accent);
    let motion = arc_theme.motion;
    cx.set_global(arc_theme);

    let kit_mode = match mode {
        ThemeMode::Light => KitThemeMode::Light,
        ThemeMode::Dark => KitThemeMode::Dark,
    };
    Theme::change(kit_mode, None, cx);

    let kit_theme = Theme::global_mut(cx);
    kit_theme.motion.duration_instant = motion.duration.instant;
    kit_theme.motion.duration_fast = motion.duration.fast;
    kit_theme.motion.duration_normal = motion.duration.standard;
    kit_theme.motion.duration_slow = motion.duration.considered;
    kit_theme.motion.easing_enter = motion.ease.enter.to_base_easing();
    kit_theme.motion.easing_exit = motion.ease.exit.to_base_easing();
    kit_theme.motion.easing_move = motion.ease.standard.to_base_easing();
    kit_theme.motion.spring_control = motion.spring.snappy.to_base_spring();
    kit_theme.motion.spring_move = motion.spring.smooth.to_base_spring().with_epsilon(0.1);

    Theme::sync_base(cx);
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TestAppContext, component::ActiveTheme as _};

    use super::*;

    #[gpui_kit::test]
    fn install_arc_theme_syncs_kit_motion_tokens(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Dark, Accent::Violet, cx);

            let arc = cx.arc_theme();
            assert_eq!(arc.mode, ThemeMode::Dark);
            assert_eq!(arc.accent, Accent::Violet);

            let kit_motion = cx.theme().motion_tokens();
            assert_eq!(kit_motion.duration_instant, arc.motion.duration.instant);
            assert_eq!(kit_motion.duration_fast, arc.motion.duration.fast);
            assert_eq!(kit_motion.duration_normal, arc.motion.duration.standard);
            assert_eq!(kit_motion.duration_slow, arc.motion.duration.considered);
        });
    }
}
