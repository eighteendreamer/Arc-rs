//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `switch` with bilingual zh-CN / en-US copy.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::Switch;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window,
    base::StyledExt as _, div, prelude::*,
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
        let locale = cx.arc_locale();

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
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(locale.text("开关 Switch", "Switch")),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "临界阻尼滑行弹簧（0.30s）、长按拇指伸长（+5px）与外部状态变更时的质量拉伸。",
                                "Critically damped glide spring (0.30s), held-press thumb stretch (+5px), and programmatic toggle stretch.",
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(Spacing::S2)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        Switch::new("story-switch-wifi")
                            .label(locale.text("Wi-Fi（受控模式）", "Wi-Fi (Controlled)"))
                            .checked(self.wifi)
                            .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
                                this.wifi = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("story-switch-updates")
                            .label(locale.text("自动更新（受控模式）", "Automatic Updates (Controlled)"))
                            .checked(self.auto_updates)
                            .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
                                this.auto_updates = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("story-switch-uncontrolled")
                            .label(locale.text(
                                "非受控模式（default_checked = true）",
                                "Uncontrolled (default_checked = true)",
                            ))
                            .default_checked(true),
                    )
                    .child(
                        Switch::new("story-switch-disabled-off")
                            .label(locale.text("禁用（关闭）", "Disabled (Off)"))
                            .checked(false)
                            .disabled(true),
                    )
                    .child(
                        Switch::new("story-switch-disabled-on")
                            .label(locale.text("禁用（开启）", "Disabled (On)"))
                            .checked(true)
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S3)
                    .child({
                        let hover_bg = colors.surface_muted;
                        div()
                            .id("story-switch-programmatic")
                            .test_support()
                            .px(Spacing::S4)
                            .py(Spacing::S2)
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface)
                            .hover(move |s| s.bg(hover_bg))
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.foreground)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.wifi = !this.wifi;
                                cx.notify();
                            }))
                            .child(locale.text(
                                "代码切换 Wi-Fi（观察 scaleX 质量拉伸）",
                                "Toggle Wi-Fi Programmatically (shows scaleX stretch)",
                            ))
                    }),
            )
    }
}
