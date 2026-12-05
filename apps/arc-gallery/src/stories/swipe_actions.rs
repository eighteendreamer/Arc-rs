//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `swipe-actions`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, SwipeAction, SwipeActionTone,
    SwipeActions, SwipeActionsRow,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    base::StyledExt as _, div, prelude::FluentBuilder as _, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SWIPE_ACTIONS_DOC: ComponentDoc = ComponentDoc {
    id: "swipe-actions",
    stage: "P5",
    registry_id: "swipe-actions",
    name: Bilingual::new("滑动操作列表 Swipe actions", "Swipe actions"),
    description: Bilingual::new(
        "类似邮件收件箱的横向滑动操作列表：向右滑动揭示前置动作（`leading`），向左滑动揭示后置动作（`trailing`），各动作层均分已揭示宽度、随拖拽推进按比例放大图标（`0.6 -> 1.0`）并浮现文案；长滑超过 `max(openWidth + 48px, rowWidth * 0.56)` 时，最外侧动作沿 `spring.morph` 拉伸覆盖全行并在松手时直接提交（`fullSwipe`）；同一时间仅保持一行展开，且每行自带包含全部同等动作的 `⋯` 菜单供鼠标点击与键盘无障碍操作。",
        "A list whose rows reveal actions on a horizontal swipe, the way a mail inbox does: revealed actions divide the uncovered space evenly, scale their icon (`0.6 -> 1.0`), and stretch the outermost action across the row on a full swipe; only one row stays open at a time, and every row has an accessible `More actions` (`⋯`) menu.",
    ),
    preview_code: r#"SwipeActions::new("inbox-triage", "收件箱快速分拣")
    .row(
        SwipeActionsRow::new("msg-1", "Arc Design System 2.4 发布评审", body_el)
            .leading([
                SwipeAction::new("未读", IconName::Bell)
                    .tone(SwipeActionTone::Accent)
                    .keep_row(true)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.toggle_unread(0);
                        cx.notify();
                    })),
            ])
            .trailing([
                SwipeAction::new("归档", IconName::Folder)
                    .tone(SwipeActionTone::Neutral)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.archive_row(0);
                        cx.notify();
                    })),
                SwipeAction::new("删除", IconName::Delete)
                    .tone(SwipeActionTone::Danger)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.delete_row(0);
                        cx.notify();
                    })),
            ]),
    )"#,
    when_to_use: &[
        Bilingual::new(
            "收件箱消息、待办通知、工单分拣或审阅队列等短列表场景，用户需要通过左滑/右滑或单点菜单快速处理条目（标记已读/未读、星标、归档、删除）。",
            "Short triage lists such as mail inboxes, notification feeds, or review queues where users quickly process items via horizontal swipes or the quick menu.",
        ),
        Bilingual::new(
            "同时服务触控板/触摸屏手势操作与桌面鼠标/键盘操作（内置 `⋯` 更多操作菜单保证零手势依赖）。",
            "When you want fluid gesture triage without sacrificing mouse and keyboard accessibility (`⋯` More actions menu included on every row).",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "包含大量列或自身需要横向滚动的数据表格——水平手势会与表格横向滚动冲突，请改用行内操作按钮或 `ContextMenu`。",
        "Wide data tables that scroll horizontally — horizontal swipe gestures will conflict with table panning; use inline buttons or `ContextMenu` instead.",
    )],
    usage_intro: Bilingual::new(
        "使用 `SwipeActions::new(id, label)` 包裹多个 `SwipeActionsRow::new(row_id, row_label, content)`。每行可配置 `.leading([...])`（左侧动作）与 `.trailing([...])`（右侧动作）。`SwipeAction::keep_row(true)` 会在触发后将行沿 `spring.smooth` 弹回原位（适合“标为未读/星标”）；常规移除动作则在 `on_select` 中更新列表状态。",
        "Wrap `SwipeActionsRow::new(row_id, row_label, content)` inside `SwipeActions::new(id, label)`. Configure `.leading([...])` and `.trailing([...])` on each row. Set `SwipeAction::keep_row(true)` for non-removing toggles (e.g. Mark unread, Star) so the row springs back home after selection.",
    ),
    usage_code: r#"use arc_ui::{SwipeAction, SwipeActionTone, SwipeActions, SwipeActionsRow};

