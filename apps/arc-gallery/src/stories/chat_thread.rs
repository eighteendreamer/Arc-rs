//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `chat-thread`.

use std::collections::HashMap;

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ChatAttachment, ChatMessage,
    ChatMessageStatus, ChatParticipant, ChatThread, toggle_chat_reaction,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CHAT_THREAD_DOC: ComponentDoc = ComponentDoc {
    id: "chat-thread",
    stage: "P6",
    registry_id: "chat-thread",
    name: Bilingual::new("聊天会话 Chat thread", "Chat thread"),
    description: Bilingual::new(
        "完整的实时消息会话组件：按自然日自动插入日期分割线，5 分钟内同作者连续消息自动编组（共享紧贴内圆角 `6px`、单次展示头像与时间戳）；内置文件/图片附件卡片、消息行内表情回应选择器、发送状态（`Sending`/`Sent`/`Delivered`/`Read`/`Failed` + `Retry`）、已读头像徽章、三点呼吸输入指示器以及圆角底部输入框。",
        "A full conversation thread with automatic day separators, 5-minute same-author bubble grouping (tightened `6px` inner corners and single avatar), attachment chips, inline emoji reaction picker, delivery states with retry, stacked read receipts, breathing typing dots, and an integrated rounded composer.",
    ),
    preview_code: r#"ChatThread::new("support-chat", participants, "me", messages)
    .typing(vec!["maya".into()])
    .read_by(read_map)
    .on_send(|text, _, _| ...)
    .on_react(|msg_id, emoji, _, _| ...)"#,
    when_to_use: &[
        Bilingual::new(
            "即时通讯、客服支持对话、AI 助手多轮对话或协作室实时消息流。",
            "Direct messaging, support threads, multi-turn AI chat, or live team channels.",
        ),
        Bilingual::new(
            "需要发送态回执、已读成员提示与表情快捷回应的会话面板。",
            "Conversations requiring delivery receipts, typing feedback, and inline emoji reactions.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要多层嵌套回复、作者行内编辑与“解决/重新打开”折叠态的评审讨论，请使用 `Comment thread`。",
        "Use `Comment thread` for nested discussions with inline editing and a resolved chip state.",
    )],
    usage_intro: Bilingual::new(
        "传入 `participants`、`current_user_id` 与按时间升序排列的 `messages` 列表，配合 `toggle_chat_reaction` 轻松管理受控消息状态。",
        "Pass `participants`, `current_user_id`, and chronological `messages`; use `toggle_chat_reaction` to update reactions cleanly.",
    ),
    usage_code: r#"use arc_ui::{ChatMessage, ChatParticipant, ChatThread, toggle_chat_reaction};

ChatThread::new("room", participants, "me", messages)
    .placeholder("Reply to Maya...")
    .on_send(|text, _, _| append_message(text))
    .on_react(|id, emoji, _, _| toggle_reaction(id, emoji))"#,
    api_props: &[
        ApiPropDoc {
            name: "participants / current_user_id / messages",
            ty: "Vec<ChatParticipant> / SharedString / Vec<ChatMessage>",
            default: "required",
            description: Bilingual::new(
                "参与者列表、当前用户 ID 与按时间升序排列的消息集合。",
                "Participants list, active user id, and chronologically ordered messages.",
            ),
        },
        ApiPropDoc {
            name: "typing / read_by / composer",
            ty: "Vec<SharedString> / HashMap / bool",
            default: "[] / {} / true",
            description: Bilingual::new(
                "正在输入的用户 ID 列表、各成员最新已读消息 ID 映射，以及是否显示底部输入框。",
                "Currently typing participant ids, last-read message map per participant, and composer visibility.",
            ),
        },
        ApiPropDoc {
            name: "on_send / on_react / on_retry",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "发送新消息、切换表情回应以及重试发送失败消息的回调。",
                "Callbacks for sending messages, toggling reactions, and retrying failed sends.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Enter",
        action: Bilingual::new(
            "在底部输入框中直接发送当前消息。",
            "Sends the current draft from the composer.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "消息列表暴露 `Role::Log`，所有反应胶囊、发送与重试操作暴露 `Role::Button`；减少动态效果模式下输入指示点保持静态不跳动。",
        "Message list exposes `Role::Log` with `Role::Button` controls; typing dots remain static under reduced motion.",
    )],
    motion: &[Bilingual::new(
        "正在输入指示器采用三点 160ms 相位错开的正弦呼吸节律，输入框非空时发送按钮即刻切换为主强调色。",
        "Typing dots breathe with a 160ms staggered sine phase; the send trigger activates with accent contrast as soon as text is entered.",
    )],
    responsive: &[Bilingual::new(
        "消息气泡上限 `360px`，外层滚动区域自适应面板高度并保持底部输入栏固定贴底。",
        "Bubbles cap at `360px` inside a flexible scroll area while the composer remains pinned at the bottom.",
    )],
    performance: &[Bilingual::new(
        "编组算法 `build_chat_rows` 为单次线性扫描 `O(n)`，零外部日期库依赖。",
        "`build_chat_rows` groups day dividers and author runs in a single `O(n)` pass with zero date-crate overhead.",
    )],
    ai_notes: &[Bilingual::new(
        "仅在最后一条本人发送的消息下方渲染送达状态（`Sent`/`Read`/`Failed`），避免每条气泡下都堆满重复状态标签。",
        "Delivery status appears only under the latest outgoing message to avoid noisy repetition across grouped bubbles.",
    )],
};

const BASE_NOW_MS: i64 = 1_745_060_400_000;

pub struct ChatThreadStory {
    messages: Vec<ChatMessage>,
    maya_typing: bool,
    next_id: usize,
}

impl ChatThreadStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let messages = vec![
            ChatMessage::new(
                "m1",
                "maya",
                "Morning! Pushed the updated OKLCH chart tokens to staging.",
                BASE_NOW_MS - 86_400_000 - 300_000,
            ),
            ChatMessage::new(
                "m2",
                "me",
                "Checking them now — dark mode contrast looks noticeably cleaner.",
                BASE_NOW_MS - 86_400_000 - 120_000,
            )
            .reaction("👍", 2, true),
            ChatMessage::new(
                "m3",
                "maya",
                "Uploaded the motion timing sheet for P6 data display.",
                BASE_NOW_MS - 240_000,
            )
            .attachment(ChatAttachment::file("f1", "p6-motion-spec.pdf", 428_032)),
            ChatMessage::new(
                "m4",
                "maya",
                "Let me know if the 5-minute bubble grouping window feels right.",
                BASE_NOW_MS - 180_000,
            ),
            ChatMessage::new(
                "m5",
                "me",
                "Spot on! Shipping Batch 4 to the gallery today.",
                BASE_NOW_MS - 45_000,
            )
            .status(ChatMessageStatus::Read)
            .reaction("🎉", 1, false),
        ];

        Self {
            messages,
            maya_typing: true,
            next_id: 6,
        }
    }
}

