//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `popover`.

use std::{cell::Cell, rc::Rc};

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ArcPopover, Button, ButtonSize, ButtonVariant, PopoverSide, Switch};
use gpui_kit::{
    App, Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const POPOVER_DOC: ComponentDoc = ComponentDoc {
    id: "popover",
    stage: "P3",
    registry_id: "popover",
    name: Bilingual::new("弹出面板 Popover", "Popover"),
    description: Bilingual::new(
        "点击触发器后在它旁边展开一块可交互面板：面板接收焦点，点击面板外部或按 Esc 关闭。默认出现在触发器下方，间距 6px。",
        "A click-anchored interactive panel beside its trigger: it takes focus and closes on an outside press or Escape, opening below with a 6px gap by default.",
    ),
    preview_code: r#"ArcPopover::new("filters", |window, cx| {
    div().child("面板内容").into_any_element()
})
.trigger(Button::new("filters-btn").label("筛选"))"#,
    when_to_use: &[Bilingual::new(
        "需要在原地展开一小块可交互内容：筛选、快速设置、账号菜单。",
        "A small interactive surface that belongs to its trigger: filters, quick settings, account menus.",
    )],
    when_not_to_use: &[Bilingual::new(
        "纯文字解释——使用 Tooltip；需要遮挡页面的模态任务——使用 Dialog。",
        "One-line explanations — use Tooltip; modal tasks that block the page — use Dialog.",
    )],
    usage_intro: Bilingual::new(
        "传入面板构建闭包与触发器；`.side(PopoverSide)` 选择浮层在触发器的哪一侧。面板内容每帧重建，因此可以直接读写你自己的状态。",
        "Pass a panel builder plus a trigger; `.side(PopoverSide)` picks which side the panel hangs from. The content is rebuilt each frame, so it can read and write your own state.",
    ),
    usage_code: r#"use arc_ui::{ArcPopover, PopoverSide};

ArcPopover::new("account", |_, _| account_panel().into_any_element())
    .side(PopoverSide::Bottom)
    .trigger(Button::new("account-btn").label("账户"))"#,
    api_props: &[
        ApiPropDoc {
            name: "ArcPopover::new(id, content)",
            ty: "Fn(&mut Window, &mut App) -> AnyElement",
            default: "—",
            description: Bilingual::new(
                "面板内容构建闭包（打开期间每帧调用）。",
                "Panel builder, called every frame while open.",
            ),
        },
        ApiPropDoc {
            name: ".trigger(element)",
            ty: "impl Selectable + IntoElement",
            default: "空按钮",
            description: Bilingual::new(
                "点击切换面板；Arc 的 Button 也可直接作为触发器。",
                "Toggles the panel on click; Arc's Button works directly as a trigger.",
            ),
        },
        ApiPropDoc {
            name: ".side(PopoverSide)",
            ty: "Top | Bottom | Left | Right",
            default: "Bottom",
            description: Bilingual::new(
                "面板相对触发器的方向。",
                "Which side of the trigger the panel occupies.",
            ),
        },
        ApiPropDoc {
            name: "内置行为",
            ty: "—",
            default: "—",
            description: Bilingual::new(
                "外部按下、Esc 关闭；面板获得焦点并作为非模态 `dialog` 暴露给读屏。",
                "Outside press and Escape dismiss; the panel takes focus and is exposed as a non-modal `dialog`.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "在触发器上打开或关闭面板。",
                "Opens or closes the panel from the trigger.",
            ),
        },
        KeyBindingDoc {
            key: "Esc",
            action: Bilingual::new(
                "关闭面板并把焦点交还。",
                "Closes the panel and returns focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "触发器携带展开状态，面板以 `Role::Dialog` 暴露为非模态对话框；焦点在打开时移入面板。",
        "The trigger carries its expanded state and the panel is a non-modal `Role::Dialog`; focus moves into the panel when it opens.",
    )],
    motion: &[Bilingual::new(
        "打开时 `160ms` / `ease.enter` 淡入，同时从触发器方向滑入 `5px`（`0.42s`，Arc 为 `duration-spring` 580ms）。减弱动画下直接出现。",
        "Opens with a `160ms` / `ease.enter` fade plus a `5px` slide from the trigger (`0.42s`; Arc uses `duration-spring` 580ms). Reduced motion shows it instantly.",
    )],
    responsive: &[Bilingual::new(
        "面板最小 12rem、最大 22rem，超出宽度自动换行。",
        "Panels run from 12rem to 22rem and wrap.",
    )],
    performance: &[Bilingual::new(
        "关闭时完全不渲染面板；打开期间只在淡入/滑入未收敛时请求帧。",
        "Nothing renders while closed, and frames are requested only until the fade and slide settle.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/popover/popover.tsx`；行为层直接复用 `gpui_kit::base::Popover`（点击切换、外部按下、Esc、焦点、非模态 dialog）。本地设计：关闭时立即卸载（没有 Arc 的 160ms 退场），且基座锚点不做自动翻边。",
        "Upstream: `Arc源码/arc-library/registry/components/popover/popover.tsx`; behaviour is reused from `gpui_kit::base::Popover` (toggle, outside press, Escape, focus, non-modal dialog). Local design: content unmounts immediately on close (no 160ms exit) and the base anchor does not flip sides automatically.",
    )],
};

