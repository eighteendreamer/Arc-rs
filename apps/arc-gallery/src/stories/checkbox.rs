//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `checkbox`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Checkbox, CheckboxState};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CHECKBOX_DOC: ComponentDoc = ComponentDoc {
    id: "checkbox",
    stage: "P2",
    registry_id: "checkbox",
    name: Bilingual::new("复选框 Checkbox", "Checkbox"),
    description: Bilingual::new(
        "支持未选 / 已选 / 半选（Indeterminate）三态的复选框：勾选与横杠共享 3 个顶点平滑变形，44×44px 舒适点击热区与 18×18px 独立按压微缩。",
        "Tri-state checkbox (Unchecked / Checked / Indeterminate) where the checkmark and indeterminate dash share 3 vertices to morph smoothly.",
    ),
    preview_code: r#"Checkbox::new("select-all")
    .label("全选通知渠道")
    .description("同时管理邮件与桌面推送")
    .state(self.parent_state)
    .on_checked_change(cx.listener(|this, next: &CheckboxState, _, cx| {
        this.set_all(*next == CheckboxState::Checked);
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "表单内需等待点击提交才生效的布尔勾选项，或多选列表与全选/半选树状选择。",
        "Form selections submitted together, multi-select lists, and parent/child indeterminate trees.",
    )],
    when_not_to_use: &[Bilingual::new(
        "切换后立即生效的系统设置开关——应使用 Switch。",
        "Immediate on/off settings — use Switch.",
    )],
    usage_intro: Bilingual::new(
        "支持 `.checked(bool)`、三态 `.state(CheckboxState)` 与非受控 `.default_checked(bool)`；传入 `.label(...)` 与 `.description(...)` 自动垂直对齐首行基线。",
        "Use `.checked(bool)`, tri-state `.state(CheckboxState)`, or uncontrolled `.default_checked(bool)`. `.label` and `.description` align cleanly to the 18px visual box.",
    ),
    usage_code: r#"use arc_ui::{Checkbox, CheckboxState};

Checkbox::new("agree")
    .label("我已阅读并同意服务条款")
    .default_checked(true)"#,
    api_props: &[
        ApiPropDoc {
            name: ".state / .checked",
            ty: "CheckboxState | bool",
            default: "Unchecked",
            description: Bilingual::new(
                "受控状态（Unchecked / Checked / Indeterminate）。",
                "Controlled state (`Unchecked`, `Checked`, or `Indeterminate`).",
            ),
        },
        ApiPropDoc {
            name: ".default_state / .default_checked",
            ty: "CheckboxState | bool",
            default: "Unchecked",
            description: Bilingual::new("非受控初始状态。", "Initial state when uncontrolled."),
        },
        ApiPropDoc {
            name: ".label / .description",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "主标签与辅助说明文案。",
                "Primary label and optional secondary description.",
            ),
        },
        ApiPropDoc {
            name: ".disabled / .on_checked_change",
            ty: "bool / Fn(&CheckboxState, ...)",
            default: "false / None",
            description: Bilingual::new(
                "禁用状态与三态变更回调。",
                "Disabled flag and state change callback.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Space",
        action: Bilingual::new(
            "在选中与未选间切换（半选态按 Space 切换为已选）。",
            "Toggles checked state (Indeterminate advances to Checked).",
        ),
    }],
    accessibility: &[Bilingual::new(
        "复用 `gpui_kit::base::Checkbox`，暴露标准 `Role::CheckBox` 与 `Toggled::{False, True, Mixed}` 三态语义。",
        "Built on `gpui_kit::base::Checkbox`, exposing `Role::CheckBox` and `Toggled::{False, True, Mixed}`.",
    )],
    motion: &[
        Bilingual::new(
            "背景填充按 `scale 0.6 → 1.0`（`snappy`）弹出；勾选与半选横杠共享 3 顶点经 `spring.morph` 变形，`pathLength` 随 `snappy` 绘制。",
            "Fill springs `0.6 -> 1.0` (`snappy`); check and dash share 3 vertices morphing on `spring.morph` while `pathLength` draws via `snappy`.",
        ),
        Bilingual::new(
            "按压仅微缩 18×18 视觉方块至 `0.95`，点击热区与文字保持纹丝不动。",
            "Only the 18×18 visual square scales to `0.95` on press while the hit target and label stay steady.",
        ),
    ],
    responsive: &[Bilingual::new(
        "内置 `44×44px`（`ControlHeights::MD`）点击热区与 `.self_start()` 内联宽度，防止行尾空白误触。",
        "44×44px hit target with `.self_start()` inline width so trailing whitespace never steals clicks.",
    )],
    performance: &[Bilingual::new(
        "方框、填充与三顶点路径在单次 Canvas 回调绘制，静止零唤醒。",
        "Box, fill, and 3-vertex mark paint in one canvas pass with zero idle wakeups.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/checkbox/checkbox.tsx`；半选 → 选中三态 AccessKit 语义已单测验证。",
        "Upstream reference: `Arc源码/arc-library/registry/components/checkbox/checkbox.tsx`; tri-state AccessKit `Toggled::Mixed` verified in unit tests.",
    )],
};

pub struct CheckboxStory {
    email: bool,
    desktop: bool,
}

impl CheckboxStory {
    pub fn new() -> Self {
        Self {
            email: true,
            desktop: false,
        }
    }
}

impl Render for CheckboxStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let parent_state = match (self.email, self.desktop) {
            (true, true) => CheckboxState::Checked,
            (false, false) => CheckboxState::Unchecked,
            _ => CheckboxState::Indeterminate,
        };

        let preview = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(Spacing::S1)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                Checkbox::new("story-cb-all")
                    .label(locale.text(
                        "全部通知（观察半选 ↔ 勾选三顶点变形）",
                        "All notifications (Indeterminate ↔ Checked morph)",
                    ))
                    .description(locale.text(
                        "控制下方邮件与桌面推送子项",
                        "Controls email and desktop items below",
                    ))
                    .state(parent_state)
                    .on_checked_change(cx.listener(|this, next: &CheckboxState, _, cx| {
                        let on = *next == CheckboxState::Checked;
                        this.email = on;
                        this.desktop = on;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .pl(Spacing::S6)
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        Checkbox::new("story-cb-email")
                            .label(locale.text("邮件通知", "Email alerts"))
                            .checked(self.email)
                            .on_checked_change(cx.listener(|this, next: &CheckboxState, _, cx| {
                                this.email = *next == CheckboxState::Checked;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("story-cb-desktop")
                            .label(locale.text("桌面推送", "Desktop push"))
                            .checked(self.desktop)
                            .on_checked_change(cx.listener(|this, next: &CheckboxState, _, cx| {
                                this.desktop = *next == CheckboxState::Checked;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                Checkbox::new("story-cb-disabled")
                    .label(locale.text("禁用已选中", "Disabled checked"))
                    .checked(true)
                    .disabled(true),
            );

        ComponentDocPage::new(&CHECKBOX_DOC, preview)
    }
}
