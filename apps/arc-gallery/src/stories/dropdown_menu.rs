//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `dropdown-menu`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, DropdownItem, DropdownMenu};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DROPDOWN_MENU_DOC: ComponentDoc = ComponentDoc {
    id: "dropdown-menu",
    stage: "P3",
    registry_id: "dropdown-menu",
    name: Bilingual::new("下拉菜单 Dropdown menu", "Dropdown menu"),
    description: Bilingual::new(
        "从按钮触发器展开动作菜单：触发器文案变更时宽度以 spring.morph 变形，尖角 180° 翻转；单枚高亮胶囊在鼠标悬停时以 snappy 弹簧滑行，在键盘导航时瞬时跳变。",
        "Action menu anchored to a button trigger: label changes morph the trigger width on spring.morph, the chevron rotates 180°, and one highlight pill glides under the pointer on spring.snappy or jumps instantly for the keyboard.",
    ),
    preview_code: r#"DropdownMenu::new("doc-actions", "文档操作")
    .items([
        DropdownItem::new("重命名").on_select(|_, _, _| {}),
        DropdownItem::new("创建副本"),
        DropdownItem::new("归档").disabled(true),
        DropdownItem::new("删除文档")
            .separator_before(true)
            .destructive(true),
    ])"#,
    when_to_use: &[Bilingual::new(
        "将一组相关命令收纳在单个按钮下（含分隔线、禁用项与危险操作）。",
        "Group related commands behind one button, including separators, disabled items, and destructive actions.",
    )],
    when_not_to_use: &[Bilingual::new(
        "从集合里选一个值作为表单输入——使用 Select；自由组合开关或表单——使用 Popover。",
        "Picking a form value from a list — use Select; arbitrary interactive controls — use Popover.",
    )],
    usage_intro: Bilingual::new(
        "构造 `DropdownMenu::new(id, label)` 并传入 `DropdownItem` 列表。每个条目支持 `.icon(...)`、`.disabled(true)`、`.destructive(true)`、`.separator_before(true)` 与 `.on_select(...)`。",
        "Build `DropdownMenu::new(id, label)` with a list of `DropdownItem`s. Each item supports `.icon(...)`, `.disabled(true)`, `.destructive(true)`, `.separator_before(true)`, and `.on_select(...)`.",
    ),
    usage_code: r#"use arc_ui::{DropdownItem, DropdownMenu};

