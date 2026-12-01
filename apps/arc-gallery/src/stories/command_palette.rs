//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! P7 `command-palette` 双语文档与交互示例。

use arc_tokens::{
    ActiveArcLocale as _, ActiveArcTheme as _, CommandPaletteTokens, Spacing, Typography,
};
use arc_ui::{ArcDialog, Button, CommandItem, CommandPalette};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const COMMAND_DOC: ComponentDoc = ComponentDoc {
    id: "command-palette",
    stage: "P7",
    registry_id: "command-palette",
    name: Bilingual::new("命令面板 Command palette", "Command palette"),
    description: Bilingual::new(
        "点击按钮打开命令面板弹窗：支持多词加权搜索、分组、字符高亮和键盘导航；弹窗直接承载面板，不重复添加标题和边框。",
        "Open a command palette dialog from the button, with weighted search, groups, highlighted matches and keyboard navigation. The dialog directly hosts the palette without a duplicate header or border.",
    ),
    preview_code: r#"ArcDialog::new("command-dialog", "Command palette")
    .content_only(true)
    .max_width(CommandPaletteTokens::MAX_WIDTH)
    .trigger(Button::new("open-commands").label("Open command palette"))
    .open(self.open)
    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
        this.open = *open;
        cx.notify();
    }))
    .content(CommandPalette::new("workspace-commands")
        .items(commands)
        .auto_focus(true)
        .on_select(cx.listener(|this, item: &CommandItem, _, cx| {
            this.selected = Some(item.label.clone());
            this.open = false;
            cx.notify();
        }))
        .on_close({
            let view = cx.entity().downgrade();
            move |_, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.open = false;
                    cx.notify();
                });
            }
        }))"#,
    when_to_use: &[
        Bilingual::new(
            "桌面应用的全局操作入口、工作区跳转与设置搜索。",
            "Global desktop actions, workspace navigation, and settings search.",
        ),
        Bilingual::new(
            "操作需要按组展示，并支持鼠标与键盘统一选择时。",
            "Grouped actions that should be equally usable with the pointer and keyboard.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "输入远程数据或普通表单值时，改用 SearchField 或 Combobox。",
            "Use SearchField or Combobox for remote data lookup or ordinary form values.",
        ),
        Bilingual::new(
            "本组件不是 Dialog，不自行添加遮罩、焦点陷阱或业务路由。",
            "This is not a Dialog: it does not add a backdrop, focus trap, or business routing.",
        ),
    ],
    usage_intro: Bilingual::new(
        "每项使用稳定且唯一的 id。description、group、keywords、icon、shortcut 均可选；选择回调获得完整条目，随后清空查询并保留输入焦点。",
        "Give each item a stable unique id. description, group, keywords, icon, and shortcut are optional. Selection emits the complete item, clears the query, and retains input focus.",
    ),
    usage_code: r#"use arc_ui::{CommandItem, CommandPalette};

