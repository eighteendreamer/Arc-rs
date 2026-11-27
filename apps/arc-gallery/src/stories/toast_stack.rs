//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `toast-stack` with bilingual zh-CN / en-US copy and safe Undo morph.

use arc_motion::motion_now;
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ToastAction, ToastOptions, ToastPatch, ToastPosition, ToastStack, ToastStackStore, ToastType,
};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, TestSupportExt as _,
    Window, base::StyledExt as _, div, prelude::*, px,
};

pub struct ToastStackStory {
    pub store: Entity<ToastStackStore>,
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
        let hover_bg = colors.surface_muted;
        div()
            .id(id)
            .test_support()
            .px(Spacing::S3)
            .py(Spacing::S2)
            .rounded(Radii::PILL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .hover(move |s| s.bg(hover_bg))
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
        let locale = cx.arc_locale();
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
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(format!(
                                "{} ({})",
                                locale.text("通知堆叠 Toast stack", "Toast stack"),
                                count
                            )),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "新通知从底边弹簧升起、旧通知折叠缩进（PEEK=14px）、悬停展开列表、支持右滑关闭与原地 Morph 更新。",
                                "Tucked stack (PEEK=14px, scale step 0.05), hover fan-out (morph spring), swipe-right dismiss, and in-place loading -> success morph.",
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(Self::btn(
                        "toast-push-success",
                        locale.text("成功通知", "Success"),
                        |this, _, cx| {
                            this.counter += 1;
                            let n = this.counter;
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(match loc {
                                        arc_tokens::Locale::ZhCn => format!("部署 #{n} 已上线"),
                                        arc_tokens::Locale::EnUs => format!("Deployment #{n} live"),
                                    })
                                    .kind(ToastType::Success)
                                    .description(loc.text(
                                        "边缘节点已在 1.4s 内完成分发。",
                                        "Edge workers propagated in 1.4s.",
                                    )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-info-action",
                        locale.text("信息 + 撤销按钮", "Info + Undo Action"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            let store_for_action = this.store.clone();
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(loc.text("会话已归档", "Thread archived"))
                                        .kind(ToastType::Info)
                                        .description(loc.text(
                                            "已从活跃收件箱移出。",
                                            "Moved out of active inbox.",
                                        ))
                                        .action(ToastAction::new(
                                            loc.text("撤销", "Undo"),
                                            move |id, _, cx| {
                                                let now_a = motion_now(cx);
                                                let loc_a = cx.arc_locale();
                                                let id_owned = id.clone();
                                                store_for_action.update(cx, |s, _| {
                                                    s.update(
                                                        id_owned.as_ref(),
                                                        ToastPatch {
                                                            kind: Some(ToastType::Success),
                                                            title: Some(
                                                                loc_a
                                                                    .text("已恢复会话", "Thread restored")
                                                                    .into(),
                                                            ),
                                                            description: Some(Some(
                                                                loc_a
                                                                    .text("已重新放回收件箱。", "Back in your inbox.")
                                                                    .into(),
                                                            )),
                                                            action: Some(None),
                                                            ..Default::default()
                                                        },
                                                        now_a,
                                                    );
                                                });
                                            },
                                        )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-warning",
                        locale.text("警告通知", "Warning"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(loc.text(
                                        "接近频率上限",
                                        "Rate limit approaching",
                                    ))
                                    .kind(ToastType::Warning)
                                    .description(loc.text(
                                        "本小时配额已消耗 85%。",
                                        "85% of hourly quota consumed.",
                                    )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-error",
                        locale.text("错误通知", "Error"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(loc.text("构建失败", "Build failed"))
                                        .kind(ToastType::Error)
                                        .description(loc.text(
                                            "请查看编译器日志排查详情。",
                                            "Check compiler logs for details.",
                                        )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-loading",
                        locale.text("加载中 -> 原地变形", "Loading -> Morph"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            if let Some(id) = this.loading_id.take() {
                                this.store.update(cx, |s, _| {
                                    s.update(
                                        id.as_ref(),
                                        ToastPatch {
                                            kind: Some(ToastType::Success),
                                            title: Some(
                                                loc.text("同步完成", "Sync complete").into(),
                                            ),
                                            description: Some(Some(
                                                loc.text(
                                                    "全部 12 个文件已同步。",
                                                    "All 12 files synced.",
                                                )
                                                .into(),
                                            )),
                                            ..Default::default()
                                        },
                                        now,
                                    );
                                });
                            } else {
                                let id = this.store.update(cx, |s, _| {
                                    s.toast(
                                        ToastOptions::new(loc.text(
                                            "正在同步工作区…",
                                            "Syncing workspace…",
                                        ))
                                        .kind(ToastType::Loading)
                                        .description(loc.text(
                                            "再次点击将原地变形为成功态。",
                                            "Click again to morph into Success.",
                                        )),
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
                        locale.text("全部关闭", "Dismiss All"),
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