impl Render for ChatThreadStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let participants = vec![
            ChatParticipant::new("me", "You"),
            ChatParticipant::new("maya", "Maya Lin"),
            ChatParticipant::new("theo", "Theo Park"),
        ];

        let mut read_by = HashMap::new();
        if let Some(last_msg) = self.messages.last() {
            read_by.insert(SharedString::from("maya"), last_msg.id.clone());
        }

        let typing = if self.maya_typing {
            vec![SharedString::from("maya")]
        } else {
            Vec::new()
        };

        let e_send = cx.entity().clone();
        let e_react = cx.entity().clone();
        let e_retry = cx.entity().clone();
        let e_typing = cx.entity().clone();
        let e_fail = cx.entity().clone();

        let thread = ChatThread::new(
            "story-chat-thread-demo",
            participants,
            "me",
            self.messages.clone(),
        )
        .now_ms(BASE_NOW_MS)
        .height(420.0)
        .typing(typing)
        .read_by(read_by)
        .placeholder(if locale == Locale::ZhCn {
            "输入消息并按 Enter 发送..."
        } else {
            "Type a message and press Enter..."
        })
        .on_send(move |text, _, cx| {
            e_send.update(cx, |this, cx| {
                let id = format!("m{}", this.next_id);
                this.next_id += 1;
                this.messages.push(
                    ChatMessage::new(id, "me", text, BASE_NOW_MS + (this.next_id as i64) * 5000)
                        .status(ChatMessageStatus::Delivered),
                );
                cx.notify();
            });
        })
        .on_react(move |msg_id, emoji, _, cx| {
            e_react.update(cx, |this, cx| {
                if let Some(m) = this.messages.iter_mut().find(|m| m.id == msg_id) {
                    toggle_chat_reaction(&mut m.reactions, emoji.as_ref());
                    cx.notify();
                }
            });
        })
        .on_retry(move |msg_id, _, cx| {
            e_retry.update(cx, |this, cx| {
                if let Some(m) = this.messages.iter_mut().find(|m| m.id == msg_id) {
                    m.status = ChatMessageStatus::Sent;
                    cx.notify();
                }
            });
        });

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(
                        Badge::new(
                            "story-chat-count",
                            format!(
                                "{}: {}",
                                if locale == Locale::ZhCn {
                                    "消息数"
                                } else {
                                    "Messages"
                                },
                                self.messages.len()
                            ),
                        )
                        .tone(BadgeTone::Info),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-chat-toggle-typing")
                                    .label(if self.maya_typing {
                                        if locale == Locale::ZhCn {
                                            "停止输入状态"
                                        } else {
                                            "Stop typing"
                                        }
                                    } else if locale == Locale::ZhCn {
                                        "模拟对方正在输入"
                                    } else {
                                        "Simulate typing"
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_typing.update(cx, |this, cx| {
                                            this.maya_typing = !this.maya_typing;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("story-chat-simulate-fail")
                                    .label(if locale == Locale::ZhCn {
                                        "插入失败消息"
                                    } else {
                                        "Add failed send"
                                    })
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_fail.update(cx, |this, cx| {
                                            let id = format!("m{}", this.next_id);
                                            this.next_id += 1;
                                            this.messages.push(
                                                ChatMessage::new(
                                                    id,
                                                    "me",
                                                    "Retrying attachment upload...",
                                                    BASE_NOW_MS + (this.next_id as i64) * 5000,
                                                )
                                                .status(ChatMessageStatus::Failed),
                                            );
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
            )
            .child(thread);

        ComponentDocPage::new(&CHAT_THREAD_DOC, preview).into_any_element()
    }
}
