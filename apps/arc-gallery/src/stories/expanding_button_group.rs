//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `expanding-button-group`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ExpandingButtonGroup, ExpandingButtonGroupItem, ExpandingButtonGroupSize,
    ExpandingButtonGroupTone,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const EXPANDING_BUTTON_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "expanding-button-group",
    stage: "P3",
    registry_id: "expanding-button-group",
    name: Bilingual::new(
        "可展开按钮组 Expanding button group",
        "Expanding button group",
    ),
    description: Bilingual::new(
        "紧凑胶囊图标工具栏：始终保持一枚动作展开标签，指针悬停或键盘聚焦另一枚时沿 `spring.morph` 展开其宽度并推开相邻项；点击带有 `done_label` 的动作时原地手绘绿色对勾并切换过去式确认词。",
        "Compact pill of icon buttons where one action always shows its label, hovered/focused items expand on `spring.morph` while neighbors slide aside, and actions confirm in place with a drawn checkmark.",
    ),
    preview_code: r#"ExpandingButtonGroup::new("message-actions", "消息操作")
    .default_expanded("reply")
    .items([
        ExpandingButtonGroupItem::new("reply", "回复", IconName::MessageSquare),
        ExpandingButtonGroupItem::new("archive", "归档", IconName::Archive)
            .done_label("已归档"),
        ExpandingButtonGroupItem::new("bookmark", "收藏", IconName::Bookmark)
            .done_label("已收藏"),
        ExpandingButtonGroupItem::new("delete", "删除", IconName::Trash)
            .tone(ExpandingButtonGroupTone::Danger),
    ])"#,
    when_to_use: &[
        Bilingual::new(
            "邮件、评论卡片或消息列表右上角的紧凑快捷栏（既要节省横向空间，又要让用户在悬停时看清每个图标的确切含义）。",
            "Compact action pills on message cards, emails, or list rows where space is tight but every icon needs an inline label on hover.",
        ),
        Bilingual::new(
            "归档、收藏、复制等瞬时动作需要原地完成态确认（手绘对勾 + 过去式文案保持 `1400ms`）而无需额外弹出 Toast 时。",
            "Actions like Archive, Bookmark, or Copy that benefit from an inline 1400ms drawn-check confirmation without spawning a separate toast.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "所有按钮文案需要同时常驻显示以便快速扫读——应使用 Button group 或 Floating button group。",
            "When all button labels must remain simultaneously visible for scanning — use Button group or Floating button group.",
        ),
        Bilingual::new(
            "超过 5–6 个操作项的复杂工具栏——频繁的横向手风琴伸缩会造成较大位移，应改用固定图标栏 + Tooltip。",
            "Toolbars with more than 5–6 items where horizontal accordion expansion would cause excessive travel.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `ExpandingButtonGroup::new(id, label)` 创建胶囊组，使用 `.default_expanded(id)` 指定静息时默认展开的主操作；为单项配置 `.done_label(...)` 开启原地对勾确认，或配置 `.tone(ExpandingButtonGroupTone::Danger)` 标记危险操作。",
        "Create with `ExpandingButtonGroup::new(id, label)`. Use `.default_expanded(id)` for the resting expanded action, `.done_label(...)` for inline check confirmation, and `.tone(ExpandingButtonGroupTone::Danger)` for destructive actions.",
    ),
    usage_code: r#"use arc_ui::{
    ExpandingButtonGroup, ExpandingButtonGroupItem, ExpandingButtonGroupTone,
};
use gpui_kit::assets::IconName;

