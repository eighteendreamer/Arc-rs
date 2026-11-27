//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `tabs` covering shared-layout pill glide, height morphing, disabled tab, and overflow scrolling.

use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{TabItem, Tabs};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

pub struct TabsStory {
    active_primary: SharedString,
    active_overflow: SharedString,
}

impl TabsStory {
    pub fn new() -> Self {
        Self {
            active_primary: "overview".into(),
            active_overflow: "mon".into(),
        }
    }
}

impl Render for TabsStory {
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
                            .child("Tabs"),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(
                                "Scoped FLIP shared-layout highlight (motion.spring.morph), directional panel slide, height morphing, and overflow scroll fades.",
                            ),
                    ),
            )
            .child(
                div()
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        Tabs::new("story-tabs-primary")
                            .value(self.active_primary.clone())
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.active_primary = next.clone();
                                cx.notify();
                            }))
                            .tab(TabItem::new("overview", "Overview").content(|_, _| {
                                div().child(
                                    "Overview panel: concise summary demonstrating smooth shared-layout pill gliding and directional panel motion.",
                                )
                            }))
                            .tab(TabItem::new("activity", "Activity & Logs").content(|_, _| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(Spacing::S2)
                                    .child("Activity line 1 — Deployment succeeded in 4.2s.")
                                    .child("Activity line 2 — Theme tokens synced to GPUI Kit.")
                                    .child("Activity line 3 — Taller panel tests smooth height morphing.")
                            }))
                            .tab(TabItem::new("settings", "Settings").content(|_, _| {
                                div().child("Settings panel: keyboard Left/Right/Home/End + Enter/Space.")
                            }))
                            .tab(
                                TabItem::new("archived", "Archived")
                                    .disabled(true)
                                    .content(|_, _| div().child("Disabled tab")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child("Constrained width (320px) with overflow scroll controls & 35px edge-fade mask"),
                    )
                    .child(
                        Tabs::new("story-tabs-overflow")
                            .max_width(px(320.0))
                            .value(self.active_overflow.clone())
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.active_overflow = next.clone();
                                cx.notify();
                            }))
                            .tabs([
                                TabItem::new("mon", "Monday").content(|_, _| div().child("Monday schedule")),
                                TabItem::new("tue", "Tuesday").content(|_, _| div().child("Tuesday schedule")),
                                TabItem::new("wed", "Wednesday").content(|_, _| div().child("Wednesday schedule")),
                                TabItem::new("thu", "Thursday").content(|_, _| div().child("Thursday schedule")),
                                TabItem::new("fri", "Friday").content(|_, _| div().child("Friday schedule")),
                                TabItem::new("sat", "Saturday").content(|_, _| div().child("Saturday schedule")),
                            ]),
                    ),
            )
    }
}
