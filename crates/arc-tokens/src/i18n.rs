//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Bilingual Chinese (`zh-CN`) / English (`en-US`) locale state and default UI strings.

use gpui_kit::{App, Global};

/// Supported UI locales for Arc-rs components and `arc-gallery`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum Locale {
    #[default]
    ZhCn,
    EnUs,
}

impl Locale {
    pub const fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }

    pub const fn toggle_label(self) -> &'static str {
        match self {
            Self::ZhCn => "中文 / EN",
            Self::EnUs => "EN / 中文",
        }
    }

    pub const fn toggled(self) -> Self {
        match self {
            Self::ZhCn => Self::EnUs,
            Self::EnUs => Self::ZhCn,
        }
    }

    /// Convenience selector returning `zh` when `ZhCn` and `en` when `EnUs`.
    #[inline]
    pub const fn text(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::ZhCn => zh,
            Self::EnUs => en,
        }
    }

    /// Default component-level accessibility & control strings.
    pub const fn ui_strings(self) -> UiStrings {
        match self {
            Self::ZhCn => UiStrings {
                notifications: "通知",
                dismiss_notification: "关闭通知",
                scroll_tabs_left: "向左滚动标签",
                scroll_tabs_right: "向右滚动标签",
                toast_success: "成功",
                toast_info: "信息",
                toast_warning: "警告",
                toast_error: "错误",
                toast_loading: "进行中",
            },
            Self::EnUs => UiStrings {
                notifications: "Notifications",
                dismiss_notification: "Dismiss notification",
                scroll_tabs_left: "Scroll tabs left",
                scroll_tabs_right: "Scroll tabs right",
                toast_success: "Success",
                toast_info: "Info",
                toast_warning: "Warning",
                toast_error: "Error",
                toast_loading: "In progress",
            },
        }
    }
}

/// Built-in localized strings used by `arc-ui` components.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UiStrings {
    pub notifications: &'static str,
    pub dismiss_notification: &'static str,
    pub scroll_tabs_left: &'static str,
    pub scroll_tabs_right: &'static str,
    pub toast_success: &'static str,
    pub toast_info: &'static str,
    pub toast_warning: &'static str,
    pub toast_error: &'static str,
    pub toast_loading: &'static str,
}

/// Global locale wrapper stored in GPUI `App`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ArcLocale {
    pub locale: Locale,
}

impl Global for ArcLocale {}

/// Extension trait for concise `cx.arc_locale()` access.
pub trait ActiveArcLocale {
    fn arc_locale(&self) -> Locale;
}

impl ActiveArcLocale for App {
    #[inline]
    fn arc_locale(&self) -> Locale {
        self.try_global::<ArcLocale>()
            .map_or(Locale::default(), |g| g.locale)
    }
}

/// Sets the active global locale for `arc-ui` and `arc-gallery`.
pub fn set_locale(locale: Locale, cx: &mut App) {
    cx.set_global(ArcLocale { locale });
}

#[cfg(test)]
mod tests {
    use gpui_kit::TestAppContext;

    use super::*;

    #[gpui_kit::test]
    fn locale_switches_between_zh_and_en(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert_eq!(cx.arc_locale(), Locale::ZhCn);
            assert_eq!(cx.arc_locale().ui_strings().notifications, "通知");

            set_locale(Locale::EnUs, cx);
            assert_eq!(cx.arc_locale(), Locale::EnUs);
            assert_eq!(cx.arc_locale().ui_strings().notifications, "Notifications");
            assert_eq!(cx.arc_locale().toggled(), Locale::ZhCn);
        });
    }
}