pub struct PopoverStory {
    notifications: bool,
    plan: Rc<Cell<usize>>,
}

impl PopoverStory {
    pub fn new() -> Self {
        Self {
            notifications: true,
            plan: Rc::new(Cell::new(0)),
        }
    }
}

impl Render for PopoverStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let entity = cx.entity();

        // Panel 1: an interactive switch bound to the story's own state.
        let notification_panel = {
            let entity = entity.clone();
            move |_window: &mut Window, cx: &mut App| {
                let enabled = entity.read(cx).notifications;
                let entity = entity.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .font_semibold()
                            .child(locale.text("通知", "Notifications")),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "运行结束后在角落提示，不打断当前操作。",
                                "Toast in the corner when a run finishes.",
                            )),
                    )
                    .child(
                        Switch::new("story-popover-switch")
                            .checked(enabled)
                            .label(locale.text("启用通知", "Enable"))
                            .on_checked_change(move |next, _, cx| {
                                entity.update(cx, |this, cx| {
                                    this.notifications = *next;
                                    cx.notify();
                                });
                            }),
                    )
                    .into_any_element()
            }
        };

        // Panel 2: static copy with two actions.
        let density_panel = move |_window: &mut Window, _cx: &mut App| {
            div()
                .flex()
                .flex_col()
                .gap(Spacing::S3)
                .child(
                    div()
                        .text_size(Typography::TEXT_SM)
                        .font_semibold()
                        .child(locale.text("列表密度", "List density")),
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_XS)
                        .text_color(colors.text_secondary)
                        .child(locale.text(
                            "紧凑模式每行显示 44px，舒适模式 56px。",
                            "Compact rows are 44px tall; comfortable rows are 56px.",
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(Spacing::S2)
                        .child(
                            Button::new("story-popover-density-a")
                                .label(locale.text("紧凑", "Compact"))
                                .variant(ButtonVariant::Primary)
                                .size(ButtonSize::Sm),
                        )
                        .child(
                            Button::new("story-popover-density-b")
                                .label(locale.text("舒适", "Comfortable"))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm),
                        ),
                )
                .into_any_element()
        };

        // Panel 3: selection kept in an Rc<Cell>, read on every rebuilt frame.
        let plan = self.plan.clone();
        let plan_panel = move |_window: &mut Window, _cx: &mut App| {
            let current = plan.get();
            let labels = [
                locale.text("个人", "Personal"),
                locale.text("团队", "Team"),
                locale.text("企业", "Enterprise"),
            ];
            let mut column = div().flex().flex_col().gap(Spacing::S2).child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_semibold()
                    .child(locale.text("选择方案", "Choose a plan")),
            );
            for (index, label) in labels.into_iter().enumerate() {
                let plan = plan.clone();
                column = column.child(
                    Button::new(format!("story-popover-plan-{index}"))
                        .label(label)
                        .variant(if current == index {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, _| plan.set(index)),
                );
            }
            column.into_any_element()
        };

        let plan_name = [
            locale.text("个人", "Personal"),
            locale.text("团队", "Team"),
            locale.text("企业", "Enterprise"),
        ][self.plan.get() % 3];

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "点击展开；点击面板外或按 Esc 关闭",
                                "Click to open; an outside press or Escape closes",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                ArcPopover::new("story-popover-notify", notification_panel)
                                    .trigger(
                                        Button::new("story-popover-notify-btn")
                                            .label(locale.text("通知设置", "Notifications"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm),
                                    ),
                            )
                            .child(
                                ArcPopover::new("story-popover-density", density_panel)
                                    .side(PopoverSide::Right)
                                    .trigger(
                                        Button::new("story-popover-density-btn")
                                            .label(locale.text("列表密度", "Density"))
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm),
                                    ),
                            )
                            .child(
                                ArcPopover::new("story-popover-plan", plan_panel)
                                    .side(PopoverSide::Top)
                                    .trigger(
                                        Button::new("story-popover-plan-btn")
                                            .label(locale.text("升级方案", "Upgrade"))
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_secondary)
                    .child(format!(
                        "{}: {} · {}: {}",
                        locale.text("通知", "Notifications"),
                        if self.notifications {
                            locale.text("开", "on")
                        } else {
                            locale.text("关", "off")
                        },
                        locale.text("方案", "Plan"),
                        plan_name
                    )),
            );

        ComponentDocPage::new(&POPOVER_DOC, preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{
        ElementId, InputEvent as _, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, point,
        px, size,
        test::{TestEventExt as _, TestWindowExt as _},
    };

    fn panel_id() -> ElementId {
        ElementId::NamedChild(
            ElementId::from("story-popover-notify").into(),
            "panel".into(),
        )
    }

    /// 固定预览内的 Popover：面板锚定在触发器下方、随内容滚动保持相对位置，
    /// 面板内部可真实点击，Esc 只关闭面板且不改变容器尺寸。
    /// （越界绘制的通用能力由 context_menu 的裁剪测试覆盖。）
    #[gpui_kit::test]
    fn fixed_preview_popover_anchors_and_stays_interactive(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| PopoverStory::new());
        cx.simulate_resize(size(px(900.0), px(1000.0)));
        cx.update(|w, cx| {
            w.render_frame(cx);
            w.render_frame(cx);
            let frame = w.find("doc-preview-frame-popover").bounds();

            w.click("story-popover-notify-btn", cx);
            w.render_frame(cx);
            w.render_frame(cx);
            let trigger = w.find("story-popover-notify-btn").bounds();
            let panel = w.find(panel_id()).bounds();
            assert!(
                panel.top() >= trigger.bottom(),
                "面板应锚定在触发器下方：panel={panel:?} trigger={trigger:?}"
            );

            // 在容器内滚动，面板与触发器的相对位置应保持不变。
            w.pointer_move(frame.center(), None, cx);
            w.dispatch_event(
                ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(-40.0))),
                    modifiers: Default::default(),
                    touch_phase: TouchPhase::Moved,
                    source: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            w.render_frame(cx);
            w.render_frame(cx);
            let moved_trigger = w.find("story-popover-notify-btn").bounds();
            let moved_panel = w.find(panel_id()).bounds();
            let gap_before = f32::from(panel.top() - trigger.bottom());
            let gap_after = f32::from(moved_panel.top() - moved_trigger.bottom());
            assert!(
                (gap_before - gap_after).abs() <= 1.0,
                "滚动后锚点偏移：{gap_before} -> {gap_after}"
            );

            let before = view.read(cx).notifications;
            w.click("story-popover-switch", cx);
            w.render_frame(cx);
            assert_ne!(view.read(cx).notifications, before, "面板内部应可真实点击");

            w.press("escape", cx);
            w.render_frame(cx);
            assert!(w.try_find(panel_id()).is_none());
            assert_eq!(w.find("doc-preview-frame-popover").bounds(), frame);
        });
    }
}
