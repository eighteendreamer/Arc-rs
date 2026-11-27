//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `action-swap`.

use std::time::Duration;

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ActionSwap, ActionSwapSize, ActionSwapState, ActionSwapTone};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ACTION_SWAP_DOC: ComponentDoc = ComponentDoc {
    id: "action-swap",
    stage: "P2",
    registry_id: "action-swap",
    name: Bilingual::new("状态切换胶囊 Action swap", "Action swap"),
    description: Bilingual::new(
        "在多组关联状态间平滑形变的紧凑胶囊按钮：宽度、内边距、语义色调、图标与文案共乘同一根 morph 弹簧，支持无文案工作态折叠为圆形旋转器与定时自动流转。",
        "Compact pill that morphs smoothly through a state cycle — width, padding (folding into a circle when working), tone, icon, and label ride one morph spring.",
    ),
    preview_code: r#"ActionSwap::new("follow-swap")
    .default_value("follow")
    .working_duration(Duration::from_millis(650))
    .states([
        ActionSwapState::new("follow", "关注").icon(IconName::Plus).tone(ActionSwapTone::Neutral),
        ActionSwapState::new("following", "已关注").icon(IconName::Check).tone(ActionSwapTone::Success),
    ])"#,
    when_to_use: &[
        Bilingual::new(
            "紧凑工具栏或卡片角落的多阶段动作（关注/已关注、发送/发送中/已发送、连接/已连接）。",
            "Compact multi-phase actions such as Follow/Following, Send/Sent, or Connect/Connected.",
        ),
        Bilingual::new(
            "需要在不占据额外行宽的前提下，让按钮从文字胶囊优雅折叠为圆形加载态再展开为确认态。",
            "Folding from a labelled pill into a circular spinner and back into a confirmation pill.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "标准的布尔设置开关——应使用 Switch。",
        "Binary settings preference — use Switch.",
    )],
    usage_intro: Bilingual::new(
        "通过 `.states([...])` 定义状态循环；若某个状态省略 `.pending_label(...)` 且配置了 `.working_duration(...)`，工作期间胶囊会自动折叠成正圆形旋转器。",
        "Define the state loop via `.states([...])`. Omitting `.pending_label(...)` with a non-zero `.working_duration(...)` folds the pill into a circle around its spinner.",
    ),
    usage_code: r#"use std::time::Duration;
use arc_ui::{ActionSwap, ActionSwapState, ActionSwapTone};
use gpui_kit::assets::IconName;

ActionSwap::new("send-mail")
    .default_value("send")
    .working_duration(Duration::from_millis(600))
    .states([
        ActionSwapState::new("send", "发送").icon(IconName::ArrowRight).tone(ActionSwapTone::Accent),
        ActionSwapState::new("sent", "已发送")
            .icon(IconName::Check)
            .tone(ActionSwapTone::Success)
            .hold_for(Duration::from_millis(1600)),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: ".states(iter)",
            ty: "Vec<ActionSwapState>",
            default: "[]",
            description: Bilingual::new(
                "有序状态集合，每次点击顺次推进至下一状态（末尾循环回首项）。",
                "Ordered cycle of states; each click advances to the next entry.",
            ),
        },
        ApiPropDoc {
            name: ".value / .default_value",
            ty: "SharedString",
            default: "首项 ID",
            description: Bilingual::new(
                "受控或非受控当前状态 ID。",
                "Controlled or uncontrolled active state ID.",
            ),
        },
        ApiPropDoc {
            name: ".working_duration(Duration)",
            ty: "Duration",
            default: "0ms",
            description: Bilingual::new(
                "进入下一状态前展示加载态的时长（建议 ≥ 450ms 以清晰呈现折叠动画）。",
                "Duration spent in the working spinner phase before committing.",
            ),
        },
        ApiPropDoc {
            name: ".size(ActionSwapSize)",
            ty: "Sm | Md | Lg",
            default: "Md",
            description: Bilingual::new(
                "胶囊高度与内边距（36 / 44 / 50px）。",
                "Pill height and padding scale.",
            ),
        },
        ApiPropDoc {
            name: ".on_value_change(fn)",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "状态提交变更后触发。",
                "Called whenever a new state commits.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Enter / Space",
        action: Bilingual::new(
            "推进至循环中的下一个状态。",
            "Advances to the next state in the cycle.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "复用 `gpui_kit::base::Button`（`Role::Button`），工作态期间保持可聚焦并阻止重复点击。",
        "Built on `BaseButton` (`Role::Button`), keeping focus during working phase while swallowing duplicate clicks.",
    )],
    motion: &[
        Bilingual::new(
            "宽度与折叠内边距 `fold` 共乘 `motion.spring.morph`；无 `pending_label` 时平滑折叠为正圆并展示 750ms 旋转双环指示器。",
            "Width and `fold` padding share `motion.spring.morph`; omitting `pending_label` folds cleanly into a circle with a 750ms ring spinner.",
        ),
        Bilingual::new(
            "支持 `Success` / `Warning` 浅色语义底色 + 高亮图标，减弱动画下取消缩放与位移动画。",
            "Tinted `Success`/`Warning` tones highlight the icon while Reduce Motion snaps transitions immediately.",
        ),
    ],
    responsive: &[Bilingual::new(
        "胶囊始终保持 `min_w >= height`，确保折叠为圆形加载器时轮廓正圆不扁塌。",
        "Enforces `min_w >= height` so the folded spinner state always forms a true circle.",
    )],
    performance: &[Bilingual::new(
        "所有色调过渡与双环旋转器均在单次 Canvas 绘制完成，静止后零唤醒。",
        "Backdrop quad and ring spinner paint cleanly via canvas with zero idle frames.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/action-swap/action-swap.tsx`；循环状态推进已通过单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/action-swap/action-swap.tsx`; state cycling is unit-tested.",
    )],
};

pub struct ActionSwapStory {
    last_id: SharedString,
}

impl ActionSwapStory {
    pub fn new() -> Self {
        Self {
            last_id: "send".into(),
        }
    }
}

impl Render for ActionSwapStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        ActionSwap::new("story-swap-fold")
                            .default_value("send")
                            .working_duration(Duration::from_millis(650))
                            .states([
                                ActionSwapState::new(
                                    "send",
                                    locale.text("发送邀请", "Send invite"),
                                )
                                .icon(IconName::ArrowRight)
                                .tone(ActionSwapTone::Neutral),
                                ActionSwapState::new("sent", locale.text("已发送", "Sent"))
                                    .icon(IconName::Check)
                                    .tone(ActionSwapTone::Success)
                                    .hold_for(Duration::from_millis(1800)),
                            ])
                            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                                this.last_id = v.clone();
                                cx.notify();
                            })),
                    )
                    .child(
                        ActionSwap::new("story-swap-labelled")
                            .default_value("sync")
                            .size(ActionSwapSize::Sm)
                            .working_duration(Duration::from_millis(600))
                            .states([
                                ActionSwapState::new("sync", locale.text("同步数据", "Sync now"))
                                    .tone(ActionSwapTone::Accent),
                                ActionSwapState::new("synced", locale.text("已同步", "Synced"))
                                    .icon(IconName::Check)
                                    .tone(ActionSwapTone::Success)
                                    .pending_label(locale.text("同步中…", "Syncing…")),
                                ActionSwapState::new("paused", locale.text("已暂停", "Paused"))
                                    .tone(ActionSwapTone::Warning),
                            ]),
                    )
                    .child(
                        ActionSwap::new("story-swap-quiet")
                            .default_value("bookmark")
                            .states([
                                ActionSwapState::new("bookmark", locale.text("收藏", "Save"))
                                    .icon(IconName::Plus)
                                    .tone(ActionSwapTone::Quiet),
                                ActionSwapState::new("bookmarked", locale.text("已收藏", "Saved"))
                                    .icon(IconName::Check)
                                    .tone(ActionSwapTone::Success),
                            ]),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{}: {}",
                        locale.text("当前状态 ID", "Current state ID"),
                        self.last_id
                    )),
            );

        ComponentDocPage::new(&ACTION_SWAP_DOC, preview)
    }
}
