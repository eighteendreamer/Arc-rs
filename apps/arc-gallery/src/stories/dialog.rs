//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `dialog`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ArcDialog, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DIALOG_DOC: ComponentDoc = ComponentDoc {
    id: "dialog",
    stage: "P3",
    registry_id: "dialog",
    name: Bilingual::new("对话框 Dialog", "Dialog"),
    description: Bilingual::new(
        "居中模态对话框：半透明遮罩按 220ms 渐显，440px 浮层卡片沿 `spring.smooth` 从 +8px 浮起入场；当打开期间 `title` 或 `description` 文案变化时，旧文案向上淡出、新文案自底部浮起（`SwapText`）；退场期间允许点击穿透以支持中途重新打开。",
        "Centered modal dialog: backdrop fades in over 220ms while the 440px card rises 8px on `spring.smooth`; changing `title` or `description` while open crossfades vertically via `SwapText`; exit allows click-through so the trigger can reopen mid-flight.",
    ),
    preview_code: r#"ArcDialog::new("archive-dialog", "归档工作区")
    .description("归档后项目将变为只读，可随时在设置中恢复。")
    .trigger(Button::new("open-btn", "打开对话框"))
    .content(dialog_body)"#,
    when_to_use: &[Bilingual::new(
        "需要阻断背景交互以完成确认、短表单或分步向导的模态任务。",
        "Modal confirmations, short forms, or multi-step flows that require focused attention.",
    )],
    when_not_to_use: &[Bilingual::new(
        "无需打断当前上下文的轻量检查或长列表浏览——请改用 `ArcPopover` 或 `Drawer`。",
        "Non-blocking contextual inspection or tall scrollable panels — prefer `ArcPopover` or `Drawer`.",
    )],
    usage_intro: Bilingual::new(
        "使用 `ArcDialog::new(id, title)` 创建对话框，通过 `.description(...)`、`.trigger(...)` 与 `.content(...)` 组合。支持非受控（`.default_open(...)`）或受控（`.open(bool)` + `.on_open_change(...)`）模式。在对话框打开状态下切换 `title` 或 `description` 会自动触发 `SwapText` 上浮过渡。",
        "Build with `ArcDialog::new(id, title)` and chain `.description(...)`, `.trigger(...)`, and `.content(...)`. Supports uncontrolled (`.default_open(...)`) or controlled (`.open(bool)` + `.on_open_change(...)`) state. Updating `title` or `description` while open automatically plays the `SwapText` vertical transition.",
    ),
    usage_code: r#"use arc_ui::{ArcDialog, Button, ButtonVariant};

