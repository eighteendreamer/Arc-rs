//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `action-button`.

use std::time::Duration;

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ActionButton, ActionButtonState, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ACTION_BUTTON_DOC: ComponentDoc = ComponentDoc {
    id: "action-button",
    stage: "P2",
    registry_id: "action-button",
    name: Bilingual::new("动作按钮 Action button", "Action button"),
    description: Bilingual::new(
        "专为异步提交设计的三态流转按钮：空闲（右箭头）→ 进行中（旋转弧）→ 成功（手绘路径勾选）→ 自动复位，文案宽度平滑变形不跳动。",
        "Three-phase async submit button cycling Idle (arrow) -> Pending (spinner) -> Success (hand-drawn checkmark) -> auto-reset with zero-overshoot width morphing.",
    ),
    preview_code: r#"ActionButton::new("publish-btn", "发布版本")
    .pending_label("发布中…")
    .success_label("已发布")
    .pending_duration(Duration::from_millis(900))
    .reset_after(Duration::from_millis(2400))
    .on_action(cx.listener(|this, _, cx| {
        this.publish_count += 1;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "触发有明确异步结果的提交动作（保存配置、发布、导出），希望原地展示「进行中 → 已完成」闭环反馈。",
            "Async commit actions (save, publish, export) that benefit from an in-place pending-to-success confirmation loop.",
        ),
        Bilingual::new(
            "不想为此额外弹出全局 Toast，只需在按钮自身给出轻量完成提示时。",
            "Lightweight completion confirmation directly on the trigger without raising a separate toast.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "普通导航、对话框取消或瞬时状态切换——使用标准 Button 即可。",
            "Ordinary navigation, modal cancel, or instant triggers — use standard Button.",
        ),
        Bilingual::new(
            "需要用户在触发前长按防误触的破坏性操作——应使用 Hold to confirm。",
            "Destructive actions needing deliberate press-and-hold confirmation — use Hold to confirm.",
        ),
    ],
    usage_intro: Bilingual::new(
        "既可通过 `.state(ActionButtonState)` 完全受控驱动真实异步任务，也可省略 `.state(...)` 配合 `.pending_duration(...)` 与 `.reset_after(...)` 自动完成三态流转。",
        "Drive real async tasks with controlled `.state(ActionButtonState)`, or omit `.state(...)` and pair `.pending_duration(...)` + `.reset_after(...)` for self-managed progression.",
    ),
    usage_code: r#"use std::time::Duration;
use arc_ui::{ActionButton, ActionButtonState};

ActionButton::new("save-settings", "Save changes")
    .pending_label("Saving")
    .success_label("Saved")
    .state(self.save_state)
    .on_action(cx.listener(|this, _, cx| {
        this.start_save(cx);
    }))"#,
    api_props: &[
        ApiPropDoc {
            name: "ActionButton::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID 与空闲态文案（同时作为默认 `accessibility_label`）。",
                "Stable element ID and idle label (also used as default accessible name).",
            ),
        },
        ApiPropDoc {
            name: ".pending_label / .success_label",
            ty: "SharedString",
            default: "\"Saving\" / \"Saved\"",
            description: Bilingual::new(
                "进行中与成功态显示的文案，切换时自动触发 0.24s 临界阻尼宽度过渡。",
                "Labels shown during Pending and Success phases with critically damped 0.24s width morphing.",
            ),
        },
        ApiPropDoc {
            name: ".state(ActionButtonState)",
            ty: "Option<Idle | Pending | Success>",
            default: "None",
            description: Bilingual::new(
                "受控生命周期阶段；省略时由组件内部计时自动流转并复位。",
                "Controlled lifecycle phase; omit for built-in timed progression and reset.",
            ),
        },
        ApiPropDoc {
            name: ".pending_duration / .reset_after",
            ty: "Duration",
            default: "0ms / 2400ms",
            description: Bilingual::new(
                "非受控模式下的进行中持续时长与成功后自动回到 Idle 的延迟。",
                "Uncontrolled Pending duration and Success-to-Idle auto-reset delay.",
            ),
        },
        ApiPropDoc {
            name: ".disabled(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "禁用按钮（降低透明度至 0.7 并拒绝交互）。",
                "Disables interaction and dims the button to 0.7 opacity.",
            ),
        },
        ApiPropDoc {
            name: ".on_action(fn)",
            ty: "Fn(&(), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击或键盘激活回调（`Pending` 与 `disabled` 时自动拦截防重入）。",
                "Triggered on activation; swallowed during Pending and disabled states.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "移入或移出焦点；进入 `Pending` 态期间仍保持焦点不丢失。",
                "Moves focus; remains focusable during Pending so keyboard users never lose their place.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "触发 `on_action` 并进入进行中状态。",
                "Triggers `on_action` and transitions into Pending.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "底层复用 `gpui_kit::base::Button`，暴露 `Role::Button`；`Pending` 期间不设 `disabled`，防止键盘焦点在保存中途丢失。",
            "Built on `gpui_kit::base::Button` (`Role::Button`); keeps focusable during Pending while ignoring duplicate presses.",
        ),
        Bilingual::new(
            "始终保留稳定无障碍名称（默认取空闲态 `label`），避免读屏焦点名称随动画频繁跳变。",
            "Preserves a stable accessible name across phase changes.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "文案槽宽度采用 `SpringSpec::visual(0.24, 0.0)` 临界阻尼弹簧平滑过渡，新文案以 160ms `2px → 0` 上浮淡入。",
            "Label slot width morphs via `SpringSpec::visual(0.24, 0.0)` while incoming text rises `2px -> 0` over 160ms.",
        ),
        Bilingual::new(
            "17×17 尾部图标槽依次演绎：右箭头水平进出 → 700ms 旋转弧 → `PolylinePath::slice` 手绘路径勾选（50ms 延迟 + `duration.standard` + `ease.enter`）。",
            "17×17 icon slot transitions from ArrowRight -> 700ms spinning arc -> hand-drawn `pathLength` checkmark (`50ms` delay + `duration.standard`).",
        ),
        Bilingual::new(
            "减弱动画开启时取消按压缩放与箭头位移，勾选路径直接绘制完成且加载弧静止。",
            "Under Reduce Motion, press scale and slide offsets are skipped, the checkmark draws instantly, and the spinner stays static.",
        ),
    ],
    responsive: &[Bilingual::new(
        "按钮宽度紧贴文案自动伸缩，按压缩放按宽窄断点自适应（>220px 压至 `0.985`，常规 `0.97`）。",
        "Hugs its active label cleanly and adapts press scale by width (>220px -> `0.985`, standard -> `0.97`).",
    )],
    performance: &[Bilingual::new(
        "旋转弧与手绘勾选均以 GPUI `PathBuilder` 直接矢量光栅化，零位图资源开销，完成后立即停止动画帧。",
        "Both spinner arc and drawn checkmark render directly via GPUI `PathBuilder` with zero idle wakeups once reset.",
    )],
    ai_notes: &[
        Bilingual::new(
            "驱动真实异步任务时，优先使用受控 `.state(...)` 并在异步任务返回后把状态更新为 `ActionButtonState::Success` 或回退 `Idle`。",
            "For real async work, prefer controlled `.state(...)` and transition to `Success` or back to `Idle` when the task resolves.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/action-button/action-button.tsx`；0.24s 宽度弹簧曲线与 Pending 防重入已单测覆盖。",
            "Upstream reference: `Arc源码/arc-library/registry/components/action-button/action-button.tsx`; width spring and Pending click-swallow are unit-tested.",
        ),
    ],
};

