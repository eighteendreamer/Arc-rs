//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `floating-button-group`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    FloatingButtonGroup, FloatingButtonGroupAction, FloatingButtonGroupItem,
    FloatingButtonGroupOrientation, FloatingButtonGroupSize, FloatingButtonGroupVariant,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const FLOATING_BUTTON_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "floating-button-group",
    stage: "P3",
    registry_id: "floating-button-group",
    name: Bilingual::new("浮动按钮组 Floating button group", "Floating button group"),
    description: Bilingual::new(
        "将多个具有真实间距的轻柔按钮收纳于一枚静谧托盘中：悬停/聚焦时共享单枚高亮层沿 `spring.morph` 跨越间隙平滑变形，按压时原地微缩至 `0.965` 并加深，动态切换标签时通过 `reserve_labels` 锁定最宽槽位防止邻居抖动。",
        "Separate soft buttons in a quiet or raised tray with real gaps: one shared highlight morphs across buttons on `spring.morph`, settles to `0.965` on press, and locks slot width across `reserve_labels`.",
    ),
    preview_code: r#"FloatingButtonGroup::new("board-toolbar", "画板操作")
    .variant(FloatingButtonGroupVariant::Floating)
    .items([
        FloatingButtonGroupAction::new("comment", "评论").icon(IconName::MessageSquare).shortcut("C").into(),
        FloatingButtonGroupAction::new("present", "演示").icon(IconName::Play).pressed(true).into(),
        FloatingButtonGroupItem::separator(),
        FloatingButtonGroupAction::new("share", "分享链接")
            .icon(IconName::Share2)
            .reserve_labels(["已复制链接"])
            .into(),
    ])"#,
    when_to_use: &[
        Bilingual::new(
            "画布悬浮工具条、选区快捷浮动栏或页面顶部的轻量动作托盘（按钮之间保留 3–4px 呼吸间距）。",
            "Canvas floating toolbars, text-selection bars, or quiet action trays where buttons sit with 3–4px gaps.",
        ),
        Bilingual::new(
            "某个按钮点击后会切换文案（如“分享”->“已复制”）且决不允许挤压或推动相邻按钮时。",
            "Actions whose label swaps after click (`Share` -> `Copied`) without shifting neighboring buttons.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "需要紧凑合并边框且带尾部溢出下拉菜单的传统分段按钮组——应使用 Button group。",
            "Joined bordered segments with an attached overflow chevron menu — use Button group.",
        ),
        Bilingual::new(
            "需要在单枚主按钮与展开动作列表之间原地伸缩切换——应使用 Expanding button group。",
            "Collapsing a toolbar into a single trigger button that expands in place — use Expanding button group.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `FloatingButtonGroup::new(id, label)` 构建托盘，支持 `Muted`（低对比半透明托盘）与 `Floating`（抬升阴影浮层）两种变体、`Sm` / `Md` 尺寸、`Horizontal` / `Vertical` 方向以及 `FloatingButtonGroupItem::separator()` 分隔线。",
        "Construct with `FloatingButtonGroup::new(id, label)`. Configure `Muted` or `Floating` tray surface, `Sm` / `Md` size, `Horizontal` / `Vertical` orientation, and `FloatingButtonGroupItem::separator()` rules.",
    ),
    usage_code: r#"use arc_ui::{
    FloatingButtonGroup, FloatingButtonGroupAction, FloatingButtonGroupItem,
    FloatingButtonGroupVariant,
};