ArcDialog::new("confirm-release", title)
    .description(description)
    .open(is_open)
    .on_open_change(|next, _, cx| { /* sync open state */ })
    .trigger(
        Button::new("open-dialog", "发布版本")
            .variant(ButtonVariant::Primary),
    )
    .content(body_element)"#,
    api_props: &[
        ApiPropDoc {
            name: "ArcDialog::new(id, title)",
            ty: "(impl Into<ElementId>, impl Into<SharedString>)",
            default: "—",
            description: Bilingual::new(
                "创建对话框并指定标题（打开期间变更标题会触发 `SwapText` 垂直切换）。",
                "Creates a dialog with a title (live title changes animate via `SwapText`).",
            ),
        },
        ApiPropDoc {
            name: ".description(SharedString)",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "头部副标题说明，同样支持打开期间的 `SwapText` 上浮切换。",
                "Optional header description, also animated with `SwapText` when changed live.",
            ),
        },
        ApiPropDoc {
            name: ".trigger(IntoElement) / .content(IntoElement)",
            ty: "impl IntoElement",
            default: "None",
            description: Bilingual::new(
                "点击打开对话框的触发器元素，以及渲染在 24px 内边距 `.body` 区域的主题内容。",
                "Optional trigger element and the `.body` content rendered inside 24px padding.",
            ),
        },
        ApiPropDoc {
            name: ".open(bool) / .default_open(bool) / .on_open_change(Fn)",
            ty: "Option<bool> / bool / Fn(&bool, &mut Window, &mut App)",
            default: "None / false",
            description: Bilingual::new(
                "受控与非受控开关状态以及状态变更回调。",
                "Controlled/uncontrolled open state and change callback.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Esc",
        action: Bilingual::new(
            "关闭当前打开的对话框并触发 `on_open_change(false)`。",
            "Dismisses the open dialog and fires `on_open_change(false)`.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "对话框卡片标记 `Role::Dialog` 与 `aria_label(title)`，右上角关闭按钮带 `aria_label(\"Close dialog\")`，打开时自动捕获键盘焦点。",
        "Card carries `Role::Dialog` and `aria_label(title)`; the close button carries `aria_label(\"Close dialog\")` and focus moves into the dialog on open.",
    )],
    motion: &[Bilingual::new(
        "遮罩入场 `220ms ease.enter`、退场 `160ms ease.standard`；卡片透明度 `160ms ease.enter`，垂直位移由 `spring.smooth (0.35s, bounce 0)` 从 `+8px` 推至 `0px`，退场时在 `160ms` 内回落至 `+4px`；`SwapText` 旧文本 `160ms` 上移 `-5px` 淡出，新文本 `220ms` 从 `+5px` 浮起；右上角关闭按钮按下时微缩至 `0.92`。",
        "Backdrop fades in over `220ms ease.enter` and out over `160ms ease.standard`; card fades in over `160ms` while rising `+8px -> 0px` on `spring.smooth (0.35s, bounce 0)`, and exits toward `+4px` over `160ms`; `SwapText` lifts old text `-5px` (`160ms`) and raises new text from `+5px` (`220ms`).",
    )],
    responsive: &[Bilingual::new(
        "卡片宽度为 `min(100vw - 32px, 440px)`，在窄窗口下自动留出 16px 双侧边距。",
        "Card width is `min(100vw - 32px, 440px)`, preserving a 16px margin on each side in narrow viewports.",
    )],
    performance: &[Bilingual::new(
        "退场动画完成后彻底卸载 `deferred` 模态子树；仅在进退场或 `SwapText` 切换期间请求动画帧。",
        "Unmounts the `deferred` modal subtree once exit completes; requests animation frames only during enter/exit or `SwapText` transitions.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/dialog/dialog.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/dialog/dialog.tsx` & `.module.css`.",
    )],
};

pub struct DialogStory {
    open: bool,
    step: usize,
}

impl DialogStory {
    pub fn new() -> Self {
        Self {
            open: false,
            step: 0,
        }
    }
}