let commands = [
    CommandItem::new("open", "Open project")
        .group("Workspace")
        .description("Browse projects")
        .keywords(["launch", "workspace"])
        .shortcut("Ctrl+O"),
    CommandItem::new("settings", "Settings").group("Application"),
];
CommandPalette::new("commands").items(commands).auto_focus(false)"#,
    api_props: &[
        ApiPropDoc {
            name: "items",
            ty: "Vec<CommandItem>",
            default: "[]",
            description: Bilingual::new(
                "稳定 id、名称与可选描述/分组/关键词/图标/快捷键。",
                "Stable ids, labels, and optional descriptions/groups/keywords/icons/shortcuts.",
            ),
        },
        ApiPropDoc {
            name: "placeholder",
            ty: "SharedString",
            default: "Search commands",
            description: Bilingual::new("搜索输入占位。", "Search input placeholder."),
        },
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "Command palette",
            description: Bilingual::new(
                "面板和搜索输入的可访问名称。",
                "Accessible name of the palette and search input.",
            ),
        },
        ApiPropDoc {
            name: "auto_focus",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "首次挂载时聚焦，不在每次重绘时抢夺焦点。",
                "Focus on initial mount, without stealing focus on every render.",
            ),
        },
        ApiPropDoc {
            name: "on_select",
            ty: "Fn(&CommandItem, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "选择命令；组件不直接执行命令字符串。",
                "Select a command; the component never executes command strings itself.",
            ),
        },
        ApiPropDoc {
            name: "on_close",
            ty: "Fn(&mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "空查询时 Escape 或关闭按钮触发；由外部决定是否卸载面板。",
                "Called by Escape with an empty query or the close button; the owner decides whether to unmount.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Ctrl+K / Cmd+K",
            action: Bilingual::new(
                "聚焦当前窗口内已挂载面板的搜索输入。",
                "Focus the mounted palette in its own window.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "按视觉顺序移动，到边界停止，不循环。",
                "Move in visual order; stop at the edges without wrapping.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "定位首项或末项，并滚动到可见区域。",
                "Move to the first or last item and scroll it into view.",
            ),
        },
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new(
                "选择当前项；首项默认激活。",
                "Select the active item; the first result is active by default.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "有查询先清空；空查询调用 on_close。",
                "Clear a nonempty query first; otherwise invoke on_close.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "搜索输入为 ComboBox，结果为 ListBox，条目为 ListBoxOption，并报告 selected、位置与集合大小。",
            "ComboBox input, ListBox results, and ListBoxOption entries expose selected state, position, and set size.",
        ),
        Bilingual::new(
            "激活条目使用 GPUI 原生 active descendant；分组有可访问名称，Status 区域报告搜索结果数量。",
            "The active option uses GPUI's native active descendant; groups are named and a Status region reports result counts.",
        ),
        Bilingual::new(
            "减弱动画时位置、缩放和高度立即切换；读屏的真实播报仍需在桌面辅助技术中验收。",
            "Reduced motion snaps position, scale, and height. Actual announcements still require desktop assistive-technology verification.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "结果高度与短距离重排走 spring.smooth；共享激活背景走 spring.snappy，首次定位不滑行。",
            "Result height and short reorders use spring.smooth; the shared highlight uses spring.snappy and snaps on first appearance.",
        ),
        Bilingual::new(
            "结果/空状态使用 wait 退场序列；整组或单行按稳定 id 在实际旧位置淡出，保留标题、描述、高亮及快捷键，不再参与选择；快速恢复查询从当前透明度反转。超过 6 行的重排立即退出。面板以顶部居中从 0.98 缩放至 1（P0 盒模型/字号插值，非原生子树变换）；模糊按 BlurFallback 降级。像素/曲线误差仍未验收。",
            "Results and empty states use wait exits. Whole groups and individual rows fade at their measured old positions with stable ids, preserving headings, descriptions, highlights and shortcuts without remaining selectable; restoring a query reverses opacity. Reorders beyond six rows snap exits. The panel scales from 0.98 to 1 around top-center using the P0 box/font-size fallback, not a native subtree transform. Blur uses BlurFallback; pixel/curve error is not yet accepted.",
        ),
    ],
    responsive: &[Bilingual::new(
        "使用 36px 紧凑行高；结果区最高 342px。小于 480px 隐藏快捷键，长文案截断。",
        "Compact 36px rows; results cap at 342px. Shortcuts hide below 480px and long copy truncates.",
    )],
    performance: &[Bilingual::new(
        "多词查询要求所有词命中，稳定排序后按组重排；不使用网络或新增依赖。120Hz 连续交互性能未实测。",
        "Every query word must match; stable ranking is regrouped in visual order. No network or new dependency. Sustained 120Hz interaction has not been measured.",
    )],
    ai_notes: &[
        Bilingual::new(
            "本轮仅移植 P7 第 1 项。icon 使用 GPUI IconName；与上游任意 ReactNode 图标槽存在 API 差异。",
            "This iteration ports only P7 item 1. icon uses GPUI IconName rather than upstream's arbitrary ReactNode slot.",
        ),
        Bilingual::new(
            "此组件从 v0.2.0 提供；安装 arc-gpui@0.2.0 或 arc-ui@0.2.0。像素、曲线与真实读屏验收边界仍按上文说明。",
            "Available since v0.2.0 via arc-gpui@0.2.0 or arc-ui@0.2.0. Pixel, curve and screen-reader acceptance limitations still apply.",
        ),
    ],
};

