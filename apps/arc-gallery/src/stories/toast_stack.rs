//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `toast-stack` covering all 5 types, in-place morph update, actions, and hover expand.

use arc_motion::motion_now;
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ToastAction, ToastOptions, ToastPatch, ToastPosition, ToastStack, ToastStackStore, ToastType,
};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, TestSupportExt as _,
    Window, div, prelude::*, px,
};

pub struct ToastStackStory {
    store: Entity<ToastStackStore>,
    counter: usize,
    loading_id: Option<SharedString>,
}

impl ToastStackStory {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = cx.new(|_| ToastStackStore::default());
        Self {
            store,
            counter: 0,
            loading_id: None,
        }
    }

    fn btn(
        id: &'static str,
        label: &'static str,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;
        div()
            .id(id)
            .test_support()
            .px(Spacing::S3)
            .py(Spacing::S2)
            .rounded(Radii::PILL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .text_size(Typography::TEXT_SM)
            .text_color(colors.foreground)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
            .child(label)
            .into_any_element()
    }
}

impl Render for ToastStackStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let count = self.store.read(cx).count();

        div()
            .relative()
            .size_full()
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
                            .child(format!("Toast stack ({count} queued)")),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(
                                "Tucked stack (PEEK=14px, scale step 0.05), hover fan-out (morph spring), swipe-right dismiss, and in-place loading -> success morph.",
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(Self::btn(
                        "toast-push-success",
                        "Success",
                        |this, _, cx| {
                            this.counter += 1;
                            let n = this.counter;
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(format!("Deployment #{n} live"))
                                        .kind(ToastType::Success)
                                        .description("Edge workers propagated in 1.4s."),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-info-action",
                        "Info + Undo Action",
                        |this, _, cx| {
                            let now = motion_now(cx);
                            let store_for_action = this.store.clone();
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new("Thread archived")
                                        .kind(ToastType::Info)
                                        .description("Moved out of active inbox.")
                                        .action(ToastAction::new("Undo", move |id, _, cx| {
                                            let now_a = motion_now(cx);
                                            let id_owned = id.clone();
                                            store_for_action.update(cx, |s, _| {
                                                s.update(
                                                    id_owned.as_ref(),
                                                    ToastPatch {
                                                        kind: Some(ToastType::Success),
                                                        title: Some("Thread restored".into()),
                                                        description: Some(Some(
                                                            "Back in your inbox.".into(),
                                                        )),
                                                        action: Some(None),
                                                        ..Default::default()
                                                    },
                                                    now_a,
                                                );
                                            });
                                        })),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-warning",
                        "Warning",
                        |this, _, cx| {
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new("Rate limit approaching")
                                        .kind(ToastType::Warning)
                                        .description("85% of hourly quota consumed."),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-error",
                        "Error",
                        |this, _, cx| {
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new("Build failed")
                                        .kind(ToastType::Error)
                                        .description("Check compiler logs for details."),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-loading",
                        "Loading -> Morph",
                        |this, _, cx| {
                            let now = motion_now(cx);
                            if let Some(id) = this.loading_id.take() {
                                this.store.update(cx, |s, _| {
                                    s.update(
                                        id.as_ref(),
                                        ToastPatch {
                                            kind: Some(ToastType::Success),
                                            title: Some("Sync complete".into()),
                                            description: Some(Some("All 12 files synced.".into())),
                                            ..Default::default()
                                        },
                                        now,
                                    );
                                });
                            } else {
                                let id = this.store.update(cx, |s, _| {
                                    s.toast(
                                        ToastOptions::new("Syncing workspace…")
                                            .kind(ToastType::Loading)
                                            .description("Click again to morph into Success."),
                                        now,
                                    )
                                });
                                this.loading_id = Some(id);
                            }
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-dismiss-all",
                        "Dismiss All",
                        |this, _, cx| {
                            let now = motion_now(cx);
                            this.loading_id = None;
                            this.store.update(cx, |s, _| s.dismiss_all(now));
                            cx.notify();
                        },
                        cx,
                    )),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(360.0))
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_muted)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        ToastStack::new("story-toast-stack", self.store.clone())
                            .contained(true)
                            .position(ToastPosition::BottomRight)
                            .visible_toasts(3),
                    ),
            )
    }
}
