//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `elastic-slider` with marks/detents, start/end icons, and disabled state.

use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ElasticSlider, ElasticSliderMark};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div,
};

pub struct ElasticSliderStory {
    volume: f32,
    speed: f32,
}

impl ElasticSliderStory {
    pub fn new() -> Self {
        Self {
            volume: 65.0,
            speed: 1.0,
        }
    }
}

impl Render for ElasticSliderStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;

        div()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XL)
                            .text_color(colors.foreground)
                            .child("Elastic slider"),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(
                                "Rubber-band overscroll past limits (26px), detent tick pulse, trailing value bubble, and bouncy snap-back.",
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S6)
                    .p(Spacing::S6)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        ElasticSlider::new("story-elastic-volume", "Volume")
                            .value(self.volume)
                            .min(0.0)
                            .max(100.0)
                            .step(1.0)
                            .start_icon(IconName::VolumeX)
                            .end_icon(IconName::Volume2)
                            .format(|v| SharedString::from(format!("{v:.0}%")))
                            .marks([
                                ElasticSliderMark::labelled(0.0, "0%"),
                                ElasticSliderMark::labelled(25.0, "25%"),
                                ElasticSliderMark::labelled(50.0, "50%"),
                                ElasticSliderMark::labelled(75.0, "75%"),
                                ElasticSliderMark::labelled(100.0, "100%"),
                            ])
                            .on_value_change(cx.listener(|this, v: &f32, _, cx| {
                                this.volume = *v;
                                cx.notify();
                            })),
                    )
                    .child(
                        ElasticSlider::new("story-elastic-speed", "Playback Speed")
                            .value(self.speed)
                            .min(0.25)
                            .max(2.0)
                            .step(0.25)
                            .format(|v| SharedString::from(format!("{v:.2}x")))
                            .marks([
                                ElasticSliderMark::labelled(0.25, "0.25x"),
                                ElasticSliderMark::labelled(1.0, "1.0x"),
                                ElasticSliderMark::labelled(2.0, "2.0x"),
                            ])
                            .on_value_change(cx.listener(|this, v: &f32, _, cx| {
                                this.speed = *v;
                                cx.notify();
                            })),
                    )
                    .child(
                        ElasticSlider::new("story-elastic-disabled", "Disabled")
                            .value(40.0)
                            .disabled(true),
                    ),
            )
    }
}