pub struct CommandPaletteStory {
    selected: Option<SharedString>,
    open: bool,
}

impl CommandPaletteStory {
    pub fn new() -> Self {
        Self {
            selected: None,
            open: false,
        }
    }
}

impl Render for CommandPaletteStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let colors = cx.arc_theme().colors;
        let commands = [
            CommandItem::new("open", "Open project")
                .group("Workspace")
                .description(locale.text("浏览工作区", "Browse workspace"))
                .keywords(["launch", "打开", "项目"])
                .shortcut("Ctrl+O"),
            CommandItem::new("duplicate", "Duplicate project")
                .group("Workspace")
                .keywords(["copy", "复制"])
                .shortcut("Shift+D"),
            CommandItem::new("share", "Share project")
                .group("Workspace")
                .keywords(["invite", "分享"])
                .shortcut("Ctrl+Shift+S"),
            CommandItem::new("settings", "Project settings")
                .group("Application")
                .description(locale.text("修改项目偏好", "Configure preferences"))
                .keywords(["configure", "设置"]),
            CommandItem::new("theme", "Change theme")
                .group("Application")
                .keywords(["dark", "light", "主题"]),
            CommandItem::new("docs", "Documentation")
                .group("Help")
                .keywords(["reference", "指南", "文档"]),
            CommandItem::new("shortcuts", "Keyboard shortcuts")
                .group("Help")
                .shortcut("Ctrl+/"),
        ];
        let palette = CommandPalette::new("story-command-palette")
            .items(commands)
            .label(locale.text("命令面板", "Command palette"))
            .placeholder(locale.text(
                "搜索命令，例如 dup pr、设置…",
                "Search commands, e.g. dup pr…",
            ))
            .auto_focus(true)
            .on_select(cx.listener(|this, item: &CommandItem, _, cx| {
                this.selected = Some(item.label.clone());
                this.open = false;
                cx.notify();
            }))
            .on_close({
                let view = cx.entity().downgrade();
                move |_, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.open = false;
                        cx.notify();
                    });
                }
            });
        let trigger = Button::new("open-command-palette")
            .label(locale.text("打开命令面板", "Open command palette"));
        let preview = div().w_full().flex().flex_col().gap(Spacing::S4).child(
            ArcDialog::new(
                "command-palette-dialog",
                locale.text("命令面板", "Command palette"),
            )
            .content_only(true)
            .max_width(CommandPaletteTokens::MAX_WIDTH)
            .trigger(trigger)
            .content(palette)
            .open(self.open)
            .on_open_change({
                let view = cx.entity().downgrade();
                move |open, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.open = *open;
                        cx.notify();
                    });
                }
            }),
        );
        let preview = if let Some(selected) = &self.selected {
            preview.child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_secondary)
                    .child(format!(
                        "{}: {}",
                        locale.text("已选择", "Selected"),
                        selected
                    )),
            )
        } else {
            preview
        };
        ComponentDocPage::new(&COMMAND_DOC, preview).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{ElementId, Role, TestAppContext, test::TestWindowExt as _};

    fn child_id(parent: &str, name: &str) -> ElementId {
        ElementId::NamedChild(
            ElementId::from(parent.to_owned()).into(),
            name.to_owned().into(),
        )
    }

    #[gpui_kit::test]
    fn command_palette_dialog_close_button_and_backdrop_keep_exit_animation(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::EnUs, cx);
            install_arc_theme(ThemeMode::Dark, Accent::Violet, cx);
            set_reduced_motion(ReducedMotionChoice::Allow, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| CommandPaletteStory::new());
        for outside in [false, true] {
            cx.update(|w, cx| {
                w.render_frame(cx);
                w.click("open-command-palette", cx);
                w.render_frame(cx);
                w.simulate_next_frame(cx);
                w.render_frame(cx);
            });
            cx.executor().advance_clock(Duration::from_millis(700));
            cx.update(|w, cx| {
                w.render_frame(cx);
                if outside {
                    use gpui_kit::test::TestEventExt as _;
                    let position = gpui_kit::point(gpui_kit::px(2.0), gpui_kit::px(2.0));
                    w.pointer_down(position, gpui_kit::MouseButton::Left, cx);
                    w.pointer_up(position, gpui_kit::MouseButton::Left, cx);
                } else {
                    w.click(child_id("story-command-palette", "close"), cx);
                }
                assert!(!view.read(cx).open);
                w.render_frame(cx);
                assert!(
                    w.try_find("story-command-palette").is_some(),
                    "退场期间保留面板"
                );
            });
            cx.executor().advance_clock(Duration::from_millis(400));
            cx.update(|w, cx| {
                w.render_frame(cx);
                assert!(w.try_find("story-command-palette").is_none());
            });
        }
    }

    #[gpui_kit::test]
    fn command_palette_dialog_opens_searches_closes_and_reopens(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::EnUs, cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| CommandPaletteStory::new());
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
            cx.update(|w, cx| {
                install_arc_theme(mode, Accent::Violet, cx);
                w.render_frame(cx);
                assert!(!view.read(cx).open);
                assert!(w.try_find("story-command-palette").is_none());
                w.click("open-command-palette", cx);
                w.render_frame(cx);
                w.simulate_next_frame(cx);
                w.render_frame(cx);
                assert!(view.read(cx).open);
                assert_eq!(
                    w.find(child_id("command-palette-dialog", "content")).role(),
                    Some(Role::Dialog)
                );
                // 弹窗只承载面板，不增加另一层标题和关闭按钮。
                assert!(
                    w.try_find(child_id("command-palette-dialog", "close"))
                        .is_none()
                );
                assert!(w.try_find("story-command-palette").is_some());
                // 连续重绘后直接输入仍有效，不依赖 Ctrl+K 抢回焦点。
                w.render_frame(cx);
                w.input("dup", cx);
                w.render_frame(cx);
                assert!(
                    w.try_find(child_id("story-command-palette", "item-duplicate"))
                        .is_some()
                );
                assert!(
                    w.try_find(child_id("story-command-palette", "item-open"))
                        .is_none()
                );
                w.press("escape", cx);
                w.render_frame(cx);
                assert!(view.read(cx).open, "第一次 Esc 只清空查询");
                assert!(
                    w.try_find(child_id("story-command-palette", "item-open"))
                        .is_some()
                );
                w.press("escape", cx);
                assert!(!view.read(cx).open, "第二次 Esc 关闭弹窗");
                w.render_frame(cx);
            });
            cx.executor().advance_clock(Duration::from_millis(400));
            cx.update(|w, cx| {
                w.render_frame(cx);
                assert!(w.try_find("story-command-palette").is_none());
                w.click("open-command-palette", cx);
                w.render_frame(cx);
                w.simulate_next_frame(cx);
                w.render_frame(cx);
                w.input("settings", cx);
                w.render_frame(cx);
                w.press("enter", cx);
                assert_eq!(view.read(cx).selected.as_deref(), Some("Project settings"));
                assert!(!view.read(cx).open);
                w.render_frame(cx);
            });
            cx.executor().advance_clock(Duration::from_millis(400));
            cx.update(|w, cx| w.render_frame(cx));
        }
    }
}