impl Render for DialogStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let open = self.open;
        let step = self.step;

        let (title, description, body_note) = match step {
            0 => (
                locale.text("发布 Arc-rs v0.4.0", "Publish Arc-rs v0.4.0"),
                locale.text(
                    "将向工作区推送最新 P3 浮层组件包并更新变更日志。",
                    "This will publish the P3 overlay package and update the workspace changelog.",
                ),
                locale.text(
                    "第 1 步（共 2 步）：确认版本号与目标分支 main。点击“下一步”体验打开状态下的 SwapText 标题上浮切换。",
                    "Step 1 of 2: Verify version tag and target branch `main`. Click Next to see `SwapText` animate the header in place.",
                ),
            ),
            _ => (
                locale.text("准备就绪，确认签名", "Ready to sign & deploy"),
                locale.text(
                    "所有 92 项自动化测试与 Clippy 检查均已通过。",
                    "All 92 automated tests and Clippy lints passed cleanly.",
                ),
                locale.text(
                    "第 2 步（共 2 步）：点击“完成发布”或按 Esc 关闭对话框。",
                    "Step 2 of 2: Click Finish or press Esc to close the dialog.",
                ),
            ),
        };

        let dialog_body = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(
                div()
                    .p(Spacing::S3)
                    .rounded(Radii::CONTROL)
                    .bg(colors.surface_muted)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_secondary)
                    .child(body_note),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("dialog-step-toggle")
                            .label(if step == 0 {
                                locale.text("下一步（切换标题）", "Next step (swap copy)")
                            } else {
                                locale.text("上一步", "Previous step")
                            })
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.step = (this.step + 1) % 2;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("dialog-confirm-close")
                            .label(locale.text("完成发布", "Finish release"))
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Primary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    ),
            );

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S4)
                    .child(
                        ArcDialog::new("story-arc-dialog", title)
                            .description(description)
                            .open(open)
                            .on_open_change(cx.listener(|this, next: &bool, _, cx| {
                                this.open = *next;
                                if *next {
                                    this.step = 0;
                                }
                                cx.notify();
                            }))
                            .trigger(
                                Button::new("story-dialog-open-btn")
                                    .label(locale.text("打开模态对话框", "Open modal dialog"))
                                    .variant(ButtonVariant::Primary),
                            )
                            .content(dialog_body),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "支持点击遮罩、右上角 × 按钮或按 Esc 关闭",
                                "Dismiss via backdrop click, top-right × button, or Esc",
                            )),
                    ),
            );

        ComponentDocPage::new(&DIALOG_DOC, preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        App, ElementId, MouseButton, TestAppContext, point, px, size,
        test::{TestEventExt as _, TestWindowExt as _},
    };

    fn child(name: &'static str) -> ElementId {
        ElementId::NamedChild(ElementId::from("story-arc-dialog").into(), name.into())
    }

    /// 测试时钟默认冻结；推进时钟并多渲染几帧，让退场遮罩完成卸载。
    /// 否则上一轮的整窗 deferred 遮罩会留在最上层，挡住后续点击。
    fn settle(w: &mut Window, cx: &mut App) {
        cx.background_executor()
            .advance_clock(std::time::Duration::from_millis(400));
        for _ in 0..3 {
            w.render_frame(cx);
        }
    }

    #[gpui_kit::test]
    fn fixed_preview_dialog_uses_window_backdrop_and_preserves_frame(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| DialogStory::new());
        for width in [900.0, 420.0] {
            cx.simulate_resize(size(px(width), px(1000.0)));
            cx.update(|w, cx| {
                w.render_frame(cx);
                w.render_frame(cx);
                let frame = w.find("doc-preview-frame-dialog").bounds();
                w.click(child("trigger"), cx);
                w.render_frame(cx);
                w.render_frame(cx);
                assert!(view.read(cx).open);
                let backdrop = w.find(child("backdrop")).bounds();
                assert_eq!(backdrop.origin, point(px(0.0), px(0.0)));
                assert_eq!(backdrop.size, size(px(width), px(1000.0)));
                w.click("dialog-step-toggle", cx);
                w.render_frame(cx);
                assert_eq!(view.read(cx).step, 1);
                w.press("escape", cx);
                w.render_frame(cx);
                assert!(!view.read(cx).open);
                settle(w, cx);
                w.click(child("trigger"), cx);
                w.render_frame(cx);
                // 窗口级“外部按下”监听会用 1ms 打开窗口过滤掉触发的同一次点击；
                // 测试时钟默认冻结，需要显式推进，模拟真实用户稍后点击遮罩。
                cx.background_executor()
                    .advance_clock(std::time::Duration::from_millis(5));
                w.render_frame(cx);
                assert!(view.read(cx).open);
                let outside = point(px(4.0), px(4.0));
                w.pointer_down(outside, MouseButton::Left, cx);
                w.pointer_up(outside, MouseButton::Left, cx);
                w.render_frame(cx);
                assert!(!view.read(cx).open);
                assert_eq!(w.find("doc-preview-frame-dialog").bounds(), frame);
                settle(w, cx);
            });
        }
    }
}
