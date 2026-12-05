//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `button-group`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ButtonGroup, ButtonGroupItem, ButtonGroupMenu, ButtonGroupMenuItem, ButtonGroupOrientation,
    ButtonGroupSize, ButtonGroupVariant,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const BUTTON_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "button-group",
    stage: "P2",
    registry_id: "button-group",
    name: Bilingual::new("按钮组 Button group", "Button group"),
    description: Bilingual::new(
        "将一组相关动作合并为共享圆角与发丝分隔线的连续表面：悬停/按压时由同一枚柔和高亮胶囊在分段间弹簧滑行，相邻分隔线自动退让。",
        "Joins related actions into one shared surface with hairline dividers and a single travelling highlight pill that glides between segments.",
    ),
    preview_code: r#"ButtonGroup::new("doc-actions", "文档操作")
    .variant(ButtonGroupVariant::Outline)
    .items([
        ButtonGroupItem::new("edit", "编辑").icon(IconName::Pencil),
        ButtonGroupItem::new("share", "分享").icon(IconName::Share2),
        ButtonGroupItem::new("copy", "复制").icon(IconName::Copy),
    ])
    .menu(ButtonGroupMenu::new("更多操作", [
        ButtonGroupMenuItem::new("archive", "归档"),
        ButtonGroupMenuItem::new("delete", "删除").destructive(true),
    ]))"#,
    when_to_use: &[
        Bilingual::new(
            "工具栏或文档顶部一组同等重要、语义紧密相关的平级操作（如编辑 / 分享 / 导出 + 更多菜单）。",
            "Peer toolbar actions of equal weight grouped cleanly together with an optional overflow menu.",
        ),
        Bilingual::new(
            "需要横向或纵向紧密排列按钮并减少视觉边框噪音时。",
            "Reducing border clutter when placing 2–5 adjacent controls horizontally or vertically.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "在互斥状态之间做单选（如 日 / 周 / 月）——应使用 Segmented control。",
            "Mutually exclusive state selection — use Segmented control.",
        ),
        Bilingual::new(
            "存在一个压倒性的默认主动作 + 下拉备选——应使用 Split button。",
            "One primary default action + secondary dropdown — use Split button.",
        ),
    ],
    usage_intro: Bilingual::new(
        "支持 `Outline` / `Solid` 变体、`Sm` / `Md` 尺寸、`Horizontal` / `Vertical` 方向以及可选尾部 `.menu(ButtonGroupMenu)` 溢出菜单。",
        "Supports `Outline` / `Solid` variants, `Sm` / `Md` sizes, `Horizontal` / `Vertical` layouts, and an optional trailing `.menu(...)`.",
    ),
    usage_code: r#"use arc_ui::{ButtonGroup, ButtonGroupItem, ButtonGroupVariant};

ButtonGroup::new("toolbar", "Formatting")
    .variant(ButtonGroupVariant::Solid)
    .items([
        ButtonGroupItem::new("bold", "Bold").icon_only(true),
        ButtonGroupItem::new("italic", "Italic").icon_only(true),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "ButtonGroup::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID 与组级无障碍名称（`Role::Group`）。",
                "Stable element ID and accessible group name (`Role::Group`).",
            ),
        },
        ApiPropDoc {
            name: ".items(iter)",
            ty: "Vec<ButtonGroupItem>",
            default: "[]",
            description: Bilingual::new(
                "分段动作集合（支持 `icon`、`icon_only`、`disabled`、`on_select`）。",
                "Segment definitions supporting `icon`, `icon_only`, `disabled`, and `on_select`.",
            ),
        },
        ApiPropDoc {
            name: ".menu(ButtonGroupMenu)",
            ty: "Option<ButtonGroupMenu>",
            default: "None",
            description: Bilingual::new(
                "尾部折叠箭头触发器与下拉菜单项列表。",
                "Optional trailing chevron trigger and dropdown menu items.",
            ),
        },
        ApiPropDoc {
            name: ".variant / .size / .orientation",
            ty: "Outline|Solid / Sm|Md / Horizontal|Vertical",
            default: "Outline / Md / Horizontal",
            description: Bilingual::new(
                "表面填充风格、高度尺寸与排列方向。",
                "Surface style, height scale, and horizontal/vertical layout.",
            ),
        },
        ApiPropDoc {
            name: ".disabled(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "整组禁用并降低透明度至 0.52。",
                "Disables every segment and dims to 0.52 opacity.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "按顺序在各分段与菜单触发器间移动焦点。",
                "Moves focus sequentially across segments and menu trigger.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "激活当前分段或展开尾部菜单。",
                "Activates the focused segment or opens the trailing menu.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown / Escape",
            action: Bilingual::new(
                "菜单展开时浏览选项或按 Escape 收起。",
                "Navigates or dismisses the open trailing menu.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "外层容器暴露 `Role::Group` 与组名称，各分段为 `BaseButton`（`Role::Button`），菜单与菜单项暴露 `Role::Menu` / `Role::MenuItem`。",
        "Container exposes `Role::Group`; segments use `BaseButton` (`Role::Button`), and overflow menu uses `Role::Menu` / `Role::MenuItem`.",
    )],
    motion: &[
        Bilingual::new(
            "单枚内缩 3px 的高亮胶囊在组局部坐标系下通过 `sample_shared_layout` + `motion.spring.snappy` 滑行，鼠标离开时柔和淡出。",
            "Single 3px-inset highlight pill glides in group-local coordinates via `sample_shared_layout` (`snappy`) and fades cleanly on pointer leave.",
        ),
        Bilingual::new(
            "高亮抵达某个分段时，左右两侧的 1px 发丝分隔线自动隐藏，使整组视觉上浑然一体。",
            "Adjacent 1px hairline dividers hide whenever the highlight rests on a segment.",
        ),
    ],
    responsive: &[Bilingual::new(
        "支持横向工具栏与纵向堆叠（`ButtonGroupOrientation::Vertical`）两种排布，菜单自动对齐外边缘。",
        "Supports both horizontal toolbars and vertical stacks with edge-aligned menus.",
    )],
    performance: &[Bilingual::new(
        "高亮胶囊由单次背景 Canvas `paint_quad` 绘制，所有分段共享一个 FLIP 通道，零多余重排。",
        "Shared highlight pill paints in a single backdrop canvas pass with zero sibling reflow.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/button-group/button-group.tsx`；分段点击与尾部菜单触发均已覆盖单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/button-group/button-group.tsx`; segment clicks and trailing menu actions are unit-tested.",
    )],
};