FloatingButtonGroup::new("canvas-tools", "Canvas actions")
    .variant(FloatingButtonGroupVariant::Floating)
    .items([
        FloatingButtonGroupAction::new("undo", "Undo").shortcut("⌘Z").into(),
        FloatingButtonGroupItem::separator(),
        FloatingButtonGroupAction::new("share", "Share")
            .reserve_labels(["Copied"])
            .into(),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "FloatingButtonGroup::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "组件唯一 ID 与工具栏无障碍名称（`Role::Toolbar`）。",
                "Stable element ID and accessible toolbar name (`Role::Toolbar`).",
            ),
        },
        ApiPropDoc {
            name: ".variant(FloatingButtonGroupVariant)",
            ty: "Muted | Floating",
            default: "Muted",
            description: Bilingual::new(
                "`Muted` 为安静半透明底托；`Floating` 使用抬升表面与浮动层阴影。",
                "`Muted` sits quietly on a page; `Floating` raises the tray with `--shadow-floating`.",
            ),
        },
        ApiPropDoc {
            name: ".size / .orientation / .icon_only",
            ty: "Sm|Md / Horizontal|Vertical / bool",
            default: "Md / Horizontal / false",
            description: Bilingual::new(
                "按钮高度（30px / 36px）、水平或垂直排列，以及整组仅显示图标开关。",
                "Item height (30px / 36px), horizontal/vertical layout, and group-wide icon-only mode.",
            ),
        },
        ApiPropDoc {
            name: "FloatingButtonGroupAction::pressed / reserve_labels",
            ty: "Option<bool> / Vec<SharedString>",
            default: "None / []",
            description: Bilingual::new(
                "`pressed(true)` 保持模式开启底色；`reserve_labels` 预留候选文案的最大宽度。",
                "`pressed(true)` keeps a quiet active tint; `reserve_labels` locks the slot to the widest label.",
            ),
        },
        ApiPropDoc {
            name: ".on_action(handler)",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "任意动作按钮被触发后回调其 `id`。",
                "Invoked with the action `id` after an item is selected.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "在托盘内各可用按钮之间移动焦点。",
                "Moves focus across enabled buttons in the tray.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "触发当前聚焦动作按钮并执行按压缩放反馈。",
                "Activates the focused action button with press scale feedback.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "外层托盘暴露 `Role::Toolbar` 与 `aria-label`；每个动作按钮暴露 `Role::Button`、`accessibility_label` 与 `selected`（对应 `aria-pressed`）状态。",
        "Tray exposes `Role::Toolbar` with `aria-label`; each action button exposes `Role::Button`, `accessibility_label`, and `selected` (`aria-pressed`).",
    )],
    motion: &[
        Bilingual::new(
            "共享高亮胶囊首次出现时从 `0.94 -> 1.0` 沿 `spring.snappy` 弹入，在按钮间切换时沿 `spring.morph` 跨越间隙平滑形变。",
            "Shared highlight scales from `0.94 -> 1.0` on `spring.snappy` when appearing and travels across gaps on `spring.morph`.",
        ),
        Bilingual::new(
            "按压期间高亮层原地缩至 `0.965` 并加深透明度（Light `7% -> 12%`、Dark `9% -> 15%`），开启 `reduced-motion` 时跳过位移与缩放。",
            "While pressed, the highlight settles to `0.965` with darker fill; reduced motion disables travel and scale.",
        ),
    ],
    responsive: &[Bilingual::new(
        "支持水平行与垂直侧边栏（`FloatingButtonGroupOrientation::Vertical`）两种方向；垂直模式下气泡提示默认朝右侧弹出避免遮挡相邻按钮。",
        "Supports horizontal rows and vertical rails; vertical toolbars default their shortcut tooltips to the right side.",
    )],
    performance: &[Bilingual::new(
        "单枚背景 Canvas 统一绘制移动高亮层，`reserve_labels` 预先计算固定槽位宽度，标签切换零重排。",
        "Single backdrop canvas paints the morphing highlight; `reserve_labels` pre-locks slot width for zero-reflow label swaps.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/floating-button-group/floating-button-group.tsx`；按压缩放系数与预留标签宽度均已覆盖单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/floating-button-group/floating-button-group.tsx`; press scale and reserved label width are unit-tested.",
    )],
};

pub struct FloatingButtonGroupStory {
    present_on: bool,
    copied: bool,
    pinned: bool,
    last_action: SharedString,
}

impl FloatingButtonGroupStory {
    pub fn new() -> Self {
        Self {
            present_on: true,
            copied: false,
            pinned: false,
            last_action: "present".into(),
        }
    }
}

