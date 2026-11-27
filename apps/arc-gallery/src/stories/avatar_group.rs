//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `avatar-group`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{
    AvatarGroup, AvatarGroupMember, AvatarSize, AvatarStatus, Button, ButtonSize, ButtonVariant,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const AVATAR_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "avatar-group",
    stage: "P2",
    registry_id: "avatar-group",
    name: Bilingual::new("头像组 Avatar group", "Avatar group"),
    description: Bilingual::new(
        "叠放显示的团队成员头像栈：每人带 `2px surface` 分隔环，悬停原地浮现姓名胶囊不挤压邻居，超出 `max` 的人数在尾部以方向性滚动 `+N` 徽标呈现。",
        "Overlapping avatar stack with 2px surface separation rings, zero-shift hover name tooltips, and a directional `+N` overflow counter.",
    ),
    preview_code: r#"AvatarGroup::new("reviewers")
    .max(4)
    .size(AvatarSize::Md)
    .members([
        AvatarGroupMember::new("Ada Lovelace").status(AvatarStatus::Online),
        AvatarGroupMember::new("Elia Kuratli").status(AvatarStatus::Online),
        AvatarGroupMember::new("Grace Hopper"),
        AvatarGroupMember::new("Alan Turing"),
        AvatarGroupMember::new("Linus Torvalds"),
    ])"#,
    when_to_use: &[Bilingual::new(
        "在紧凑的卡片头部、协作者栏或审批列表中展示多位成员并折叠超出人数。",
        "Compact collaborator rows, PR reviewers, or active viewers where overflow collapses into `+N`.",
    )],
    when_not_to_use: &[Bilingual::new(
        "仅需展示单个用户头像——直接使用 Avatar。",
        "Single user profile badge — use Avatar directly.",
    )],
    usage_intro: Bilingual::new(
        "组合 `AvatarGroupMember` 列表与 `.max(n)` 上限，尾部自动计算并渲染 `+N` 溢出圆标。",
        "Supply `AvatarGroupMember` items and a `.max(n)` cap; overflow count computes and animates automatically.",
    ),
    usage_code: r#"use arc_ui::{AvatarGroup, AvatarGroupMember, AvatarSize};

AvatarGroup::new("team")
    .max(3)
    .size(AvatarSize::Sm)
    .members([
        AvatarGroupMember::new("Alice Chen"),
        AvatarGroupMember::new("Bob Lin"),
        AvatarGroupMember::new("Carol Wu"),
        AvatarGroupMember::new("David Park"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: ".members(iter)",
            ty: "Vec<AvatarGroupMember>",
            default: "[]",
            description: Bilingual::new(
                "成员列表（含姓名、可选图片源与在线状态）。",
                "List of members with name, optional image source, and status.",
            ),
        },
        ApiPropDoc {
            name: ".max(usize)",
            ty: "usize",
            default: "4",
            description: Bilingual::new(
                "最多直接显示的头像数，超出部分折叠为 `+N`。",
                "Maximum visible avatars before collapsing remaining members into `+N`.",
            ),
        },
        ApiPropDoc {
            name: ".size(AvatarSize)",
            ty: "Sm | Md | Lg",
            default: "Md",
            description: Bilingual::new(
                "组内头像与溢出圆标统一尺寸（28 / 36 / 48px）。",
                "Uniform diameter for avatars and overflow chip (28 / 36 / 48px).",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "每个成员头像复用了 `Avatar` 的首字母回退与状态标识，悬停浮层不影响文档流与焦点顺序。",
        "Reuses `Avatar` initials and presence indicators while keeping hover tooltips out of layout flow.",
    )],
    motion: &[Bilingual::new(
        "悬停浮层在头像上方原地轻微升起（`3px -> 0` + 淡入），整排头像永不位移；`+N` 溢出数字随增减方向向上/向下滚动显现。",
        "Tooltips float above without shifting avatars; `+N` animates directionally up on increase and down on decrease.",
    )],
    responsive: &[Bilingual::new(
        "负 `6px` 叠放布局紧凑省宽，通过调整 `.max(...)` 可轻松适配任意卡片宽度。",
        "Compact `-6px` overlap adapts smoothly to tight headers via `.max(...)`.",
    )],
    performance: &[Bilingual::new(
        "仅渲染前 `max` 个可见成员 + 单个溢出圆标，百人团队也能保持恒定节点开销。",
        "Only mounts the first `max` visible avatars plus one overflow pill, keeping DOM/element cost O(max).",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/avatar-group/avatar-group.tsx`；直接复用 P2 `#22 avatar`。",
        "Upstream reference: `Arc源码/arc-library/registry/components/avatar-group/avatar-group.tsx`; directly composes `#22 avatar`.",
    )],
};

const TEAM_NAMES: &[&str] = &[
    "Ada Lovelace",
    "Elia Kuratli",
    "Grace Hopper",
    "Alan Turing",
    "Linus Torvalds",
    "Barbara Liskov",
    "Donald Knuth",
    "Ken Thompson",
];

pub struct AvatarGroupStory {
    count: usize,
}

impl AvatarGroupStory {
    pub fn new() -> Self {
        Self { count: 6 }
    }
}

impl Render for AvatarGroupStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let members: Vec<AvatarGroupMember> = TEAM_NAMES
            .iter()
            .take(self.count)
            .enumerate()
            .map(|(i, name)| {
                let mut m = AvatarGroupMember::new(*name);
                if i % 3 == 0 {
                    m = m.status(AvatarStatus::Online);
                } else if i % 3 == 1 {
                    m = m.status(AvatarStatus::Offline);
                }
                m
            })
            .collect();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .pt(Spacing::S8)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S6)
                    .child(
                        AvatarGroup::new("story-ag-sm")
                            .size(AvatarSize::Sm)
                            .max(4)
                            .members(members.clone()),
                    )
                    .child(
                        AvatarGroup::new("story-ag-md")
                            .size(AvatarSize::Md)
                            .max(4)
                            .members(members.clone()),
                    )
                    .child(
                        AvatarGroup::new("story-ag-lg")
                            .size(AvatarSize::Lg)
                            .max(4)
                            .members(members),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("story-ag-add")
                            .label(locale.text("增加成员", "Add member"))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .disabled(self.count >= TEAM_NAMES.len())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.count = (this.count + 1).min(TEAM_NAMES.len());
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("story-ag-remove")
                            .label(locale.text("移除成员", "Remove member"))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .disabled(self.count <= 2)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.count = this.count.saturating_sub(1).max(2);
                                cx.notify();
                            })),
                    ),
            );

        ComponentDocPage::new(&AVATAR_GROUP_DOC, preview)
    }
}
