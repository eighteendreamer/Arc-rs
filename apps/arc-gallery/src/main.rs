//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Arc-rs interactive component gallery with theme, accent, reduced-motion, and 0.25x slow-mo controls.

#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod app;
mod doc_page;
mod stories;

use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
use gpui_kit::{AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use crate::app::GalleryApp;

fn install_crash_logger() {
    let prev = std::panic::take_hook();
    let log_path = std::env::temp_dir().join("arc-gallery-crash.log");
    // 每次启动清空上次运行日志，避免旧崩溃干扰；单次运行内采用追加写入，
    // 防止 Windows `window_procedure` 不可展开二次 panic 覆盖真正的首次 panic 堆栈。
    let _ = std::fs::remove_file(&log_path);
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let msg = format!(
            "=== arc-gallery panic (epoch={ts}) ===\n{info}\n\nBacktrace:\n{bt}\n\n"
        );
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            use std::io::Write as _;
            let _ = file.write_all(msg.as_bytes());
        }
        eprintln!("{msg}");
        prev(info);
    }));
}

fn main() {
    install_crash_logger();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            // Window-level float layer (tooltips now; popovers and menus in P3).
            arc_ui::install_overlay_layer(cx);
            // Crisper glyphs on Windows: the platform default is grayscale AA, which reads as
            // blurry for 12–14px CJK copy on a 1.5x display.
            #[cfg(target_os = "windows")]
            cx.set_text_rendering_mode(gpui_kit::TextRenderingMode::Subpixel);
            // Point the kit's own components at a family that exists (Arc's Geist/Inter are not
            // bundled), so weights resolve to real faces instead of a silent fallback.
            cx.global_mut::<gpui_kit::component::Theme>().font_family =
                arc_tokens::Typography::body_family().into();
            cx.global_mut::<gpui_kit::component::Theme>()
                .mono_font_family = "Consolas".into();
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
