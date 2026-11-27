//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `split-button`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{SplitButton, SplitButtonAction, SplitButtonVariant};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SPLIT_BUTTON_DOC: ComponentDoc = ComponentDoc {
    id: "split-button",
    stage: "P2",
    registry_id: "split-button",
    name: Bilingual::new("分裂按钮 Split button", "Split button"),
    description: Bilingual::new(
        "将高频主动作与 2–5 个相近下拉选项合并为一枚胶囊：主半区支持弹簧按压与宽度变形，下拉触发半区保持静止以精准锚定浮层菜单。",
        "Pairs a primary action with 2–5 sibling menu options inside one joined pill; the main half presses and morphs width while the trigger stays still to anchor the menu.",
    ),
    preview_code: r#"SplitButton::new("merge-split", self.mode_label.clone())
    .variant(SplitButtonVariant::Primary)
    .icon(IconName::GitMerge)
    .on_click(cx.listener(|this, _, _, cx| {
        this.runs += 1;
        cx.notify();
    }))
    .actions([
        SplitButtonAction::new("压缩合并 Squash").on_select(...),
        SplitButtonAction::new("变基合并 Rebase").on_select(...),
        SplitButtonAction::new("关闭 PR").destructive(true).on_select(...),
    ])"#,
    when_to_use: &[
        Bilingual::new(
            "存在一个明确默认动作（如「合并提交」或「保存草稿」），同时需要提供 2–5 个紧密相关的备选方式时。",
            "One clear default action (e.g. Merge PR, Save) accompanied by 2–5 closely related alternatives.",
        ),
        Bilingual::new(
            "选择下拉选项后主动作文案会原地更新，希望按钮宽度平滑弹簧过渡时。",
            "When selecting a menu option updates the primary label in place with smooth width morphing.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "多个平级独立操作并排展示——应使用 Button group。",
            "Multiple peer actions of equal weight — use Button group.",
        ),
        Bilingual::new(
            "没有主默认动作、仅用于打开菜单——应使用标准 Button + Dropdown menu。",
            "No default primary action — use a standard Button + Dropdown menu.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `SplitButton::new(id, label).on_click(...)` 定义主动作，`.actions([...])` 定义下拉项；支持 `Primary`（44px 圆角矩形）与 `Secondary`（36px 胶囊）两种变体。",
        "Define the primary click via `.on_click(...)` and dropdown entries via `.actions([...])`. Supports `Primary` (44px) and `Secondary` (36px pill) variants.",
    ),
    usage_code: r#"use arc_ui::{SplitButton, SplitButtonAction, SplitButtonVariant};

SplitButton::new("publish-split", "立即发布")
    .variant(SplitButtonVariant::Secondary)
    .actions([
        SplitButtonAction::new("定时发布"),
        SplitButtonAction::new("保存为草稿"),
        SplitButtonAction::new("丢弃变更").destructive(true),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "SplitButton::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID 与主按钮文案，文案变更自动触发 `spring.morph` 宽度过渡。",
                "Stable element ID and primary label; changing it morphs width via `spring.morph`.",
            ),
        },
        ApiPropDoc {
            name: ".variant(SplitButtonVariant)",
            ty: "Primary | Secondary",
            default: "Primary",
            description: Bilingual::new(
                "视觉层级与高度（Primary 44px 圆角矩形 / Secondary 36px 胶囊）。",
                "Visual variant (`Primary` 44px rounded control or `Secondary` 36px pill).",
            ),
        },
        ApiPropDoc {
            name: ".icon(IconName)",
            ty: "Option<IconName>",
            default: "None",
            description: Bilingual::new(
                "主动作前置图标。",
                "Optional leading icon on the primary half.",
            ),
        },
        ApiPropDoc {
            name: ".actions(iter)",
            ty: "Vec<SplitButtonAction>",
            default: "[]",
            description: Bilingual::new(
                "下拉菜单选项（支持 `icon`、`disabled`、`destructive` 与 `on_select`）。",
                "Dropdown menu items supporting `icon`, `disabled`, `destructive`, and `on_select`.",
            ),
        },
        ApiPropDoc {
            name: ".on_click / .disabled",
            ty: "Fn(&(), &mut Window, &mut App) / bool",
            default: "None / false",
            description: Bilingual::new(
                "主半区点击回调与整组禁用开关。",
                "Primary half click handler and whole-control disabled flag.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "在主半区触发主动作；在箭头半区展开/关闭下拉菜单；在菜单中确认当前高亮项。",
                "Activates primary action, toggles menu on trigger, or selects highlighted menu item.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "菜单展开时在可用选项间循环高亮（自动跳过 disabled 项）。",
                "Cycles highlight across enabled menu items while skipping disabled items.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("立即关闭下拉菜单。", "Closes the open dropdown menu."),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "主半区与下拉触发半区均为独立 `gpui_kit::base::Button`（`Role::Button`），菜单与菜单项分别暴露 `Role::Menu` 与 `Role::MenuItem`。",
            "Primary and trigger halves are independent `BaseButton` controls (`Role::Button`); menu exposes `Role::Menu` and `Role::MenuItem`.",
        ),
        Bilingual::new(
            "点击菜单或按钮外部区域时自动收起浮层，避免焦点与层级残留。",
            "Clicking outside dismisses the deferred menu cleanly.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "按压主半区时整枚胶囊绕中心压至 `0.97`；按压下拉触发半区仅以底色反馈而不缩放，保证浮层精准锚定。",
            "Pressing the primary half scales the pill to `0.97`; pressing the trigger responds in color only so the menu anchors to a still rect.",
        ),
        Bilingual::new(
            "下拉箭头通过 `motion.spring.snappy` 旋转 `0° ↔ 180°`，菜单按 `ArcPresence`（`y: -5px → 0`，130ms 退场）展开，菜单项以 35ms 错层淡入（上限 4 项）。",
            "Chevron rotates `0° <-> 180°` via `snappy`; menu enters from `-5px` with 130ms exit and 35ms item stagger (capped at 4).",
        ),
    ],
    responsive: &[Bilingual::new(
        "菜单通过 `deferred(...).with_priority(1)` 浮层右对齐锚定在按钮正下方，不挤压下方页面流布局。",
        "Menu renders in a deferred overlay right-aligned beneath the trigger without shifting layout flow.",
    )],
    performance: &[Bilingual::new(
        "菜单关闭且退场动画结束后完全卸载菜单节点，零后台绘制或事件监听开销。",
        "Unmounts menu nodes and outside-click listeners immediately once exit presence finishes.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/split-button/split-button.tsx`；主动作点击、菜单展开与菜单项选择已覆盖单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/split-button/split-button.tsx`; primary click, menu open, and item selection are unit-tested.",
    )],
};