ExpandingButtonGroup::new("mail-pill", "Mail actions")
    .default_expanded("reply")
    .items([
        ExpandingButtonGroupItem::new("reply", "Reply", IconName::MessageSquare),
        ExpandingButtonGroupItem::new("archive", "Archive", IconName::Archive)
            .done_label("Archived"),
        ExpandingButtonGroupItem::new("delete", "Delete", IconName::Trash)
            .tone(ExpandingButtonGroupTone::Danger),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "ExpandingButtonGroup::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "组件唯一 ID 与工具栏无障碍名称（`Role::Toolbar`）。",
                "Stable element ID and accessible toolbar name (`Role::Toolbar`).",
            ),
        },
        ApiPropDoc {
            name: ".default_expanded(id)",
            ty: "Option<SharedString>",
            default: "首枚可用项",
            description: Bilingual::new(
                "指针与焦点离开时默认保持展开的动作 ID。",
                "ID of the action whose label remains visible at rest.",
            ),
        },
        ApiPropDoc {
            name: ".size / .confirm_duration_ms",
            ty: "Sm|Md / u64",
            default: "Md / 1400",
            description: Bilingual::new(
                "按钮尺寸（`Sm` 28px、`Md` 36px）与完成态对勾停留时长（毫秒）。",
                "Size scale (`Sm` 28px, `Md` 36px) and confirmation hold duration in milliseconds.",
            ),
        },
        ApiPropDoc {
            name: "ExpandingButtonGroupItem::done_label / tone",
            ty: "Option<SharedString> / Neutral|Danger",
            default: "None / Neutral",
            description: Bilingual::new(
                "点击后原地切换的过去式确认词（同时手绘绿色对勾），以及危险态红色高亮。",
                "Past-tense confirmation word shown with a drawn checkmark, and `Danger` destructive tint.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "进入或离开可展开按钮组，并在各动作间切换焦点与展开态。",
                "Moves focus across actions and expands the focused item's label.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "执行当前展开动作并触发原地手绘对勾确认。",
                "Runs the focused action and triggers its inline drawn-check confirmation.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "每个按钮即使处于折叠仅图标态也始终暴露完整 `accessibility_label`；禁用项保留悬停展开能力，让用户能看清被禁用的具体功能。",
        "Every button exposes its full `accessibility_label` even while collapsed; disabled items still expand on hover so users can learn what the action is.",
    )],
    motion: &[
        Bilingual::new(
            "按钮宽度沿 `motion.spring.morph` 在折叠正方形（`height`）与展开总宽（`start + icon + gap + max(label, done_label) + end`）之间平滑伸缩，图标左内边距恒定不变。",
            "Item width springs on `motion.spring.morph` between square (`height`) and expanded (`start + icon + gap + max(label, done_label) + end`) while the icon's left inset stays fixed.",
        ),
        Bilingual::new(
            "确认态通过 `slice_polyline` 在 `60ms` 延迟后沿 `ease.enter` 渐进描绘对勾路径，`confirm_duration` 结束后若指针已离开则自动退回默认展开项。",
            "Confirmation draws the checkmark polyline after a 60ms delay on `ease.enter` and returns expansion to the resting item once `confirm_duration` expires.",
        ),
    ],
    responsive: &[Bilingual::new(
        "提供 `Md`（36px）与紧凑 `Sm`（28px）两种尺寸，适配桌面卡片头部与高密度表格行。",
        "Provides `Md` (36px) and compact `Sm` (28px) sizes for card headers and dense rows.",
    )],
    performance: &[Bilingual::new(
        "`ebg_slot_text_width` 同时取 `label` 与 `done_label` 的较宽值作为展开目标宽度，确认词切换时容器总宽恒定零抖动。",
        "`ebg_slot_text_width` locks the expanded width to the wider of `label` and `done_label`, preventing row wobble during confirmation swaps.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/expanding-button-group/expanding-button-group.tsx`；展开 ID 优先级解析、目标宽度计算与确认回调均已覆盖单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/expanding-button-group/expanding-button-group.tsx`; expanded-ID resolution, width targets, and confirmation triggers are unit-tested.",
    )],
};

pub struct ExpandingButtonGroupStory {
    last_action: SharedString,
    trigger_count: usize,
}

impl ExpandingButtonGroupStory {
    pub fn new() -> Self {
        Self {
            last_action: "reply".into(),
            trigger_count: 0,
        }
    }
}

impl Render for ExpandingButtonGroupStory {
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
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_semibold()
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "中号默认展开 + 原地确认 + 危险色调 (Md)",
                                "Medium with resting expansion, inline confirmation & danger tone (Md)",
                            )),
                    )
                    .child(
                        ExpandingButtonGroup::new(
                            "story-ebg-md",
                            locale.text("消息操作", "Message actions"),
                        )
                        .default_expanded("reply")
                        .items([
                            ExpandingButtonGroupItem::new(
                                "reply",
                                locale.text("回复", "Reply"),
                                IconName::MessageSquare,
                            ),
                            ExpandingButtonGroupItem::new(
                                "archive",
                                locale.text("归档", "Archive"),
                                IconName::Archive,
                            )
                            .done_label(locale.text("已归档", "Archived")),
                            ExpandingButtonGroupItem::new(
                                "bookmark",
                                locale.text("收藏", "Bookmark"),
                                IconName::Bookmark,
                            )
                            .done_label(locale.text("已收藏", "Saved")),
                            ExpandingButtonGroupItem::new(
                                "copy",
                                locale.text("复制链接", "Copy link"),
                                IconName::Copy,
                            )
                            .done_label(locale.text("已复制", "Copied")),
                            ExpandingButtonGroupItem::new(
                                "delete",
                                locale.text("删除", "Delete"),
                                IconName::Trash,
                            )
                            .tone(ExpandingButtonGroupTone::Danger),
                        ])
                        .on_action(cx.listener(|this, id: &SharedString, _, cx| {
                            this.last_action = id.clone();
                            this.trigger_count += 1;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_semibold()
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "紧凑小号 + 含禁用项演示 (Sm · 禁用项悬停仍可展开查看说明)",
                                "Compact small pill with disabled item (Sm · disabled item still reveals label on hover)",
                            )),
                    )
                    .child(
                        ExpandingButtonGroup::new(
                            "story-ebg-sm",
                            locale.text("分支操作", "Branch actions"),
                        )
                        .size(ExpandingButtonGroupSize::Sm)
                        .default_expanded("sync")
                        .items([
                            ExpandingButtonGroupItem::new(
                                "sync",
                                locale.text("同步", "Sync"),
                                IconName::RefreshCw,
                            )
                            .done_label(locale.text("已同步", "Synced")),
                            ExpandingButtonGroupItem::new(
                                "share",
                                locale.text("分享", "Share"),
                                IconName::Share2,
                            )
                            .done_label(locale.text("已发送", "Shared")),
                            ExpandingButtonGroupItem::new(
                                "lock",
                                locale.text("已锁定分支", "Protected"),
                                IconName::Lock,
                            )
                            .disabled(true),
                        ])
                        .on_action(cx.listener(|this, id: &SharedString, _, cx| {
                            this.last_action = id.clone();
                            this.trigger_count += 1;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{}: {} ({} {})",
                        locale.text("最近执行动作", "Last executed action"),
                        self.last_action,
                        self.trigger_count,
                        locale.text("次触发", "triggers")
                    )),
            );

        ComponentDocPage::new(&EXPANDING_BUTTON_GROUP_DOC, preview)
    }
}
