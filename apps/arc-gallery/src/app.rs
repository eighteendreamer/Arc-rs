//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Root gallery shell: sidebar story list, preview stage, parameter controls, 0.25x slow-mo, and FPS readout.

use std::time::Instant;

use arc_motion::{ReducedMotionChoice, set_reduced_motion, set_time_scale};
use arc_tokens::{
    Accent, ActiveArcTheme as _, Radii, Spacing, ThemeMode, Typography, install_arc_theme,
};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window, div,
    prelude::*, px,
};

use crate::stories::{
    StoryId, elastic_slider::ElasticSliderStory, p0_motion::P0MotionStory, switch::SwitchStory,
    tabs::TabsStory, toast_stack::ToastStackStory,
};

pub struct GalleryApp {
    pub active_story: StoryId,
    pub mode: ThemeMode,
    pub accent: Accent,
    pub slow_mo: bool,
    pub reduced_motion: bool,
    pub p0_motion: Entity<P0MotionStory>,
    pub switch_story: Entity<SwitchStory>,
    pub tabs_story: Entity<TabsStory>,
    pub elastic_slider_story: Entity<ElasticSliderStory>,
    pub toast_stack_story: Entity<ToastStackStory>,
    last_frame_at: Instant,
    fps_ema: f32,
}

impl GalleryApp {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            active_story: StoryId::Switch,
            mode: ThemeMode::Light,
            accent: Accent::Neutral,
            slow_mo: false,
            reduced_motion: false,
            p0_motion: cx.new(|_| P0MotionStory::new()),
            switch_story: cx.new(|_| SwitchStory::new()),
            tabs_story: cx.new(|_| TabsStory::new()),
            elastic_slider_story: cx.new(|_| ElasticSliderStory::new()),
            toast_stack_story: cx.new(ToastStackStory::new),
            last_frame_at: Instant::now(),
            fps_ema: 60.0,
        }
    }

    pub fn set_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.mode = mode;
        install_arc_theme(self.mode, self.accent, cx);
        cx.notify();
    }

    pub fn set_accent(&mut self, accent: Accent, cx: &mut Context<Self>) {
        self.accent = accent;
        install_arc_theme(self.mode, self.accent, cx);
        cx.notify();
    }

    pub fn set_slow_mo(&mut self, slow_mo: bool, cx: &mut Context<Self>) {
        self.slow_mo = slow_mo;
        set_time_scale(if slow_mo { 0.25 } else { 1.0 }, cx);
        cx.notify();
    }

    pub fn set_reduced_motion(&mut self, reduced: bool, cx: &mut Context<Self>) {
        self.reduced_motion = reduced;
        set_reduced_motion(
            if reduced {
                ReducedMotionChoice::Reduce
            } else {
                ReducedMotionChoice::Allow
            },
            cx,
        );
        cx.notify();
    }

    fn update_fps(&mut self) {
        let now = Instant::now();
        let dt = now
            .saturating_duration_since(self.last_frame_at)
            .as_secs_f32();
        self.last_frame_at = now;
        if dt > 0.0005 && dt < 0.5 {
            let instant_fps = 1.0 / dt;
            self.fps_ema = self.fps_ema * 0.85 + instant_fps * 0.15;
        }
    }

    fn render_pill_button(
        id: &'static str,
        label: &'static str,
        active: bool,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;
        div()
            .id(id)
            .test_support()
            .px(Spacing::S3)
            .py(Spacing::S1)
            .rounded(Radii::PILL)
            .border_1()
            .border_color(if active { colors.accent } else { colors.border })
            .bg(if active {
                colors.accent_subtle
            } else {
                colors.surface
            })
            .text_size(Typography::TEXT_XS)
            .text_color(if active {
                colors.accent_strong
            } else {
                colors.text_secondary
            })
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
            .child(label)
            .into_any_element()
    }
}