SwipeActions::new("mail-list", "Inbox messages")
    .row(
        SwipeActionsRow::new("row-1", "Deployment succeeded", row_view)
            .leading([
                SwipeAction::new("Unread", IconName::Bell)
                    .tone(SwipeActionTone::Accent)
                    .keep_row(true)
                    .on_select(|_, _, _| {}),
            ])
            .trailing([
                SwipeAction::new("Archive", IconName::Folder)
                    .on_select(|_, _, _| {}),
                SwipeAction::new("Delete", IconName::Delete)
                    .tone(SwipeActionTone::Danger)
                    .on_select(|_, _, _| {}),
            ]),
    )"#,
    api_props: &[
        ApiPropDoc {
            name: "leading / trailing",
            ty: "Vec<SwipeAction>",
            default: "[]",
            description: Bilingual::new(
                "隐藏在行左边缘下（向右滑揭示）与右边缘下（向左滑揭示）的操作列表；每侧最外侧动作支持长滑直接提交。",
                "Actions tucked under the left (`leading`) and right (`trailing`) edges; the outermost action on each side commits on a full swipe.",
            ),
        },
        ApiPropDoc {
            name: "full_swipe",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "是否允许长滑超过阈值时直接触发最外侧操作而无需二次点击；设为 `false` 时超过展开宽度即进入橡胶阻力区。",
                "Whether a long swipe past the threshold commits the outermost action without a tap; when `false`, pulling past `openWidth` enters rubber-band resistance immediately.",
            ),
        },
        ApiPropDoc {
            name: "SwipeAction::tone",
            ty: "SwipeActionTone",
            default: "SwipeActionTone::Neutral",
            description: Bilingual::new(
                "动作底色语义：`Neutral`（20% 前景混色）、`Accent`（主题强调色）、`Danger`（高危红色，同时在 `⋯` 菜单中标红）。",
                "Action fill tone: `Neutral` (20% foreground mix), `Accent` (theme accent), or `Danger` (destructive red in both swipe layer and menu).",
            ),
        },
        ApiPropDoc {
            name: "SwipeAction::keep_row",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "设为 `true` 时触发动作后行会沿 `spring.smooth` 弹回原位（适合切换未读/星标），而非移除该行。",
                "When `true`, the row springs back to `x = 0` after the action runs instead of removing the item.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "收起当前已滑开的操作行或关闭已打开的 `⋯` 更多操作菜单。",
                "Closes the currently open swipe row or dismisses the open `⋯` More actions menu.",
            ),
        },
        KeyBindingDoc {
            key: "Click ⋯",
            action: Bilingual::new(
                "展开包含该行全部前置与后置动作的无障碍浮动菜单，无需拖拽手势即可完成相同操作。",
                "Opens the accessible floating menu listing all leading and trailing actions for the row.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "每一行均提供独立的 `⋯` 更多操作菜单按钮，完整列出与滑动手势一致的前置与后置动作，确保键盘与辅助技术用户完全不需要依赖水平拖拽手势。",
            "Every row provides a `⋯` More actions menu button with the exact same leading and trailing actions, so keyboard and screen-reader users never need the horizontal swipe gesture.",
        ),
        Bilingual::new(
            "危险动作（`SwipeActionTone::Danger`）在揭示层与下拉菜单中均使用高对比危险色标识。",
            "Destructive actions (`SwipeActionTone::Danger`) are distinctly styled in both the revealed swipe layer and the dropdown menu.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "方向锁定与橡胶阻力：指针移动超过 `8px`（`SWIPE_SLOP_PX`）后锁定水平轴；超过最大行程后采用渐近橡胶公式 `(1 - 1 / (overshoot * 0.55 / dim + 1)) * dim` 提供阻尼手感。",
            "Axis lock & rubber-band: locks horizontally after `8px` (`SWIPE_SLOP_PX`) of travel and applies asymptotic `0.55` rubber-band resistance past the stop.",
        ),
        Bilingual::new(
            "均分揭示与长滑武装（Arm）：多枚动作均分已拉开宽度，图标在 `25%..80%` 行程间从 `0.6x` 放大至 `1.0x`，文案在 `72%..96%` 行程间淡入；长滑跨过 `max(openWidth + 48, rowWidth * 0.56)`（带 `20px` 迟滞防抖）时，最外侧动作沿 `spring.morph` 拉伸覆盖全宽。",
            "Even share & full-swipe arming: multiple actions divide revealed space evenly, scaling icons `0.6 -> 1.0` and fading labels in; crossing `max(openWidth + 48, rowWidth * 0.56)` (with `20px` hysteresis) stretches the outermost action across the row on `spring.morph`.",
        ),
        Bilingual::new(
            "释放动量投射：松手时按最近 `80ms` 采样速度向未来投射 `0.10s`（`SWIPE_PROJECTION_SECS`），吸附至展开位使用 `spring.snappy`，回弹归位使用限制过零初速的 `spring.smooth` 以防对侧动作闪现。",
            "Velocity projection: release projects `0.10s` ahead from an `80ms` velocity window; snapping open uses `spring.snappy`, while returning home uses `spring.smooth` with clamped launch velocity so opposite actions never flash.",
        ),
    ],
    responsive: &[Bilingual::new(
        "长滑提交阈值按行实际宽度动态计算（`max(openWidth + 48px, rowWidth * 0.56)`），在窄栏与宽屏下均保持自然的手势行程比例。",
        "The full-swipe commit threshold adapts to the measured row width (`max(openWidth + 48px, rowWidth * 0.56)`), maintaining natural gesture travel across narrow and wide containers.",
    )],
    performance: &[Bilingual::new(
        "未拉开的行不挂载背景动作层节点；拖拽与回弹仅更新当前活动行的水平偏移与覆盖弹簧。",
        "Closed rows skip mounting background action layers; dragging and settling only update the active row's horizontal offset and cover springs.",
    )],
    ai_notes: &[Bilingual::new(
        "将最常用或破坏性的快捷操作放在每侧的**最外端**（`leading[0]` 或 `trailing.last()`），因为长滑（`full_swipe`）始终触发最外侧动作；并在破坏性动作上显式设置 `SwipeActionTone::Danger`。",
        "Place the primary or destructive quick action at the **outermost** slot (`leading[0]` or `trailing.last()`), since a full swipe always commits the outermost action; pair destructive actions with `SwipeActionTone::Danger`.",
    )],
};