DropdownMenu::new("branch-menu", current_label).items([
    DropdownItem::new("新建分支").on_select(cx.listener(|this, _, _, cx| { /* ... */ })),
    DropdownItem::new("保护规则").disabled(true),
    DropdownItem::new("删除分支")
        .separator_before(true)
        .destructive(true),
])"#,
    api_props: &[
        ApiPropDoc {
            name: "DropdownMenu::new(id, label)",
            ty: "(impl Into<ElementId>, impl Into<SharedString>)",
            default: "—",
            description: Bilingual::new(
                "菜单实例 id 与触发器按钮文案（文案变化时触发宽度弹簧与上下淡入切换）。",
                "Instance id and trigger label (changing the label springs the trigger width and rises the new text in).",
            ),
        },
        ApiPropDoc {
            name: ".icon(IconName) / .items(iter)",
            ty: "IconName / IntoIterator<Item = DropdownItem>",
            default: "None / []",
            description: Bilingual::new(
                "触发器前置图标与菜单条目列表。",
                "Optional leading trigger icon and the list of menu items.",
            ),
        },
        ApiPropDoc {
            name: "DropdownItem::new(label)",
            ty: ".icon / .disabled / .destructive / .separator_before / .on_select",
            default: "false",
            description: Bilingual::new(
                "单项配置：`destructive` 将文字与高亮底色切为 danger（8% 混色）；`separator_before` 在上方插入 1px 分隔线。",
                "Item builder: `destructive` switches text and highlight to danger (8% mix); `separator_before` inserts a 1px divider above.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "在可用条目间循环移动高亮（跳过 disabled，高亮胶囊零延迟跳变）。",
                "Loops through enabled items (skipping disabled ones; the highlight pill jumps with zero duration).",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "触发当前高亮条目并关闭菜单。",
                "Activates the highlighted item and closes the menu.",
            ),
        },
        KeyBindingDoc {
            key: "Esc",
            action: Bilingual::new("关闭菜单。", "Dismisses the menu."),
        },
    ],
    accessibility: &[Bilingual::new(
        "触发器为 `Role::Button` 并同步 `selected(open)`；浮层为 `Role::Menu`，各条目为 `Role::MenuItem`。",
        "Trigger exposes `Role::Button` with `selected(open)`; the float is `Role::Menu` and each row is `Role::MenuItem`.",
    )],
    motion: &[Bilingual::new(
        "触发器按压仅改色不缩放（保证菜单锚定矩形静止）；文案宽度走 `spring.morph`；尖角旋转 `0° -> 180°` 走 `spring.snappy`；面板 `ArcPresence`（160ms 进入 / 130ms 退场，-5px 位移）；条目按 `min(i, 4) * 35ms` 错层入场；鼠标高亮胶囊以 `spring.snappy` 滑行并在跨过分隔线时保留 70ms 宽限期。",
        "Trigger press stays in colour so its anchor rect never shifts; label width uses `spring.morph`; chevron rotates `0° -> 180°` on `spring.snappy`; panel uses `ArcPresence` (160ms enter / 130ms exit, -5px offset); items stagger by `min(i, 4) * 35ms`; pointer highlight glides on `spring.snappy` with a 70ms separator grace window.",
    )],
    responsive: &[Bilingual::new(
        "菜单最小宽度 12rem（192px），右对齐锚定在触发器下方 6px。",
        "Menu has a 12rem (192px) minimum width, end-aligned 6px below the trigger.",
    )],
    performance: &[Bilingual::new(
        "关闭且退场完成后完全卸载菜单子树；仅在开合过渡、错层入场或弹簧滑行未收敛时请求动画帧。",
        "Menu subtree unmounts once exit finishes; animation frames are requested only while presence, item stagger, or the highlight spring is active.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/dropdown-menu/dropdown-menu.tsx` 与 `.module.css`。完整还原指针滑行 vs 键盘瞬跳的双模高亮胶囊与 70ms 分隔线宽限窗口。",
        "Upstream: `Arc源码/arc-library/registry/components/dropdown-menu/dropdown-menu.tsx` & `.module.css`. Preserves the dual-mode highlight pill (pointer spring glide with 70ms separator grace vs instant keyboard jump).",
    )],
};

pub struct DropdownMenuStory {
    last_action: SharedString,
    label_idx: usize,
}

impl DropdownMenuStory {
    pub fn new() -> Self {
        Self {
            last_action: "尚未选择".into(),
            label_idx: 0,
        }
    }
}

impl Render for DropdownMenuStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let trigger_labels = [
            locale.text("操作", "Actions"),
            locale.text("工作区菜单", "Workspace menu"),
            locale.text("导出与共享选项", "Export & share options"),
        ];
        let current_label = trigger_labels[self.label_idx % trigger_labels.len()];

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
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                Button::new("story-dropdown-cycle-label")
                                    .label(locale.text(
                                        "切换触发器文案（观察宽度弹簧）",
                                        "Cycle trigger label",
                                    ))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.label_idx = (this.label_idx + 1) % 3;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        DropdownMenu::new("story-dropdown-main", current_label).items([
                            DropdownItem::new(locale.text("编辑详情", "Edit details")).on_select(
                                cx.listener(|this, _, _, cx| {
                                    this.last_action = "Edit details".into();
                                    cx.notify();
                                }),
                            ),
                            DropdownItem::new(locale.text("创建副本", "Duplicate")).on_select(
                                cx.listener(|this, _, _, cx| {
                                    this.last_action = "Duplicate".into();
                                    cx.notify();
                                }),
                            ),
                            DropdownItem::new(locale.text("复制链接", "Copy link")).on_select(
                                cx.listener(|this, _, _, cx| {
                                    this.last_action = "Copy link".into();
                                    cx.notify();
                                }),
                            ),
                            DropdownItem::new(
                                locale.text("归档项目（禁用）", "Archive (disabled)"),
                            )
                            .disabled(true),
                            DropdownItem::new(locale.text("删除项目", "Delete project"))
                                .separator_before(true)
                                .destructive(true)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.last_action = "Delete project".into();
                                    cx.notify();
                                })),
                        ]),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_secondary)
                    .child(format!(
                        "{}: {}",
                        locale.text("最近触发", "Last selected"),
                        self.last_action
                    )),
            )
            .child(div().h(px(230.0)));

        ComponentDocPage::new(&DROPDOWN_MENU_DOC, preview)
    }
}
