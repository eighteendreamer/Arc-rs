//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `switch` covering controlled, uncontrolled, disabled, and programmatic toggle states.

use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::Switch;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window, div,
    prelude::*,
};

pub struct SwitchStory {
    wifi: bool,
    auto_updates: bool,
}

impl SwitchStory {
    pub fn new() -> Self {
        Self {
            wifi: false,
            auto_updates: true,
        }
    }
}

impl Render for SwitchStory {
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
                            .child("Switch"),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(
                                "Critically damped glide spring (0.30s), held-press thumb stretch (+5px), and programmatic toggle stretch.",
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        Switch::new("story-switch-wifi")
                            .label("Wi-Fi (Controlled)")
                            .checked(self.wifi)
                            .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
                                this.wifi = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("story-switch-updates")
                            .label("Automatic Updates (Controlled)")
                            .checked(self.auto_updates)
                            .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
                                this.auto_updates = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("story-switch-uncontrolled")
                            .label("Uncontrolled (default_checked = true)")
                            .default_checked(true),
                    )
                    .child(
                        Switch::new("story-switch-disabled-off")
                            .label("Disabled (Off)")
                            .checked(false)
                            .disabled(true),
                    )
                    .child(
                        Switch::new("story-switch-disabled-on")
                            .label("Disabled (On)")
                            .checked(true)
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .id("story-switch-programmatic")
                            .test_support()
                            .px(Spacing::S4)
                            .py(Spacing::S2)
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface)
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.foreground)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.wifi = !this.wifi;
                                cx.notify();
                            }))
                            .child("Toggle Wi-Fi Programmatically (shows scaleX stretch)"),
                    ),
            )
    }
}