impl Render for GalleryApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_fps();
        let colors = cx.arc_theme().colors;
        let active_story = self.active_story;

        let sidebar = div()
            .w(px(240.0))
            .h_full()
            .flex()
            .flex_col()
            .gap(Spacing::S2)
            .p(Spacing::S4)
            .bg(colors.surface_muted)
            .border_r_1()
            .border_color(colors.border)
            .child(
                div()
                    .text_size(Typography::TEXT_LG)
                    .text_color(colors.foreground)
                    .pb(Spacing::S2)
                    .child("Arc-rs Gallery"),
            )
            .children(StoryId::ALL.iter().copied().map(|story| {
                let selected = story == active_story;
                div()
                    .id(story.id())
                    .test_support()
                    .px(Spacing::S3)
                    .py(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .bg(if selected {
                        colors.surface
                    } else {
                        gpui_kit::Hsla::transparent_black()
                    })
                    .border_1()
                    .border_color(if selected {
                        colors.border
                    } else {
                        gpui_kit::Hsla::transparent_black()
                    })
                    .text_size(Typography::TEXT_SM)
                    .text_color(if selected {
                        colors.accent_strong
                    } else {
                        colors.text_secondary
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_story = story;
                        cx.notify();
                    }))
                    .child(format!("{} · {}", story.stage(), story.title()))
            }));

        let toolbar = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(Spacing::S3)
            .px(Spacing::S6)
            .py(Spacing::S3)
            .bg(colors.surface)
            .border_b_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(Self::render_pill_button(
                        "toggle-theme",
                        if self.mode.is_dark() { "Dark" } else { "Light" },
                        self.mode.is_dark(),
                        |this, _, cx| {
                            let next = if this.mode.is_dark() {
                                ThemeMode::Light
                            } else {
                                ThemeMode::Dark
                            };
                            this.set_mode(next, cx);
                        },
                        cx,
                    ))
                    .child(Self::render_pill_button(
                        "toggle-slow-mo",
                        if self.slow_mo {
                            "Slow-Mo 0.25x"
                        } else {
                            "Speed 1.0x"
                        },
                        self.slow_mo,
                        |this, _, cx| this.set_slow_mo(!this.slow_mo, cx),
                        cx,
                    ))
                    .child(Self::render_pill_button(
                        "toggle-reduced-motion",
                        if self.reduced_motion {
                            "Reduce Motion: ON"
                        } else {
                            "Reduce Motion: OFF"
                        },
                        self.reduced_motion,
                        |this, _, cx| this.set_reduced_motion(!this.reduced_motion, cx),
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S1)
                    .children(Accent::ALL.iter().copied().map(|accent| {
                        let active = accent == self.accent;
                        Self::render_pill_button(
                            accent.name(),
                            accent.name(),
                            active,
                            move |this, _, cx| this.set_accent(accent, cx),
                            cx,
                        )
                    }))
                    .child(
                        div()
                            .pl(Spacing::S3)
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!("{:.0} FPS", self.fps_ema)),
                    ),
            );

        let stage = match active_story {
            StoryId::P0Motion => div().size_full().child(self.p0_motion.clone()),
            StoryId::Switch => div().size_full().child(self.switch_story.clone()),
            StoryId::Tabs => div().size_full().child(self.tabs_story.clone()),
            StoryId::ElasticSlider => div().size_full().child(self.elastic_slider_story.clone()),
            StoryId::ToastStack => div().size_full().child(self.toast_stack_story.clone()),
        };

        div()
            .size_full()
            .flex()
            .flex_row()
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(toolbar)
                    .child(div().flex_1().p(Spacing::S6).child(stage)),
            )
    }
}

#[cfg(test)]
mod tests {
    use arc_motion::{is_reduced_motion, time_scale};
    use gpui_kit::{TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[gpui_kit::test]
    fn gallery_controls_toggle_theme_slow_mo_and_reduced_motion(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });

        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click("toggle-theme", cx);
            window.click("toggle-slow-mo", cx);
            window.click("toggle-reduced-motion", cx);
        });

        cx.read(|cx| {
            let app = view.read(cx);
            assert_eq!(app.mode, ThemeMode::Dark);
            assert!(app.slow_mo);
            assert!(app.reduced_motion);
            assert!((time_scale(cx) - 0.25).abs() < 1e-6);
            assert!(is_reduced_motion(cx));
        });
    }
}