pub struct SplitButtonStory {
    primary_mode: SharedString,
    secondary_mode: SharedString,
    last_event: SharedString,
}

impl SplitButtonStory {
    pub fn new() -> Self {
        Self {
            primary_mode: "merge".into(),
            secondary_mode: "copy".into(),
            last_event: "—".into(),
        }
    }
}

impl Render for SplitButtonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let primary_label = match self.primary_mode.as_ref() {
            "squash" => locale.text("压缩合并 Squash", "Squash and merge"),
            "rebase" => locale.text("变基合并 Rebase", "Rebase and merge"),
            _ => locale.text("合并提交 Merge", "Merge pull request"),
        };
        let secondary_label = match self.secondary_mode.as_ref() {
            "markdown" => locale.text("复制 Markdown", "Copy as Markdown"),
            _ => locale.text("复制页面链接", "Copy page link"),
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .min_h(px(210.0))
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S4)
                    .child(
                        SplitButton::new("story-split-primary", primary_label)
                            .variant(SplitButtonVariant::Primary)
                            .icon(IconName::Check)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_event =
                                    format!("Primary action: {}", this.primary_mode).into();
                                cx.notify();
                            }))
                            .actions([
                                SplitButtonAction::new(
                                    locale.text("合并提交 Merge", "Merge pull request"),
                                )
                                .icon(IconName::Check)
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.primary_mode = "merge".into();
                                        this.last_event = "Mode -> merge".into();
                                        cx.notify();
                                    },
                                )),
                                SplitButtonAction::new(
                                    locale.text("压缩合并 Squash", "Squash and merge"),
                                )
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.primary_mode = "squash".into();
                                        this.last_event = "Mode -> squash".into();
                                        cx.notify();
                                    },
                                )),
                                SplitButtonAction::new(
                                    locale.text("变基合并 Rebase", "Rebase and merge"),
                                )
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.primary_mode = "rebase".into();
                                        this.last_event = "Mode -> rebase".into();
                                        cx.notify();
                                    },
                                )),
                                SplitButtonAction::new(
                                    locale.text("关闭此 PR", "Close pull request"),
                                )
                                .destructive(true)
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.last_event = "Destructive -> Close PR".into();
                                        cx.notify();
                                    },
                                )),
                            ]),
                    )
                    .child(
                        SplitButton::new("story-split-secondary", secondary_label)
                            .variant(SplitButtonVariant::Secondary)
                            .icon(IconName::Copy)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_event =
                                    format!("Secondary action: {}", this.secondary_mode).into();
                                cx.notify();
                            }))
                            .actions([
                                SplitButtonAction::new(
                                    locale.text("复制页面链接", "Copy page link"),
                                )
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.secondary_mode = "copy".into();
                                        cx.notify();
                                    },
                                )),
                                SplitButtonAction::new(
                                    locale.text("复制 Markdown", "Copy as Markdown"),
                                )
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.secondary_mode = "markdown".into();
                                        cx.notify();
                                    },
                                )),
                                SplitButtonAction::new(
                                    locale.text("导出 PDF（不可用）", "Export PDF (disabled)"),
                                )
                                .disabled(true),
                            ]),
                    )
                    .child(
                        SplitButton::new("story-split-disabled", locale.text("禁用态", "Disabled"))
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{}: {}",
                        locale.text("最近事件", "Last event"),
                        self.last_event
                    )),
            );

        ComponentDocPage::new(&SPLIT_BUTTON_DOC, preview)
    }
}