#[derive(Clone)]
struct InboxItem {
    id: &'static str,
    sender: &'static str,
    subject_zh: &'static str,
    subject_en: &'static str,
    preview_zh: &'static str,
    preview_en: &'static str,
    time_zh: &'static str,
    time_en: &'static str,
    unread: bool,
    pinned: bool,
    full_swipe: bool,
}

pub struct SwipeActionsStory {
    items: Vec<InboxItem>,
    last_action_zh: SharedString,
    last_action_en: SharedString,
}

impl SwipeActionsStory {
    pub fn new() -> Self {
        Self {
            items: Self::default_items(),
            last_action_zh: SharedString::from(
                "向右滑动行切换未读/置顶，向左滑动归档或删除，或点击右侧 ⋯ 菜单",
            ),
            last_action_en: SharedString::from(
                "Swipe right for unread/pin, swipe left to archive or delete, or click ⋯",
            ),
        }
    }

    fn default_items() -> Vec<InboxItem> {
        vec![
            InboxItem {
                id: "mail-1",
                sender: "Elia Kuratli",
                subject_zh: "Arc P5 手势与反馈组件动效走查",
                subject_en: "Arc P5 gestures & feedback motion review",
                preview_zh: "请确认 hold-to-confirm 与 swipe-actions 的弹簧参数和橡胶阻尼曲线。",
                preview_en: "Please verify the spring presets and rubber-band curve on hold-to-confirm and swipe-actions.",
                time_zh: "09:42",
                time_en: "09:42 AM",
                unread: true,
                pinned: true,
                full_swipe: true,
            },
            InboxItem {
                id: "mail-2",
                sender: "CI / Release Bot",
                subject_zh: "arc-flow F5 小地图与对齐参考线已合入 main",
                subject_en: "arc-flow F5 minimap & alignment guides merged to main",
                preview_zh: "全部 5 个工作流画布补丁已通过窗口测试并推送至远程仓库。",
                preview_en: "All 5 workflow canvas patches passed window tests and were pushed to origin/main.",
                time_zh: "昨天",
                time_en: "Yesterday",
                unread: false,
                pinned: false,
                full_swipe: true,
            },
            InboxItem {
                id: "mail-3",
                sender: "Security Audit",
                subject_zh: "生产环境 API 令牌轮换提醒（仅限点击确认，禁用长滑）",
                subject_en: "Production API token rotation notice (tap-only, fullSwipe disabled)",
                preview_zh: "此行设置了 full_swipe(false)，左滑拉开后继续拖拽会感受橡胶阻力，不会直接误删。",
                preview_en: "This row sets full_swipe(false): pulling past the revealed actions applies rubber resistance without auto-committing.",
                time_zh: "周二",
                time_en: "Tue",
                unread: true,
                pinned: false,
                full_swipe: false,
            },
            InboxItem {
                id: "mail-4",
                sender: "Design Systems Weekly",
                subject_zh: "OKLab 语义混色与里程表数字滚轮实践指南",
                subject_en: "Practical guide to OKLab semantic mixing & odometer digit wheels",
                preview_zh: "探讨如何在高帧率桌面 GUI 中保持色彩感知一致性与零布局抖动。",
                preview_en: "Exploring perceptual color consistency and zero-layout-jitter numerical readouts in desktop GUIs.",
                time_zh: "周一",
                time_en: "Mon",
                unread: false,
                pinned: false,
                full_swipe: true,
            },
        ]
    }
}

