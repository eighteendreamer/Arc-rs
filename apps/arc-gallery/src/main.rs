//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Arc-rs interactive component gallery with theme, accent, reduced-motion, and 0.25x slow-mo controls.

#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod app;
mod doc_page;
mod stories;

use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
use gpui_kit::{AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use crate::app::GalleryApp;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);

            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Arc-rs Gallery".into()),
                    ..Default::default()
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1200.0), px(780.0)),
                    cx,
                ))),
                focus: true,
                show: true,
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| GalleryApp::new(window, cx))
            })
            .expect("failed to open arc-gallery window");
            cx.activate(true);
        });
}
