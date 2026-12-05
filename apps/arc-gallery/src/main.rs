//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Arc-rs interactive component gallery with theme, accent, reduced-motion, and 0.25x slow-mo controls.

#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

mod app;
mod doc_page;
mod home;
mod lightfall;
mod startup;
mod stories;

use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
use gpui_kit::{AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use crate::app::GalleryApp;

/// 人员头像随应用内嵌，`img("people/…")` 与图标共用同一资源通道，离线可用。
#[cfg(not(target_family = "wasm"))]
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
#[include = "people/**/*.svg"]
struct PeopleAssets;

#[cfg(not(target_family = "wasm"))]
struct AppAssets;

#[cfg(not(target_family = "wasm"))]
impl gpui_kit::AssetSource for AppAssets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if path.starts_with("people/")
            && let Some(file) = PeopleAssets::get(path)
        {
            return Ok(Some(file.data));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<gpui_kit::SharedString>> {
        let mut items = gpui_kit::assets::AllAssets.list(path)?;
        if path.is_empty() || "people".starts_with(path) {
            items.extend(PeopleAssets::iter().map(|name| name.into()));
        }
        Ok(items)
    }
}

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
        let msg = format!("=== arc-gallery panic (epoch={ts}) ===\n{info}\n\nBacktrace:\n{bt}\n\n");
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
    gpui_kit::application().with_assets(AppAssets).run(|cx| {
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

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        if std::env::var_os("ARC_GALLERY_SKIP_SPLASH").is_some() {
            open_gallery(true, cx).expect("failed to open arc-gallery window");
        } else {
            startup::open(cx).expect("failed to open startup window");
        }
        cx.activate(true);
    });
}

fn open_gallery(show: bool, cx: &mut gpui_kit::App) -> gpui_kit::Result<gpui_kit::AnyWindowHandle> {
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
        focus: show,
        show,
        app_id: Some("arc-gallery".into()),
        ..Default::default()
    };

    let (handle, _) = gpui_kit::open_window(options, cx, |window, cx| {
        let boot = std::time::Instant::now();
        let view = cx.new(|cx| GalleryApp::new(window, cx));
        // 诊断用：ARC_GALLERY_BOOT_LOG=1 输出启动各阶段耗时。
        if std::env::var_os("ARC_GALLERY_BOOT_LOG").is_some() {
            eprintln!(
                "boot: gallery state {:.1} ms",
                boot.elapsed().as_secs_f64() * 1000.0
            );
        }
        #[cfg(all(debug_assertions, target_os = "windows"))]
        app::start_home_preview(view.clone(), window, cx);
        view
    })?;
    Ok(handle)
}

#[cfg(all(test, not(target_family = "wasm")))]
mod asset_tests {
    use super::*;

    #[test]
    fn notification_icons_are_available_from_application_assets() {
        use gpui_kit::{AssetSource as _, assets::IconName};
        for icon in [
            IconName::Bell,
            IconName::MessageCircle,
            IconName::CircleCheck,
            IconName::TriangleAlert,
            IconName::Close,
            IconName::Check,
            IconName::CheckCheck,
            IconName::CircleDot,
        ] {
            let path = icon.path();
            let bytes = AppAssets
                .load(&path)
                .expect("load notification icon")
                .expect("notification icon bytes");
            assert!(
                bytes.windows(4).any(|w| w == b"<svg"),
                "invalid SVG: {path}"
            );
        }
    }

    #[test]
    fn people_portraits_are_embedded_and_listed() {
        for name in [
            "emma-collins",
            "marcus-johnson",
            "ava-mitchell",
            "sofia-ramirez",
            "jasmine-brooks",
        ] {
            let path = format!("people/{name}.svg");
            assert!(PeopleAssets::get(&path).is_some(), "missing {path}");
        }
        let assets = AppAssets;
        let listed = gpui_kit::AssetSource::list(&assets, "people").expect("list people");
        assert_eq!(listed.len(), 5);
        let loaded = gpui_kit::AssetSource::load(&assets, "people/emma-collins.svg")
            .expect("load emma")
            .expect("emma bytes");
        assert!(loaded.windows(4).any(|w| w == b"<svg"));
    }
}