pub struct ActionButtonStory {
    controlled_state: ActionButtonState,
    auto_runs: usize,
}

impl ActionButtonStory {
    pub fn new() -> Self {
        Self {
            controlled_state: ActionButtonState::Idle,
            auto_runs: 0,
        }
    }
}

impl Render for ActionButtonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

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
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "非受控自动流转（点击体验：保存 → 保存中 900ms → 手绘勾选 2.4s → 自动复位）",
                                "Uncontrolled auto-cycle (click: Save -> Saving 900ms -> Drawn checkmark 2.4s -> Idle)",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                ActionButton::new(
                                    "story-action-auto",
                                    locale.text("保存配置", "Save changes"),
                                )
                                .pending_label(locale.text("正在保存…", "Saving"))
                                .success_label(locale.text("已保存", "Saved"))
                                .pending_duration(Duration::from_millis(900))
                                .reset_after(Duration::from_millis(2400))
                                .on_action(cx.listener(|this, _, _, cx| {
                                    this.auto_runs += 1;
                                    cx.notify();
                                })),
                            )
                            .child(
                                ActionButton::new(
                                    "story-action-disabled",
                                    locale.text("禁用态", "Disabled"),
                                )
                                .disabled(true),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(format!(
                                        "{}: {}",
                                        locale.text("执行次数", "Runs"),
                                        self.auto_runs
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .pt(Spacing::S3)
                    .border_t_1()
                    .border_color(colors.border_subtle)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "受控阶段检查（手动切换 Idle / Pending / Success）",
                                "Controlled phase inspector (Idle / Pending / Success)",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                ActionButton::new(
                                    "story-action-controlled",
                                    locale.text("发布构建", "Publish release"),
                                )
                                .pending_label(locale.text("发布中…", "Publishing…"))
                                .success_label(locale.text("发布成功", "Published"))
                                .state(self.controlled_state)
                                .on_action(cx.listener(|this, _, _, cx| {
                                    this.controlled_state = ActionButtonState::Pending;
                                    cx.notify();
                                })),
                            )
                            .child(
                                Button::new("story-action-set-idle")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .label("Idle")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.controlled_state = ActionButtonState::Idle;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-action-set-pending")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .label("Pending")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.controlled_state = ActionButtonState::Pending;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-action-set-success")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .label("Success")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.controlled_state = ActionButtonState::Success;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );

        ComponentDocPage::new(&ACTION_BUTTON_DOC, preview)
    }
}
