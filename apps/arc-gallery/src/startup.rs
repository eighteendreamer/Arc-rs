//! 原生启动画面：先绘制品牌小窗，后台准备字形，再与已绘制的主窗口交接。

use arc_motion::{is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, StrokeText, StrokeTextConfig, prepare_stroke_text,
};
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Context, Render, TestSupportExt as _, Window,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, div, prelude::*, px, size,
};

fn splash_window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        titlebar: None,
        window_background: WindowBackgroundAppearance::Transparent,
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(560.0), px(340.0)),
            cx,
        ))),
        is_resizable: false,
        is_minimizable: false,
        app_id: Some("arc-gallery".into()),
        ..Default::default()
    }
}

pub fn open(cx: &mut App) -> gpui_kit::Result<()> {
    let options = splash_window_options(cx);
    let (handle, _) = gpui_kit::open_window(options, cx, |window, cx| {
        window.set_window_title("Arc-rs Gallery — 启动");
        let view = cx.new(|_| SplashView {
            started: None,
            main: None,
            error: None,
            skip: false,
            handing_off: false,
        });
        // 下一帧回调在绘制之前执行；再延后一帧，让轻量小窗先呈现。
        let weak = view.downgrade();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |window, cx| {
                let _ = weak.update(cx, |this, cx| this.prepare(window, cx));
            });
        });
        view
    })?;
    handle.update(cx, |_, window, cx| {
        // Component 插件默认给 Root 填充主题底色；只覆写此启动窗，保留主窗主题。
        gpui_kit::base::Root::update(window, cx, |root, _, _| {
            root.style().background = Some(gpui_kit::transparent_black().into());
        });
    })?;
    Ok(())
}

struct SplashView {
    started: Option<f64>,
    main: Option<AnyWindowHandle>,
    error: Option<String>,
    skip: bool,
    handing_off: bool,
}

impl SplashView {
    /// 只预热字形：字体库首次查询要遍历系统字体，放到后台避免小窗首帧卡住。
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let task = cx
            .background_executor()
            .spawn(async { prepare_stroke_text("Arc-rs", &StrokeTextConfig::default()) });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok(()) => this.started = Some(motion_now(cx)),
                    Err(error) => this.error = Some(error),
                }
                window.refresh();
                cx.notify();
            });
        })
        .detach();
    }

    /// 交接：创建主窗（本版本只有创建时可指定可见），等它画完首帧再撤掉小窗。
    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.handing_off {
            return;
        }
        self.handing_off = true;
        let splash = window.window_handle();
        let this = cx.entity();
        // render/paint 期间不能建窗口，推迟到这一帧结束之后。
        cx.defer(move |cx| match crate::open_gallery(true, cx) {
            Ok(main) => {
                let _ = main.update(cx, |_, window, _| {
                    window.on_next_frame(move |_, cx| {
                        let _ = splash.update(cx, |_, window, _| window.remove_window());
                    });
                    // 先把主窗排到下一帧绘制，避免小窗先消失留下空白桌面。
                    window.refresh();
                });
                this.update(cx, |this, _| {
                    this.main = Some(main);
                });
            }
            Err(error) => {
                // 建窗失败时不要静默退出，把原因留在小窗上并恢复可用状态。
                this.update(cx, |this, cx| {
                    this.error = Some(format!("主窗口创建失败：{error}"));
                    this.handing_off = false;
                    cx.notify();
                });
            }
        });
    }
}

impl Render for SplashView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let config = StrokeTextConfig::default();
        let elapsed = self.started.map(|start| (motion_now(cx) - start).max(0.0));
        let finished =
            self.skip || is_reduced_motion(cx) || elapsed.is_some_and(|t| t >= config.duration(6));
        // 固定采样只用于原生截图验收，正常启动不读取或等待固定延时。
        let sample = if cfg!(debug_assertions) {
            std::env::var("ARC_GALLERY_SPLASH_SAMPLE")
                .ok()
                .and_then(|v| v.parse::<f64>().ok())
        } else {
            None
        };
        if finished && self.error.is_none() && sample.is_none() {
            self.finish(window, cx);
        }
        if self.started.is_some() && !self.handing_off && self.error.is_none() && sample.is_none() {
            window.request_animation_frame();
        }
        let status = self.error.clone().unwrap_or_else(|| {
            if self.started.is_none() {
                "正在准备字体轮廓…".into()
            } else if self.main.is_some() {
                "组件画廊已就绪".into()
            } else {
                "正在准备组件画廊…".into()
            }
        });
        div()
            .id("gallery-splash")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .p(Spacing::S6)
            // 窗口、Root 和内容三层都保持透明，避免主题底色盖住桌面。
            .bg(gpui_kit::transparent_black())
            .text_color(colors.foreground)
            .font_family(Typography::body_family())
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child("ARC / NATIVE COMPONENTS"),
                    )
                    .child(
                        Button::new("splash-exit")
                            .label("退出")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(|_, _, cx| cx.quit()),
                    ),
            )
            .child(
                div().flex_1().w_full().flex().items_center().child(
                    StrokeText::new("splash-wordmark", "Arc-rs")
                        .config(config)
                        .elapsed(sample.or(elapsed).unwrap_or(0.0)),
                ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S1)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .child("Component Gallery"),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(format!("v{} · {status}", env!("CARGO_PKG_VERSION"))),
                            ),
                    )
                    .child(
                        Button::new("splash-skip")
                            .label("跳过动画")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.skip = true;
                                this.finish(window, cx);
                                cx.notify();
                            })),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{TestAppContext, test::TestWindowExt as _};

    #[gpui_kit::test]
    fn splash_requests_transparent_window(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let options = splash_window_options(cx);
            assert_eq!(
                options.window_background,
                WindowBackgroundAppearance::Transparent
            );
            assert!(options.titlebar.is_none());
            assert!(!options.is_resizable);
        });
    }

    #[gpui_kit::test]
    fn splash_has_wordmark_skip_and_exit(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::install_arc_theme(
                arc_tokens::ThemeMode::Light,
                arc_tokens::Accent::Neutral,
                cx,
            );
        });
        let (_, window) = cx.add_window_view(|_, _| SplashView {
            started: None,
            main: None,
            error: None,
            skip: false,
            handing_off: false,
        });
        window.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.find("splash-wordmark").bounds().size.width > px(200.0));
            assert!(window.find("splash-skip").bounds().size.width > px(0.0));
            assert!(window.find("splash-exit").bounds().size.width > px(0.0));
        });
    }
}
