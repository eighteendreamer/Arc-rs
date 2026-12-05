//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `context-menu`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ContextMenu, ContextMenuItem};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{
    ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc, PreviewConfig,
};

const CONTEXT_MENU_DOC: ComponentDoc = ComponentDoc {
    id: "context-menu",
    stage: "P3",
    registry_id: "context-menu",
    name: Bilingual::new("上下文菜单 Context menu", "Context menu"),
    description: Bilingual::new(
        "在目标区域上右键（或左键点击）时于指针处弹出操作菜单：自动保持距窗口边缘 8px 内，行高 34px，支持勾选标记、禁用与危险色调，指针滑行高亮与键盘瞬跳一致。",
        "Opens a pointer-anchored action menu on right-click (or left-click): clamped 8px inside the viewport with 34px rows, checkmark indicators, disabled & destructive states, and a gliding/instant highlight pill.",
    ),
    preview_code: r#"ContextMenu::new("card-context")
    .label("项目操作")
    .items([
        ContextMenuItem::new("pin", "置顶到工作区").checked(true),
        ContextMenuItem::new("copy", "复制链接").icon(IconName::Copy),
        ContextMenuItem::new("delete", "删除项目")
            .icon(IconName::Trash)
            .destructive(true),
    ])
    .child(target_surface)"#,
    when_to_use: &[Bilingual::new(
        "卡片、画布、表格行或文件列表等需要在鼠标所在位置直接弹出次级命令的区域。",
        "Cards, canvases, table rows, or file items where secondary commands should appear right at the pointer.",
    )],
    when_not_to_use: &[Bilingual::new(
        "主操作或移动端唯一入口——必须同时提供可见按钮或 DropdownMenu。",
        "Primary actions or touch-only surfaces — always pair with a visible button or DropdownMenu.",
    )],
    usage_intro: Bilingual::new(
        "用 `ContextMenu::new(id)` 包裹任意子元素并配置 `.items([...])`。右键点击在指针坐标打开；关闭状态下左键点击在目标左下角 `(left + 12, bottom + 8)` 打开；打开状态下左键点击外部直接关闭。",
        "Wrap any target element in `ContextMenu::new(id)` and pass `.items([...])`. Right-clicking opens at the pointer; left-clicking while closed opens at `(left + 12, bottom + 8)`; clicking outside dismisses.",
    ),
    usage_code: r#"use arc_ui::{ContextMenu, ContextMenuItem};

ContextMenu::new("layer-ctx")
    .label("图层菜单")
    .items([
        ContextMenuItem::new("grid", "显示网格").checked(show_grid),
        ContextMenuItem::new("dup", "复制图层"),
        ContextMenuItem::new("lock", "锁定（禁用）").disabled(true),
        ContextMenuItem::new("remove", "移除图层").destructive(true),
    ])
    .child(canvas_area)"#,
    api_props: &[
        ApiPropDoc {
            name: "ContextMenu::new(id)",
            ty: "impl Into<ElementId>",
            default: "—",
            description: Bilingual::new("创建上下文菜单容器。", "Creates a context menu wrapper."),
        },
        ApiPropDoc {
            name: ".label(SharedString) / .child(IntoElement)",
            ty: "SharedString / impl IntoElement",
            default: "\"Context menu\"",
            description: Bilingual::new(
                "无障碍标签与被包裹的触发区域。",
                "Accessible label and the wrapped target surface.",
            ),
        },
        ApiPropDoc {
            name: "ContextMenuItem::new(id, label)",
            ty: ".icon / .checked / .disabled / .destructive / .on_select",
            default: "false",
            description: Bilingual::new(
                "菜单行：未传 `icon` 时，`checked(true)` 绘制矢量对勾，否则绘制三点占位符。",
                "Menu row: when `icon` is omitted, `checked(true)` draws a checkmark and `false` draws a three-dot mark.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp / Home / End",
            action: Bilingual::new(
                "在可用条目间循环或跳转首尾（跳过 disabled，高亮零延迟跳变）。",
                "Moves across enabled rows or jumps to first/last (skipping disabled rows).",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "执行当前高亮条目并关闭菜单。",
                "Triggers the highlighted row and closes the menu.",
            ),
        },
        KeyBindingDoc {
            key: "Esc",
            action: Bilingual::new("关闭上下文菜单。", "Closes the context menu."),
        },
    ],
    accessibility: &[Bilingual::new(
        "触发区标记 `aria_label`；弹出层为 `Role::Menu`，各行为 `Role::MenuItem`。",
        "Target carries `aria_label`; the popup is `Role::Menu` and rows are `Role::MenuItem`.",
    )],
    motion: &[Bilingual::new(
        "面板 `ArcPresence`（160ms `ease.enter` 进入 / 120ms `ease.standard` 退出）；条目按 `min(i, 4) * 35ms` 错层上浮 2px；高亮胶囊在鼠标移动时以 `spring.snappy` 滑行（含 70ms 行间宽限期），键盘移动时瞬时到位；按压行以 5% 前景色着色反馈而不缩放。",
        "Panel uses `ArcPresence` (160ms `ease.enter` in / 120ms `ease.standard` out); rows stagger by `min(i, 4) * 35ms` with a 2px rise; highlight pill glides on `spring.snappy` with a 70ms row-gap grace or jumps on keyboard; active press tints 5% foreground without scaling.",
    )],
    responsive: &[Bilingual::new(
        "菜单最小宽 13rem（208px）、最大高 300px，通过 `clamp_to_viewport` 始终保持在窗口内侧 8px。",
        "Menu is at least 13rem (208px) wide and at most 300px tall, clamped 8px inside the viewport.",
    )],
    performance: &[Bilingual::new(
        "关闭后卸载浮层子树；仅在过渡与错层未完成时请求动画帧。",
        "Unmounts when closed; requests animation frames only while presence, row stagger, or spring glide is active.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/context-menu/context-menu.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/context-menu/context-menu.tsx` & `.module.css`.",
    )],
};

pub struct ContextMenuStory {
    pinned: bool,
    last_event: SharedString,
}

impl ContextMenuStory {
    pub fn new() -> Self {
        Self {
            pinned: true,
            last_event: "右键（或点击）下方画布卡片".into(),
        }
    }
}

impl Render for ContextMenuStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let pinned = self.pinned;

        let target_card = div()
            .w_full()
            .h(px(160.0))
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_muted)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(Spacing::S2)
            .cursor_pointer()
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_medium()
                    .text_color(colors.foreground)
                    .child(locale.text(
                        "在此区域任意位置点击右键（或左键）打开上下文菜单",
                        "Right-click (or left-click) anywhere in this zone",
                    )),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{}: {} · {}",
                        locale.text("置顶状态", "Pinned"),
                        if pinned {
                            locale.text("已勾选", "checked")
                        } else {
                            locale.text("未勾选", "unchecked")
                        },
                        self.last_event
                    )),
            );

        let preview = ContextMenu::new("story-context-menu-zone")
            .label(locale.text("画布上下文菜单", "Canvas context menu"))
            .items([
                ContextMenuItem::new("pin", locale.text("置顶到侧栏", "Pin to sidebar"))
                    .checked(pinned)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.pinned = !this.pinned;
                        this.last_event = "Toggled pin".into();
                        cx.notify();
                    })),
                ContextMenuItem::new("copy", locale.text("复制链接", "Copy link"))
                    .icon(IconName::Copy)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.last_event = "Copy link".into();
                        cx.notify();
                    })),
                ContextMenuItem::new(
                    "export",
                    locale.text("导出快照（禁用）", "Export snapshot (disabled)"),
                )
                .icon(IconName::Download)
                .disabled(true),
                ContextMenuItem::new("delete", locale.text("删除项目", "Delete project"))
                    .icon(IconName::Trash)
                    .destructive(true)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.last_event = "Delete project".into();
                        cx.notify();
                    })),
            ])
            .child(target_card);

        ComponentDocPage::new(&CONTEXT_MENU_DOC, preview).preview_frame(PreviewConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{
        ElementId, MouseButton, TestAppContext, point, size,
        test::{TestEventExt as _, TestWindowExt as _},
    };

    fn child(name: &'static str) -> ElementId {
        ElementId::NamedChild(
            ElementId::from("story-context-menu-zone").into(),
            name.into(),
        )
    }

    #[gpui_kit::test]
    fn fixed_preview_menu_escapes_clip_and_keeps_interactions(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| ContextMenuStory::new());
        for width in [900.0, 420.0] {
            cx.simulate_resize(size(px(width), px(1000.0)));
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
                cx.update(|w, cx| {
                    install_arc_theme(mode, Accent::Neutral, cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    let frame = w.find("doc-preview-frame-context-menu").bounds();
                    assert_eq!(frame.size.height, px(360.0));
                    assert!(frame.size.width <= px(width));
                    // 左键菜单锚定目标底部；最后一行越过预览边缘，验证真实命中而非只查布局。
                    w.click(child("target"), cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    let delete = w.find(child("item-delete")).bounds();
                    assert!(delete.center().y > frame.bottom());
                    assert!(delete.right() <= px(width));
                    let last_event = view.read(cx).last_event.clone();
                    w.click(child("item-export"), cx);
                    w.render_frame(cx);
                    assert!(w.try_find(child("menu")).is_some());
                    assert_eq!(view.read(cx).last_event, last_event);
                    w.click(child("item-delete"), cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    assert_eq!(view.read(cx).last_event.as_ref(), "Delete project");
                    assert!(w.try_find(child("menu")).is_none());
                    assert_eq!(w.find("doc-preview-frame-context-menu").bounds(), frame);
                    w.click(child("target"), cx);
                    w.render_frame(cx);
                    w.press("escape", cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    assert!(w.try_find(child("menu")).is_none());
                    let target = w.find(child("target")).bounds();
                    let pos = target.center();
                    w.pointer_down(pos, MouseButton::Right, cx);
                    w.pointer_up(pos, MouseButton::Right, cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    let pinned = view.read(cx).pinned;
                    w.click(child("item-pin"), cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    assert_eq!(view.read(cx).pinned, !pinned);
                    w.click(child("target"), cx);
                    w.render_frame(cx);
                    let outside = point(frame.right() - px(5.0), frame.top() + px(5.0));
                    w.pointer_down(outside, MouseButton::Left, cx);
                    w.pointer_up(outside, MouseButton::Left, cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    assert!(w.try_find(child("menu")).is_none());
                });
            }
        }
    }
}
