//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/theme-switch/theme-switch.tsx` & `.module.css`
//!
//! P2 Components #8–11: `theme-switch`, `theme-switch-eclipse`, `theme-switch-split`,
//! `theme-switch-rise` (unified component with 4 `ThemeSwitchVariant` presets per `arc-rust-plan.md`).
//!
//! - Composes `arc_ui::Button` (`ButtonSize::Sm`, `ButtonVariant::Secondary`) + `IconMorphName::Theme`
//!   (sun ↔ crescent moon with rotating rays) + variant-specific spring icon nudge:
//!   - `Reveal`: scale `1.0 -> 1.08`
//!   - `Eclipse`: `x: 0 -> -2px`
//!   - `Split`: `x: 0 -> +1px`
//!   - `Rise`: `y: 0 -> -2px`
//! - Honors `is_reduced_motion(cx)` by snapping icon and nudges immediately.

use std::rc::Rc;

use arc_motion::{arc_spring, is_reduced_motion};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, ThemeMode};
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};

use crate::actions::{
    button::{Button, ButtonSize, ButtonVariant},
    icon_morph::{IconMorph, IconMorphName},
};

type ThemeChangeHandler = Rc<dyn Fn(&(ThemeMode, ThemeSwitchVariant), &mut Window, &mut App)>;

/// Theme transition style preset covering all 4 Arc `theme-switch*` registry entries.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum ThemeSwitchVariant {
    #[default]
    Reveal,
    Eclipse,
    Split,
    Rise,
}

impl ThemeSwitchVariant {
    pub const ALL: [Self; 4] = [Self::Reveal, Self::Eclipse, Self::Split, Self::Rise];

    pub const fn registry_id(self) -> &'static str {
        match self {
            Self::Reveal => "theme-switch",
            Self::Eclipse => "theme-switch-eclipse",
            Self::Split => "theme-switch-split",
            Self::Rise => "theme-switch-rise",
        }
    }
}

/// Arc `ThemeSwitch` button with sun/moon vector morph and 4 transition variants.
#[derive(IntoElement)]
pub struct ThemeSwitch {
    id: ElementId,
    theme: ThemeMode,
    variant: ThemeSwitchVariant,
    label: Option<SharedString>,
    icon_only: bool,
    disabled: bool,
    on_theme_change: Option<ThemeChangeHandler>,
}

impl ThemeSwitch {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            theme: ThemeMode::Light,
            variant: ThemeSwitchVariant::Reveal,
            label: None,
            icon_only: false,
            disabled: false,
            on_theme_change: None,
        }
    }

    pub fn theme(mut self, theme: ThemeMode) -> Self {
        self.theme = theme;
        self
    }

    pub fn variant(mut self, variant: ThemeSwitchVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_theme_change(
        mut self,
        handler: impl Fn(&(ThemeMode, ThemeSwitchVariant), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_theme_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ThemeSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let motion = theme.motion;
        let locale = cx.arc_locale();
        let reduced = is_reduced_motion(cx);
        let is_dark = self.theme.is_dark();

        let dark_t = if reduced {
            if is_dark { 1.0 } else { 0.0 }
        } else {
            arc_spring(
                (self.id.clone(), "variant-nudge"),
                if is_dark { 1.0 } else { 0.0 },
                motion.spring.snappy,
                window,
                cx,
            )
        };

        let (nudge_x, nudge_y, icon_size) = match self.variant {
            ThemeSwitchVariant::Reveal => (0.0, 0.0, 18.0 * (1.0 + 0.08 * dark_t)),
            ThemeSwitchVariant::Eclipse => (-2.0 * dark_t, 0.0, 18.0),
            ThemeSwitchVariant::Split => (1.0 * dark_t, 0.0, 18.0),
            ThemeSwitchVariant::Rise => (0.0, -2.0 * dark_t, 18.0),
        };

        let next_mode = if is_dark {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        let default_a11y: SharedString = match (locale, next_mode) {
            (arc_tokens::Locale::ZhCn, ThemeMode::Dark) => "切换至深色模式".into(),
            (arc_tokens::Locale::ZhCn, ThemeMode::Light) => "切换至浅色模式".into(),
            (arc_tokens::Locale::EnUs, ThemeMode::Dark) => "Switch to dark mode".into(),
            (arc_tokens::Locale::EnUs, ThemeMode::Light) => "Switch to light mode".into(),
        };
        let visible_label: SharedString = self
            .label
            .clone()
            .unwrap_or_else(|| locale.text("切换主题", "Switch theme").into());
        let a11y = self.label.unwrap_or(default_a11y);

        let icon_el = div()
            .w(px(20.0))
            .h(px(20.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .ml(px(nudge_x))
            .mt(px(nudge_y))
            .child(
                IconMorph::new(
                    ElementId::NamedChild(self.id.clone().into(), "sun-moon".into()),
                    IconMorphName::Theme,
                )
                .state(is_dark)
                .size(px(icon_size))
                .stroke_width(1.75),
            );

        let variant = self.variant;
        let on_change = self.on_theme_change;
        let content_key = SharedString::from(format!(
            "{}:{}:{}",
            variant.registry_id(),
            if is_dark { "dark" } else { "light" },
            self.icon_only
        ));

        let mut btn = Button::new(self.id)
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Sm)
            .disabled(self.disabled)
            .accessibility_label(a11y)
            .content_key(content_key)
            .child(if self.icon_only {
                icon_el
            } else {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(icon_el)
                    .child(visible_label)
            });

        if let Some(handler) = on_change {
            btn = btn.on_click(move |_, window, cx| {
                handler(&(next_mode, variant), window, cx);
            });
        }

        btn
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{
        Context, MouseButton, Render, Role, TestAppContext, div,
        test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    };

    use super::*;

    struct ThemeSwitchHost {
        mode: ThemeMode,
        last_variant: Rc<Cell<ThemeSwitchVariant>>,
    }

    impl Render for ThemeSwitchHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let last_v = self.last_variant.clone();
            div().p(Spacing::S4).child(
                ThemeSwitch::new("ts-eclipse")
                    .theme(self.mode)
                    .variant(ThemeSwitchVariant::Eclipse)
                    .on_theme_change(cx.listener(
                        move |this, (next, var): &(ThemeMode, ThemeSwitchVariant), _, cx| {
                            this.mode = *next;
                            last_v.set(*var);
                            cx.notify();
                        },
                    )),
            )
        }
    }

    #[gpui_kit::test]
    fn theme_switch_toggles_mode_and_reports_variant(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::EnUs, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let last_variant = Rc::new(Cell::new(ThemeSwitchVariant::Reveal));
        let (view, cx) = cx.add_window_view(|_, _| ThemeSwitchHost {
            mode: ThemeMode::Light,
            last_variant: last_variant.clone(),
        });

        cx.update(|window, cx| {
            window.render_frame(cx);
            let btn = window.find_by_label("Switch to dark mode");
            assert_eq!(btn.role(), Some(Role::Button));
            let pos = btn.bounds().center();
            window.pointer_down(pos, MouseButton::Left, cx);
            window.pointer_up(pos, MouseButton::Left, cx);
        });

        assert_eq!(view.read_with(cx, |v, _| v.mode), ThemeMode::Dark);
        assert_eq!(last_variant.get(), ThemeSwitchVariant::Eclipse);
    }
}