impl Render for FloatingButtonGroupStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let present_on = self.present_on;
        let copied = self.copied;
        let pinned = self.pinned;

        let share_label = if copied {
            locale.text("已复制链接", "Copied link")
        } else {
            locale.text("分享", "Share")
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .min_h(px(240.0))
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S5)
                    .child(
                        FloatingButtonGroup::new(
                            "story-fbg-floating",
                            locale.text("画板悬浮工具栏", "Board floating toolbar"),
                        )
                        .variant(FloatingButtonGroupVariant::Floating)
                        .items([
                            FloatingButtonGroupAction::new(
                                "comment",
                                locale.text("评论", "Comment"),
                            )
                            .icon(IconName::MessageSquare)
                            .shortcut("C")
                            .into(),
                            FloatingButtonGroupAction::new(
                                "present",
                                locale.text("演示", "Present"),
                            )
                            .icon(IconName::Play)
                            .pressed(present_on)
                            .shortcut("⌘P")
                            .on_select(cx.listener(|this, _, _, cx| {
                                this.present_on = !this.present_on;
                                cx.notify();
                            }))
                            .into(),
                            FloatingButtonGroupItem::separator(),
                            FloatingButtonGroupAction::new("share", share_label)
                                .icon(if copied {
                                    IconName::Check
                                } else {
                                    IconName::Share2
                                })
                                .reserve_labels([
                                    locale.text("分享", "Share"),
                                    locale.text("已复制链接", "Copied link"),
                                ])
                                .shortcut("⌘L")
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.copied = !this.copied;
                                    cx.notify();
                                }))
                                .into(),
                        ])
                        .on_action(cx.listener(|this, id: &SharedString, _, cx| {
                            this.last_action = id.clone();
                            cx.notify();
                        })),
                    )
                    .child(
                        FloatingButtonGroup::new(
                            "story-fbg-muted-sm",
                            locale.text("静谧小号工具栏", "Muted small toolbar"),
                        )
                        .variant(FloatingButtonGroupVariant::Muted)
                        .size(FloatingButtonGroupSize::Sm)
                        .items([
                            FloatingButtonGroupAction::new("pin", locale.text("置顶", "Pin"))
                                .icon(IconName::Bookmark)
                                .pressed(pinned)
                                .on_select(cx.listener(|this, _, _, cx| {
                                    this.pinned = !this.pinned;
                                    cx.notify();
                                }))
                                .into(),
                            FloatingButtonGroupAction::new("copy", locale.text("复制", "Copy"))
                                .icon(IconName::Copy)
                                .into(),
                            FloatingButtonGroupAction::new(
                                "locked",
                                locale.text("已锁定", "Locked"),
                            )
                            .icon(IconName::Lock)
                            .disabled(true)
                            .into(),
                        ])
                        .on_action(cx.listener(|this, id: &SharedString, _, cx| {
                            this.last_action = id.clone();
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S5)
                    .child(
                        FloatingButtonGroup::new(
                            "story-fbg-vertical-icons",
                            locale.text("纵向图标栏", "Vertical icon rail"),
                        )
                        .variant(FloatingButtonGroupVariant::Floating)
                        .size(FloatingButtonGroupSize::Sm)
                        .orientation(FloatingButtonGroupOrientation::Vertical)
                        .icon_only(true)
                        .items([
                            FloatingButtonGroupAction::new(
                                "zoom-in",
                                locale.text("放大", "Zoom in"),
                            )
                            .icon(IconName::Plus)
                            .shortcut("⌘+")
                            .into(),
                            FloatingButtonGroupAction::new(
                                "zoom-out",
                                locale.text("缩小", "Zoom out"),
                            )
                            .icon(IconName::Minus)
                            .shortcut("⌘-")
                            .into(),
                            FloatingButtonGroupItem::separator(),
                            FloatingButtonGroupAction::new(
                                "settings",
                                locale.text("设置", "Settings"),
                            )
                            .icon(IconName::Settings)
                            .into(),
                        ])
                        .on_action(cx.listener(|this, id: &SharedString, _, cx| {
                            this.last_action = id.clone();
                            cx.notify();
                        })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S1)
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!(
                                "{}: {} · {}: {}",
                                locale.text("演示模式", "Present mode"),
                                if present_on { "ON" } else { "OFF" },
                                locale.text("最近触发", "Last action"),
                                self.last_action
                            ))
                            .child(locale.text(
                                "提示：点击「分享」切换为「已复制链接」时，按钮宽度因 reserve_labels 保持恒定。",
                                "Tip: Clicking Share toggles to Copied link without resizing the button thanks to reserve_labels.",
                            )),
                    ),
            );

        ComponentDocPage::new(&FLOATING_BUTTON_GROUP_DOC, preview)
    }
}