impl Render for SwipeActionsStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let status_text = match locale {
            arc_tokens::Locale::ZhCn => self.last_action_zh.clone(),
            arc_tokens::Locale::EnUs => self.last_action_en.clone(),
        };
        let remaining_count = self.items.len();

        let mut swipe_rows: Vec<SwipeActionsRow> = Vec::with_capacity(self.items.len());

        for item in &self.items {
            let item_id = item.id;
            let sender = item.sender;
            let subject = locale.text(item.subject_zh, item.subject_en);
            let preview = locale.text(item.preview_zh, item.preview_en);
            let time_label = locale.text(item.time_zh, item.time_en);
            let unread = item.unread;
            let pinned = item.pinned;

            let row_body = div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .py(px(2.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(Spacing::S2)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .when(unread, |this| {
                                    this.child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded_full()
                                            .bg(colors.accent),
                                    )
                                })
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_SM)
                                        .font_semibold()
                                        .text_color(colors.foreground)
                                        .child(sender),
                                )
                                .when(pinned, |this| {
                                    this.child(
                                        Badge::new(
                                            format!("badge-pin-{item_id}"),
                                            locale.text("已置顶", "Pinned"),
                                        )
                                        .tone(BadgeTone::Info),
                                    )
                                })
                                .when(!item.full_swipe, |this| {
                                    this.child(
                                        Badge::new(
                                            format!("badge-nofull-{item_id}"),
                                            locale.text("禁长滑", "No fullSwipe"),
                                        )
                                        .tone(BadgeTone::Neutral),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_muted)
                                .child(time_label),
                        ),
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_SM)
                        .when(unread, |s| s.font_medium().text_color(colors.foreground))
                        .when(!unread, |s| s.text_color(colors.text_secondary))
                        .truncate()
                        .child(subject),
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_XS)
                        .text_color(colors.text_muted)
                        .truncate()
                        .child(preview),
                );

            let unread_action_label = if unread {
                locale.text("标为已读", "Mark read")
            } else {
                locale.text("标为未读", "Mark unread")
            };
            let pin_action_label = if pinned {
                locale.text("取消置顶", "Unpin")
            } else {
                locale.text("置顶", "Pin")
            };

            let row = SwipeActionsRow::new(item_id, subject, row_body)
                .full_swipe(item.full_swipe)
                .leading([
                    SwipeAction::new(unread_action_label, IconName::Bell)
                        .tone(SwipeActionTone::Accent)
                        .keep_row(true)
                        .on_select(cx.listener(move |this, _, _, cx| {
                            if let Some(found) = this.items.iter_mut().find(|it| it.id == item_id) {
                                found.unread = !found.unread;
                                this.last_action_zh = SharedString::from(format!(
                                    "已将「{}」切换为{}",
                                    found.subject_zh,
                                    if found.unread { "未读" } else { "已读" }
                                ));
                                this.last_action_en = SharedString::from(format!(
                                    "Marked \"{}\" as {}",
                                    found.subject_en,
                                    if found.unread { "unread" } else { "read" }
                                ));
                            }
                            cx.notify();
                        })),
                    SwipeAction::new(pin_action_label, IconName::Star)
                        .tone(SwipeActionTone::Neutral)
                        .keep_row(true)
                        .on_select(cx.listener(move |this, _, _, cx| {
                            if let Some(found) = this.items.iter_mut().find(|it| it.id == item_id) {
                                found.pinned = !found.pinned;
                                this.last_action_zh = SharedString::from(format!(
                                    "已{}「{}」",
                                    if found.pinned {
                                        "置顶"
                                    } else {
                                        "取消置顶"
                                    },
                                    found.subject_zh
                                ));
                                this.last_action_en = SharedString::from(format!(
                                    "{} \"{}\"",
                                    if found.pinned { "Pinned" } else { "Unpinned" },
                                    found.subject_en
                                ));
                            }
                            cx.notify();
                        })),
                ])
                .trailing([
                    SwipeAction::new(locale.text("归档", "Archive"), IconName::Folder)
                        .tone(SwipeActionTone::Neutral)
                        .on_select(cx.listener(move |this, _, _, cx| {
                            if let Some(pos) = this.items.iter().position(|it| it.id == item_id) {
                                let removed = this.items.remove(pos);
                                this.last_action_zh =
                                    SharedString::from(format!("已归档「{}」", removed.subject_zh));
                                this.last_action_en = SharedString::from(format!(
                                    "Archived \"{}\"",
                                    removed.subject_en
                                ));
                            }
                            cx.notify();
                        })),
                    SwipeAction::new(locale.text("删除", "Delete"), IconName::Delete)
                        .tone(SwipeActionTone::Danger)
                        .on_select(cx.listener(move |this, _, _, cx| {
                            if let Some(pos) = this.items.iter().position(|it| it.id == item_id) {
                                let removed = this.items.remove(pos);
                                this.last_action_zh =
                                    SharedString::from(format!("已删除「{}」", removed.subject_zh));
                                this.last_action_en = SharedString::from(format!(
                                    "Deleted \"{}\"",
                                    removed.subject_en
                                ));
                            }
                            cx.notify();
                        })),
                ]);

            swipe_rows.push(row);
        }

        let controls = div()
            .w_full()
            .max_w(px(580.0))
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_secondary)
                            .child(status_text),
                    )
                    .when(remaining_count < 4, |this| {
                        this.child(
                            Button::new("story-swipe-restore")
                                .label(locale.text("恢复全部邮件", "Restore all messages"))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.items = Self::default_items();
                                    this.last_action_zh =
                                        SharedString::from("已恢复全部 4 封示例邮件");
                                    this.last_action_en =
                                        SharedString::from("Restored all 4 sample messages");
                                    cx.notify();
                                })),
                        )
                    }),
            );
        let preview = div()
            .w_full()
            .max_w(px(580.0))
            .child(if remaining_count > 0 {
                SwipeActions::new(
                    "story-swipe-inbox",
                    locale.text("收件箱邮件列表", "Inbox messages"),
                )
                .rows(swipe_rows)
                .into_any_element()
            } else {
                div()
                    .w_full()
                    .py(Spacing::S8)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(Spacing::S2)
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_muted)
                    .child(locale.text("收件箱已清空 🎉", "Inbox Zero 🎉"))
                    .into_any_element()
            });

        ComponentDocPage::new(&SWIPE_ACTIONS_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
