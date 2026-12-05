//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `split-button`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{SplitButton, SplitButtonAction, SplitButtonVariant};
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, assets::IconName, div,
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
            "在 on_select 回调中更新受控 label 与主动作，让备选操作原地替换默认动作。",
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
        "通过 `SplitButton::new(id, label).on_click(...)` 定义主动作，`.actions([...])` 定义下拉项；支持 `Primary`（36px 控制高度、圆角矩形）与 `Secondary`（32px 控制高度、胶囊）两种变体。",
        "Define the primary click via `.on_click(...)` and dropdown entries via `.actions([...])`. Supports `Primary` (36px control, rounded) and `Secondary` (32px control, pill) variants.",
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
                "视觉层级与高度（Primary 36px 圆角矩形 / Secondary 32px 胶囊）。",
                "Visual variant (`Primary` 36px rounded control or `Secondary` 32px pill).",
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
                "菜单项支持 icon、disabled、destructive 与 on_select；destructive 仅控制危险样式，不禁用，也不自动替换主 label。",
                "Dropdown entries support icon, disabled, destructive and on_select. Label replacement is controlled by the caller.",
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
            action: Bilingual::new(
                "关闭菜单并将焦点返回箭头按钮。",
                "Closes the menu and restores focus to the chevron.",
            ),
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
            "label 改变时逐字淡入/退出，保留共同前后缀；图标交叉过渡，内容宽度走 spring.morph。GPUI 模糊按项目约定降级为透明度与位移。",
            "Pressing the primary half scales the pill to `0.97`; pressing the trigger responds in color only so the menu anchors to a still rect.",
        ),
        Bilingual::new(
            "下拉箭头通过 `motion.spring.snappy` 旋转 `0° ↔ 180°`，菜单按 `ArcPresence`（`y: -5px → 0`，130ms 退场）展开，菜单项以 35ms 错层淡入（上限 4 项）。",
            "Chevron rotates with snappy spring; menu uses presence and stagger. Reduced motion removes displacement, press scaling and width spring, retaining a short fade.",
        ),
    ],
    responsive: &[Bilingual::new(
        "菜单右对齐触发器，距窗口边缘至少 12px，底部不足时翻到上方；两半不收缩，窄屏独占一行。Secondary 主半区最小 142px。",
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
    secondary_copied: bool,
    last_event: SharedString,
}

impl SplitButtonStory {
    pub fn new() -> Self {
        Self {
            primary_mode: "merge".into(),
            secondary_mode: "copy".into(),
            secondary_copied: false,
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
            "close" => locale.text("关闭此 PR", "Close pull request"),
            _ => locale.text("合并提交 Merge", "Merge pull request"),
        };
        let secondary_label = if self.secondary_copied {
            locale.text("已复制", "Copied")
        } else {
            match self.secondary_mode.as_ref() {
                "markdown" => locale.text("复制 Markdown", "Copy as Markdown"),
                _ => locale.text("复制页面链接", "Copy page link"),
            }
        };

        let preview = div()
            .id("split-button-preview")
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S6)
            .p(Spacing::S6)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S4)
                    .child(
                        SplitButton::new("story-split-primary", primary_label)
                            .variant(SplitButtonVariant::Primary)
                            .icon(if self.primary_mode.as_ref() == "close" {
                                IconName::X
                            } else {
                                IconName::GitMerge
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.last_event =
                                    format!("Primary action: {}", this.primary_mode).into();
                                cx.notify();
                            }))
                            .actions([
                                SplitButtonAction::new(
                                    locale.text("合并提交 Merge", "Merge pull request"),
                                )
                                .icon(if self.primary_mode.as_ref() == "merge" {
                                    IconName::Check
                                } else {
                                    IconName::GitMerge
                                })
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
                                .icon(if self.primary_mode.as_ref() == "squash" {
                                    IconName::Check
                                } else {
                                    IconName::GitMerge
                                })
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
                                .icon(if self.primary_mode.as_ref() == "rebase" {
                                    IconName::Check
                                } else {
                                    IconName::GitMerge
                                })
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
                                .icon(if self.primary_mode.as_ref() == "close" {
                                    IconName::Check
                                } else {
                                    IconName::X
                                })
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.primary_mode = "close".into();
                                        this.last_event = "Mode -> close (demo only)".into();
                                        cx.notify();
                                    },
                                )),
                            ]),
                    )
                    .child(
                        SplitButton::new("story-split-secondary", secondary_label)
                            .variant(SplitButtonVariant::Secondary)
                            .icon(if self.secondary_copied { IconName::Check } else { IconName::Copy })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.secondary_copied = true;
                                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(if this.secondary_mode.as_ref() == "markdown" {
                                    "[Arc Split button](https://uiarc.dev/components/split-button)".into()
                                } else { "https://uiarc.dev/components/split-button".into() }));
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
                                        this.secondary_copied = false;
                                        cx.notify();
                                    },
                                )),
                                SplitButtonAction::new(
                                    locale.text("复制 Markdown", "Copy as Markdown"),
                                )
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.secondary_mode = "markdown".into();
                                        this.secondary_copied = false;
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

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        MouseButton, TestAppContext,
        test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    };

    #[gpui_kit::test]
    fn split_button_copy_morphs_label_and_icon(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| SplitButtonStory::new());
        cx.update(|window, cx| {
            window.render_frame(cx);
            let p = window.find_by_label("复制页面链接").bounds().center();
            window.pointer_down(p, MouseButton::Left, cx);
            window.pointer_up(p, MouseButton::Left, cx);
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(view.read(cx).secondary_copied);
            assert_eq!(
                window.find_by_label("已复制").role(),
                Some(gpui_kit::Role::Button)
            );
            assert!(cx.read_from_clipboard().is_some());
        });
    }

    #[gpui_kit::test]
    fn split_button_destructive_choice_replaces_primary_in_both_themes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| SplitButtonStory::new());
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            cx.update(|window, cx| {
                install_arc_theme(mode, Accent::Violet, cx);
                view.update(cx, |story, cx| {
                    story.primary_mode = "merge".into();
                    cx.notify();
                });
                window.render_frame(cx);
                let t = window
                    .find_by_label("合并提交 Merge more actions")
                    .bounds()
                    .center();
                window.pointer_down(t, MouseButton::Left, cx);
                window.pointer_up(t, MouseButton::Left, cx);
                window.render_frame(cx);
                let item = window.find_by_label("关闭此 PR");
                // 菜单通过窗口边界定位，不应溢出左边缘。
                assert!(item.bounds().left() >= Spacing::S3);
                let p = item.bounds().center();
                window.pointer_down(p, MouseButton::Left, cx);
                window.pointer_up(p, MouseButton::Left, cx);
            });
            cx.run_until_parked();
            cx.update(|window, cx| {
                window.render_frame(cx);
                assert_eq!(view.read(cx).primary_mode.as_ref(), "close");
                let primary = window.find_by_label("关闭此 PR");
                assert_eq!(primary.role(), Some(gpui_kit::Role::Button));
                let p = primary.bounds().center();
                window.pointer_down(p, MouseButton::Left, cx);
                window.pointer_up(p, MouseButton::Left, cx);
            });
            cx.run_until_parked();
            cx.update(|_, cx| {
                assert_eq!(view.read(cx).last_event.as_ref(), "Primary action: close")
            });
        }
    }
}