pub struct ButtonGroupStory {
    last_action: SharedString,
}

impl ButtonGroupStory {
    pub fn new() -> Self {
        Self {
            last_action: "—".into(),
        }
    }
}

impl Render for ButtonGroupStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .min_h(px(230.0))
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
                        ButtonGroup::new(
                            "story-bg-outline",
                            locale.text("文档操作", "Document actions"),
                        )
                        .variant(ButtonGroupVariant::Outline)
                        .items([
                            ButtonGroupItem::new("edit", locale.text("编辑", "Edit"))
                                .icon(IconName::Pencil)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Edit".into();
                                    cx.notify();
                                })),
                            ButtonGroupItem::new("copy", locale.text("复制", "Copy"))
                                .icon(IconName::Copy)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Copy".into();
                                    cx.notify();
                                })),
                            ButtonGroupItem::new("lock", locale.text("锁定", "Lock"))
                                .icon(IconName::Lock)
                                .disabled(true),
                        ])
                        .menu(ButtonGroupMenu::new(
                            locale.text("更多操作", "More actions"),
                            [
                                ButtonGroupMenuItem::new(
                                    "dup",
                                    locale.text("创建副本", "Duplicate"),
                                )
                                .icon(IconName::Copy)
                                .on_select(cx.listener(
                                    |this, _, _, cx| {
                                        this.last_action = "Menu -> Duplicate".into();
                                        cx.notify();
                                    },
                                )),
                                ButtonGroupMenuItem::new("del", locale.text("删除文档", "Delete"))
                                    .icon(IconName::Trash)
                                    .destructive(true)
                                    .on_select(cx.listener(|this, _, _, cx| {
                                        this.last_action = "Menu -> Delete".into();
                                        cx.notify();
                                    })),
                            ],
                        )),
                    )
                    .child(
                        ButtonGroup::new(
                            "story-bg-solid",
                            locale.text("实心按钮组", "Solid actions"),
                        )
                        .variant(ButtonGroupVariant::Solid)
                        .size(ButtonGroupSize::Sm)
                        .items([
                            ButtonGroupItem::new("prev", locale.text("上一项", "Previous"))
                                .icon(IconName::ChevronLeft)
                                .icon_only(true)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Previous".into();
                                    cx.notify();
                                })),
                            ButtonGroupItem::new("run", locale.text("运行", "Run")).on_select(
                                cx.listener(|this, _, _, cx| {
                                    this.last_action = "Run".into();
                                    cx.notify();
                                }),
                            ),
                            ButtonGroupItem::new("next", locale.text("下一项", "Next"))
                                .icon(IconName::ChevronRight)
                                .icon_only(true)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Next".into();
                                    cx.notify();
                                })),
                        ]),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(Spacing::S6)
                    .child(
                        ButtonGroup::new(
                            "story-bg-vertical",
                            locale.text("纵向操作", "Vertical actions"),
                        )
                        .orientation(ButtonGroupOrientation::Vertical)
                        .size(ButtonGroupSize::Sm)
                        .items([
                            ButtonGroupItem::new("zoom-in", locale.text("放大", "Zoom in"))
                                .icon(IconName::Plus)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Zoom in".into();
                                    cx.notify();
                                })),
                            ButtonGroupItem::new("reset", locale.text("重置 100%", "Reset 100%"))
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Reset 100%".into();
                                    cx.notify();
                                })),
                        ]),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!(
                                "{}: {}",
                                locale.text("最近触发", "Last triggered"),
                                self.last_action
                            )),
                    ),
            );

        ComponentDocPage::new(&BUTTON_GROUP_DOC, preview)
    }
}
