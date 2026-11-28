//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/chat-thread/chat-thread.tsx` & `.module.css`
//!
//! P6 Component #15: `chat-thread`
//!
//! - Full chat & support conversation thread:
//!   - Automatic day separators (`Today`, `Yesterday`, or UTC date) via zero-dependency civil calendar;
//!   - Consecutive messages by the same author within `group_window_ms` (default 5 min) share a
//!     group with softened inner corner radii (`6px` vs `18px`), single header, and bottom-aligned
//!     author avatar;
//!   - Image & file attachment chips (`format_chat_bytes`);
//!   - Hoverable reaction trigger with inline emoji picker (`👍 ❤️ 😂 🎉 👀 🙏`), active pill state,
//!     and count toggling;
//!   - Delivery status (`Sending` / `Sent` / `Delivered` / `Read` / `Not delivered` + `Retry` button)
//!     and stacked reader avatars under the latest read message;
//!   - Animated 3-dot breathing typing indicator;
//!   - Built-in rounded composer powered by `gpui_kit::component::input::{Input, InputState}` with
//!     Enter-to-send and active send button morph.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use arc_motion::{is_reduced_motion, motion_now};
use arc_tokens::{ActiveArcTheme as _, Radii, Shadows, Typography, oklab_mix};
use gpui_kit::{
    App, ElementId, Entity, Hsla, IntoElement, KeyDownEvent, MouseButton, ParentElement,
    PathBuilder, RenderOnce, Role, SharedString, Styled, Window,
    canvas,
    component::input::{Input as KitInput, InputState},
    div, point, prelude::*, px,
};

use super::avatar::initials_for;

/// Default quick reaction set matching `chat-thread.tsx`.
pub const CHAT_DEFAULT_REACTIONS: &[&str] = &["👍", "❤️", "😂", "🎉", "👀", "🙏"];
/// Default grouping window: 5 minutes in milliseconds.
pub const CHAT_DEFAULT_GROUP_WINDOW_MS: i64 = 5 * 60 * 1000;

/// Participant in a [`ChatThread`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatParticipant {
    pub id: SharedString,
    pub name: SharedString,
}

impl ChatParticipant {
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }
}

/// Kind of attachment on a [`ChatMessage`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChatAttachmentKind {
    Image,
    #[default]
    File,
}

/// File or image attachment displayed inside a message bubble stack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatAttachment {
    pub id: SharedString,
    pub name: SharedString,
    pub kind: ChatAttachmentKind,
    pub size_bytes: Option<u64>,
}

impl ChatAttachment {
    pub fn file(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        size_bytes: u64,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: ChatAttachmentKind::File,
            size_bytes: Some(size_bytes),
        }
    }

    pub fn image(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: ChatAttachmentKind::Image,
            size_bytes: None,
        }
    }
}

/// Emoji reaction count under a [`ChatMessage`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatReaction {
    pub emoji: SharedString,
    pub count: usize,
    pub mine: bool,
}

impl ChatReaction {
    pub fn new(emoji: impl Into<SharedString>, count: usize, mine: bool) -> Self {
        Self {
            emoji: emoji.into(),
            count,
            mine,
        }
    }
}

/// Delivery state of the current user's own message.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChatMessageStatus {
    Sending,
    #[default]
    Sent,
    Delivered,
    Read,
    Failed,
}

/// One message in a [`ChatThread`].
#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub id: SharedString,
    pub author_id: SharedString,
    pub text: Option<SharedString>,
    /// Epoch milliseconds.
    pub created_at_ms: i64,
    pub attachments: Vec<ChatAttachment>,
    pub reactions: Vec<ChatReaction>,
    pub status: ChatMessageStatus,
}

impl ChatMessage {
    pub fn new(
        id: impl Into<SharedString>,
        author_id: impl Into<SharedString>,
        text: impl Into<SharedString>,
        created_at_ms: i64,
    ) -> Self {
        Self {
            id: id.into(),
            author_id: author_id.into(),
            text: Some(text.into()),
            created_at_ms,
            attachments: Vec::new(),
            reactions: Vec::new(),
            status: ChatMessageStatus::Sent,
        }
    }

    pub fn attachment(mut self, attachment: ChatAttachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    pub fn reaction(mut self, emoji: impl Into<SharedString>, count: usize, mine: bool) -> Self {
        self.reactions.push(ChatReaction::new(emoji, count, mine));
        self
    }

    pub fn status(mut self, status: ChatMessageStatus) -> Self {
        self.status = status;
        self
    }
}

/// Flattened render row produced by [`build_chat_rows`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChatRow {
    Day {
        key: String,
        label: String,
    },
    Message {
        index: usize,
        mine: bool,
        first: bool,
        last: bool,
    },
}

/// Formats byte sizes matching `chat-thread.tsx` (`B` / `KB` / `MB`).
pub fn format_chat_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{} KB", ((bytes as f64) / 1024.0).round() as u64)
    } else {
        format!("{:.1} MB", (bytes as f64) / (1024.0 * 1024.0))
    }
}

fn utc_day_number(ms: i64) -> i64 {
    ms.div_euclid(86_400_000)
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    (y as i32, m, d)
}

fn month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

/// Formats a day separator label relative to `now_ms`.
pub fn format_chat_day(ms: i64, now_ms: i64) -> String {
    let diff = utc_day_number(now_ms) - utc_day_number(ms);
    if diff == 0 {
        return "Today".to_string();
    }
    if diff == 1 {
        return "Yesterday".to_string();
    }
    let (y, m, d) = civil_from_days(utc_day_number(ms));
    let (ny, _, _) = civil_from_days(utc_day_number(now_ms));
    if y == ny {
        format!("{} {}", month_short(m), d)
    } else {
        format!("{} {}, {}", month_short(m), d, y)
    }
}

/// Formats `HH:MM` UTC clock time for a message timestamp.
pub fn format_chat_time(ms: i64) -> String {
    let secs_in_day = ms.rem_euclid(86_400_000) / 1000;
    let h = secs_in_day / 3600;
    let m = (secs_in_day % 3600) / 60;
    format!("{h:02}:{m:02}")
}

/// Groups chronological messages into day separators and `first`/`last` author runs.
pub fn build_chat_rows(
    messages: &[ChatMessage],
    current_user_id: &str,
    group_window_ms: i64,
    now_ms: i64,
) -> Vec<ChatRow> {
    let mut rows = Vec::with_capacity(messages.len() + 4);
    let mut last_day: Option<i64> = None;

    for (idx, msg) in messages.iter().enumerate() {
        let day = utc_day_number(msg.created_at_ms);
        if last_day != Some(day) {
            rows.push(ChatRow::Day {
                key: format!("day-{day}"),
                label: format_chat_day(msg.created_at_ms, now_ms),
            });
            last_day = Some(day);
        }
        let joins = |other: Option<&ChatMessage>| -> bool {
            let Some(other) = other else {
                return false;
            };
            other.author_id == msg.author_id
                && utc_day_number(other.created_at_ms) == day
                && (other.created_at_ms - msg.created_at_ms).abs() <= group_window_ms
        };
        let prev = idx.checked_sub(1).and_then(|i| messages.get(i));
        let next = messages.get(idx + 1);
        rows.push(ChatRow::Message {
            index: idx,
            mine: msg.author_id.as_ref() == current_user_id,
            first: !joins(prev),
            last: !joins(next),
        });
    }
    rows
}

/// Toggles the current user's reaction on a message's reaction list.
pub fn toggle_chat_reaction(reactions: &mut Vec<ChatReaction>, emoji: &str) {
    if let Some(pos) = reactions.iter().position(|r| r.emoji.as_ref() == emoji) {
        if reactions[pos].mine {
            reactions[pos].count = reactions[pos].count.saturating_sub(1);
            reactions[pos].mine = false;
            if reactions[pos].count == 0 {
                reactions.remove(pos);
            }
        } else {
            reactions[pos].count += 1;
            reactions[pos].mine = true;
        }
    } else {
        reactions.push(ChatReaction::new(emoji.to_string(), 1, true));
    }
}

fn paint_arrow_up(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    let mut pb = PathBuilder::stroke(px(2.0));
    pb.move_to(point(px(cx), px(cy + 4.5)));
    pb.line_to(point(px(cx), px(cy - 4.5)));
    pb.move_to(point(px(cx - 4.0), px(cy - 0.5)));
    pb.line_to(point(px(cx), px(cy - 4.5)));
    pb.line_to(point(px(cx + 4.0), px(cy - 0.5)));
    if let Ok(p) = pb.build() {
        window.paint_path(p, color);
    }
}

fn paint_smile_plus(cx: f32, cy: f32, color: Hsla, window: &mut Window) {
    // Simple circular smile glyph
    let mut pb = PathBuilder::stroke(px(1.5));
    pb.move_to(point(px(cx - 3.5), px(cy + 1.0)));
    pb.line_to(point(px(cx - 1.5), px(cy + 3.0)));
    pb.line_to(point(px(cx + 1.5), px(cy + 3.0)));
    pb.line_to(point(px(cx + 3.5), px(cy + 1.0)));
    if let Ok(p) = pb.build() {
        window.paint_path(p, color);
    }
    let mut plus = PathBuilder::stroke(px(1.5));
    plus.move_to(point(px(cx), px(cy - 5.0)));
    plus.line_to(point(px(cx), px(cy - 1.0)));
    plus.move_to(point(px(cx - 2.0), px(cy - 3.0)));
    plus.line_to(point(px(cx + 2.0), px(cy - 3.0)));
    if let Ok(p) = plus.build() {
        window.paint_path(p, color);
    }
}

type SendCallback = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
type ReactCallback = Rc<dyn Fn(SharedString, SharedString, &mut Window, &mut App)>;
type RetryCallback = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

#[derive(Clone)]
struct ChatThreadInternal {
    picker_for: Option<SharedString>,
    input_state: Entity<InputState>,
}

/// Arc `ChatThread` — grouped chat messages, reactions, read receipts, typing dots, and composer.
#[derive(IntoElement)]
pub struct ChatThread {
    id: ElementId,
    label: SharedString,
    participants: Vec<ChatParticipant>,
    current_user_id: SharedString,
    messages: Vec<ChatMessage>,
    typing_ids: Vec<SharedString>,
    read_by: HashMap<SharedString, SharedString>,
    reactions: Vec<SharedString>,
    placeholder: SharedString,
    composer: bool,
    group_window_ms: i64,
    now_ms: i64,
    height_px: f32,
    on_send: Option<SendCallback>,
    on_react: Option<ReactCallback>,
    on_retry: Option<RetryCallback>,
}

impl ChatThread {
    pub fn new(
        id: impl Into<ElementId>,
        participants: Vec<ChatParticipant>,
        current_user_id: impl Into<SharedString>,
        messages: Vec<ChatMessage>,
    ) -> Self {
        Self {
            id: id.into(),
            label: "Conversation".into(),
            participants,
            current_user_id: current_user_id.into(),
            messages,
            typing_ids: Vec::new(),
            read_by: HashMap::new(),
            reactions: CHAT_DEFAULT_REACTIONS
                .iter()
                .map(|&e| SharedString::from(e))
                .collect(),
            placeholder: "Message".into(),
            composer: true,
            group_window_ms: CHAT_DEFAULT_GROUP_WINDOW_MS,
            now_ms: 1_745_000_000_000,
            height_px: 440.0,
            on_send: None,
            on_react: None,
            on_retry: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn typing(mut self, ids: Vec<SharedString>) -> Self {
        self.typing_ids = ids;
        self
    }

    pub fn read_by(mut self, read_by: HashMap<SharedString, SharedString>) -> Self {
        self.read_by = read_by;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn composer(mut self, enabled: bool) -> Self {
        self.composer = enabled;
        self
    }

    pub fn now_ms(mut self, now_ms: i64) -> Self {
        self.now_ms = now_ms;
        self
    }

    pub fn height(mut self, px_height: f32) -> Self {
        self.height_px = px_height.max(240.0);
        self
    }

    pub fn on_send(mut self, handler: impl Fn(SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_send = Some(Rc::new(handler));
        self
    }

    pub fn on_react(
        mut self,
        handler: impl Fn(SharedString, SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_react = Some(Rc::new(handler));
        self
    }

    pub fn on_retry(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ChatThread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let reduced = is_reduced_motion(cx);
        let placeholder_str = self.placeholder.clone();

        let state = window.use_keyed_state(
            ElementId::Name(format!("arc-chat-thread-state-{:?}", self.id).into()),
            cx,
            |window, cx| {
                let input_state = cx.new(|cx| {
                    InputState::new(window, cx).placeholder(placeholder_str.clone())
                });
                Rc::new(RefCell::new(ChatThreadInternal {
                    picker_for: None,
                    input_state,
                }))
            },
        );
        let shared = state.read(cx).clone();
        let picker_for = shared.borrow().picker_for.clone();
        let input_state = shared.borrow().input_state.clone();

        let people: HashMap<SharedString, ChatParticipant> = self
            .participants
            .iter()
            .map(|p| (p.id.clone(), p.clone()))
            .collect();

        // Build read receipts map: message_id -> Vec<ChatParticipant>
        let mut receipts: HashMap<SharedString, Vec<ChatParticipant>> = HashMap::new();
        let mut furthest_read_idx: isize = -1;
        for (person_id, msg_id) in &self.read_by {
            if person_id == &self.current_user_id {
                continue;
            }
            let Some(who) = people.get(person_id) else {
                continue;
            };
            if let Some((idx, msg)) = self
                .messages
                .iter()
                .enumerate()
                .find(|(_, m)| &m.id == msg_id)
            {
                if &msg.author_id == person_id {
                    continue;
                }
                furthest_read_idx = furthest_read_idx.max(idx as isize);
                receipts
                    .entry(msg_id.clone())
                    .or_default()
                    .push(who.clone());
            }
        }

        let last_mine_idx = self
            .messages
            .iter()
            .rposition(|m| m.author_id == self.current_user_id);

        let rows = build_chat_rows(
            &self.messages,
            self.current_user_id.as_ref(),
            self.group_window_ms,
            self.now_ms,
        );

        let other_bubble_bg = if matches!(theme.mode, arc_tokens::ThemeMode::Dark) {
            theme.colors.surface_raised
        } else {
            theme.colors.surface_muted
        };

        let mut list = div()
            .id(ElementId::Name(
                format!("arc-chat-thread-log-{:?}", self.id).into(),
            ))
            .role(Role::Log)
            .aria_label(self.label)
            .flex_1()
            .overflow_y_scroll()
            .px(px(16.0))
            .py(px(12.0))
            .flex()
            .flex_col()
            .gap(px(2.0));

        for row in rows {
            match row {
                ChatRow::Day { key, label } => {
                    list = list.child(
                        div()
                            .id(ElementId::Name(
                                format!("arc-chat-day-{:?}-{}", self.id, key).into(),
                            ))
                            .w_full()
                            .py(px(8.0))
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .child(div().flex_1().h(px(1.0)).bg(theme.colors.border_subtle))
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(theme.colors.text_muted)
                                    .child(label),
                            )
                            .child(div().flex_1().h(px(1.0)).bg(theme.colors.border_subtle)),
                    );
                }
                ChatRow::Message {
                    index,
                    mine,
                    first,
                    last,
                } => {
                    let msg = &self.messages[index];
                    let author_name = people
                        .get(&msg.author_id)
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| SharedString::from("Unknown"));
                    let msg_id = msg.id.clone();
                    let is_picker_open = picker_for.as_ref() == Some(&msg_id);
                    let seen_by = receipts.get(&msg_id).cloned().unwrap_or_default();
                    let show_status = mine && last_mine_idx == Some(index);
                    let effective_status = match msg.status {
                        ChatMessageStatus::Failed => ChatMessageStatus::Failed,
                        ChatMessageStatus::Sending => ChatMessageStatus::Sending,
                        _ if furthest_read_idx >= index as isize => ChatMessageStatus::Read,
                        other => other,
                    };

                    // Corner radii: inner side tightens to 6px inside a run of messages
                    let r_full = px(18.0);
                    let r_tight = px(6.0);
                    let (r_tl, r_tr, r_bl, r_br) = if mine {
                        (
                            r_full,
                            if first { r_full } else { r_tight },
                            r_full,
                            if last { r_full } else { r_tight },
                        )
                    } else {
                        (
                            if first { r_full } else { r_tight },
                            r_full,
                            if last { r_full } else { r_tight },
                            r_full,
                        )
                    };

                    let mut stack = div()
                        .max_w(px(360.0))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .when(mine, |el| el.items_end())
                        .when(!mine, |el| el.items_start());

                    if first {
                        let mut meta = div()
                            .px(px(10.0))
                            .flex()
                            .items_baseline()
                            .gap(px(6.0));
                        if !mine {
                            meta = meta.child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(theme.colors.text_secondary)
                                    .child(author_name.clone()),
                            );
                        }
                        meta = meta.child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .text_color(theme.colors.text_muted)
                                .child(format_chat_time(msg.created_at_ms)),
                        );
                        stack = stack.child(meta);
                    }

                    // Bubble + attachments
                    let mut parts = div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .when(mine, |el| el.items_end())
                        .when(!mine, |el| el.items_start());

                    for att in &msg.attachments {
                        let chip = div()
                            .px(px(12.0))
                            .py(px(8.0))
                            .rounded(px(14.0))
                            .border_1()
                            .border_color(theme.colors.border)
                            .bg(theme.colors.surface)
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(theme.colors.text_muted)
                                    .child(match att.kind {
                                        ChatAttachmentKind::Image => "IMG",
                                        ChatAttachmentKind::File => "FILE",
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .text_color(theme.colors.foreground)
                                            .child(att.name.clone()),
                                    )
                                    .when_some(att.size_bytes, |el, sz| {
                                        el.child(
                                            div()
                                                .text_size(Typography::TEXT_XS)
                                                .text_color(theme.colors.text_muted)
                                                .child(format_chat_bytes(sz)),
                                        )
                                    }),
                            );
                        parts = parts.child(chip);
                    }

                    if let Some(text) = &msg.text {
                        let bubble = div()
                            .px(px(13.0))
                            .py(px(8.0))
                            .rounded_tl(r_tl)
                            .rounded_tr(r_tr)
                            .rounded_bl(r_bl)
                            .rounded_br(r_br)
                            .bg(if mine { theme.colors.accent } else { other_bubble_bg })
                            .text_color(if mine {
                                theme.colors.accent_foreground
                            } else {
                                theme.colors.foreground
                            })
                            .text_size(Typography::TEXT_SM)
                            .opacity(if msg.status == ChatMessageStatus::Failed {
                                0.6
                            } else {
                                1.0
                            })
                            .child(text.clone());
                        parts = parts.child(bubble);
                    }

                    // Reaction trigger button beside the bubble
                    let shared_toggle = shared.clone();
                    let msg_id_toggle = msg_id.clone();
                    let smile_color = if is_picker_open {
                        theme.colors.foreground
                    } else {
                        theme.colors.text_muted
                    };
                    let react_btn = div()
                        .id(ElementId::Name(
                            format!("arc-chat-react-btn-{:?}-{}", self.id, msg_id).into(),
                        ))
                        .role(Role::Button)
                        .aria_label("Add reaction")
                        .w(px(26.0))
                        .h(px(26.0))
                        .rounded(Radii::PILL)
                        .when(is_picker_open, |el| el.bg(theme.colors.surface_muted))
                        .hover(|s| s.bg(theme.colors.surface_muted))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .on_mouse_down(MouseButton::Left, move |_, window, _| {
                            let mut st = shared_toggle.borrow_mut();
                            if st.picker_for.as_ref() == Some(&msg_id_toggle) {
                                st.picker_for = None;
                            } else {
                                st.picker_for = Some(msg_id_toggle.clone());
                            }
                            window.refresh();
                        })
                        .child(
                            canvas(
                                |b, _, _| b,
                                move |b, _, window, _| {
                                    let cx = f32::from(b.origin.x) + f32::from(b.size.width) * 0.5;
                                    let cy = f32::from(b.origin.y) + f32::from(b.size.height) * 0.5;
                                    paint_smile_plus(cx, cy, smile_color, window);
                                },
                            )
                            .w(px(14.0))
                            .h(px(14.0)),
                        );

                    let line = if mine {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(react_btn)
                            .child(parts)
                    } else {
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(parts)
                            .child(react_btn)
                    };
                    stack = stack.child(line);

                    // Inline emoji picker popover strip when open for this message
                    if is_picker_open {
                        let mut picker_strip = div()
                            .p(px(4.0))
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(theme.colors.border)
                            .bg(theme.colors.surface_raised)
                            .shadow(Shadows::floating(theme.mode))
                            .flex()
                            .items_center()
                            .gap(px(2.0));

                        for emoji in &self.reactions {
                            let emoji_val = emoji.clone();
                            let msg_id_pick = msg_id.clone();
                            let on_react = self.on_react.clone();
                            let shared_pick = shared.clone();
                            picker_strip = picker_strip.child(
                                div()
                                    .id(ElementId::Name(
                                        format!(
                                            "arc-chat-pick-{:?}-{}-{}",
                                            self.id, msg_id, emoji
                                        )
                                        .into(),
                                    ))
                                    .role(Role::Button)
                                    .w(px(30.0))
                                    .h(px(30.0))
                                    .rounded(Radii::PILL)
                                    .hover(|s| s.bg(theme.colors.surface_muted))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(16.0))
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        shared_pick.borrow_mut().picker_for = None;
                                        if let Some(cb) = &on_react {
                                            cb(msg_id_pick.clone(), emoji_val.clone(), window, cx);
                                        }
                                        window.refresh();
                                    })
                                    .child(emoji.clone()),
                            );
                        }
                        stack = stack.child(picker_strip);
                    }

                    // Existing reaction pills
                    if !msg.reactions.is_empty() {
                        let mut reaction_row = div()
                            .flex()
                            .flex_wrap()
                            .gap(px(4.0))
                            .when(mine, |el| el.justify_end());

                        for reaction in &msg.reactions {
                            let border_c = if reaction.mine {
                                oklab_mix(theme.colors.border_subtle, theme.colors.accent, 0.35)
                            } else {
                                theme.colors.border_subtle
                            };
                            let bg_c = if reaction.mine {
                                oklab_mix(theme.colors.surface, theme.colors.accent, 0.10)
                            } else {
                                theme.colors.surface
                            };
                            let on_react = self.on_react.clone();
                            let msg_id_r = msg_id.clone();
                            let emoji_r = reaction.emoji.clone();
                            reaction_row = reaction_row.child(
                                div()
                                    .id(ElementId::Name(
                                        format!(
                                            "arc-chat-rx-{:?}-{}-{}",
                                            self.id, msg_id, reaction.emoji
                                        )
                                        .into(),
                                    ))
                                    .role(Role::Button)
                                    .h(px(24.0))
                                    .pl(px(7.0))
                                    .pr(px(8.0))
                                    .rounded(Radii::PILL)
                                    .border_1()
                                    .border_color(border_c)
                                    .bg(bg_c)
                                    .hover(|s| s.border_color(theme.colors.border_strong))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(if reaction.mine {
                                        theme.colors.foreground
                                    } else {
                                        theme.colors.text_secondary
                                    })
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        if let Some(cb) = &on_react {
                                            cb(msg_id_r.clone(), emoji_r.clone(), window, cx);
                                        }
                                    })
                                    .child(reaction.emoji.clone())
                                    .child(reaction.count.to_string()),
                            );
                        }
                        stack = stack.child(reaction_row);
                    }

                    // Delivery status & read receipt avatars
                    if show_status || !seen_by.is_empty() {
                        let mut receipt_row = div()
                            .px(px(6.0))
                            .flex()
                            .items_center()
                            .gap(px(6.0));

                        if show_status {
                            let status_label = match effective_status {
                                ChatMessageStatus::Sending => "Sending",
                                ChatMessageStatus::Sent => "Sent",
                                ChatMessageStatus::Delivered => "Delivered",
                                ChatMessageStatus::Read => "Read",
                                ChatMessageStatus::Failed => "Not delivered",
                            };
                            receipt_row = receipt_row.child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(if effective_status == ChatMessageStatus::Failed {
                                        theme.colors.danger
                                    } else {
                                        theme.colors.text_muted
                                    })
                                    .child(status_label),
                            );
                            if effective_status == ChatMessageStatus::Failed {
                                if let Some(on_retry) = self.on_retry.clone() {
                                    let msg_id_retry = msg_id.clone();
                                    receipt_row = receipt_row.child(
                                        div()
                                            .id(ElementId::Name(
                                                format!(
                                                    "arc-chat-retry-{:?}-{}",
                                                    self.id, msg_id
                                                )
                                                .into(),
                                            ))
                                            .role(Role::Button)
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(Radii::PILL)
                                            .border_1()
                                            .border_color(theme.colors.border)
                                            .bg(theme.colors.surface)
                                            .hover(|s| s.bg(theme.colors.surface_muted))
                                            .cursor_pointer()
                                            .text_size(Typography::TEXT_XS)
                                            .text_color(theme.colors.foreground)
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                move |_, window, cx| {
                                                    on_retry(msg_id_retry.clone(), window, cx);
                                                },
                                            )
                                            .child("Retry"),
                                    );
                                }
                            }
                        }

                        if !seen_by.is_empty() {
                            let mut readers = div().flex().items_center();
                            for reader in &seen_by {
                                readers = readers.child(
                                    div()
                                        .w(px(16.0))
                                        .h(px(16.0))
                                        .rounded(Radii::PILL)
                                        .bg(theme.colors.surface_muted)
                                        .border_1()
                                        .border_color(theme.colors.surface)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(8.0))
                                        .text_color(theme.colors.text_secondary)
                                        .child(initials_for(reader.name.as_ref())),
                                );
                            }
                            receipt_row = receipt_row.child(readers);
                        }

                        stack = stack.child(receipt_row);
                    }

                    // Row container with left avatar gutter for other participants
                    let mut row_el = div()
                        .w_full()
                        .mt(px(if first { 12.0 } else { 2.0 }))
                        .flex()
                        .items_end()
                        .gap(px(8.0))
                        .when(mine, |el| el.justify_end());

                    if !mine {
                        let gutter = if last {
                            div()
                                .w(px(28.0))
                                .h(px(28.0))
                                .flex_shrink_0()
                                .rounded(Radii::PILL)
                                .bg(theme.colors.surface_muted)
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.0))
                                .text_color(theme.colors.text_secondary)
                                .child(initials_for(author_name.as_ref()))
                        } else {
                            div().w(px(28.0)).flex_shrink_0()
                        };
                        row_el = row_el.child(gutter);
                    }

                    row_el = row_el.child(stack);
                    list = list.child(row_el);
                }
            }
        }

        // Typing indicator row with 3 breathing dots
        let typers: Vec<&ChatParticipant> = self
            .typing_ids
            .iter()
            .filter(|id| *id != &self.current_user_id)
            .filter_map(|id| people.get(id))
            .collect();
        if let Some(first_typer) = typers.first() {
            let phase_s = motion_now(cx);
            if !reduced {
                window.request_animation_frame();
            }
            let mut dots = div().flex().items_center().gap(px(4.0));
            for i in 0..3 {
                let (alpha, dy) = if reduced {
                    (0.6, 0.0)
                } else {
                    let t = ((phase_s - i as f64 * 0.16).rem_euclid(1.2) / 1.2) as f32;
                    let wave = if t < 0.6 {
                        (t / 0.6 * std::f32::consts::PI).sin()
                    } else {
                        0.0
                    };
                    (0.35 + 0.65 * wave, -3.0 * wave)
                };
                dots = dots.child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .mt(px(dy))
                        .rounded(Radii::PILL)
                        .bg(theme.colors.text_muted)
                        .opacity(alpha),
                );
            }
            list = list.child(
                div()
                    .mt(px(10.0))
                    .flex()
                    .items_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(Radii::PILL)
                            .bg(theme.colors.surface_muted)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(11.0))
                            .text_color(theme.colors.text_secondary)
                            .child(initials_for(first_typer.name.as_ref())),
                    )
                    .child(
                        div()
                            .h(px(34.0))
                            .px(px(14.0))
                            .rounded(px(18.0))
                            .bg(other_bubble_bg)
                            .flex()
                            .items_center()
                            .child(dots),
                    ),
            );
        }

        let mut root = div()
            .id(self.id.clone())
            .w_full()
            .h(px(self.height_px))
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.surface)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(list);

        // Composer bar
        if self.composer {
            let current_text = input_state.read(cx).value().to_string();
            let ready = !current_text.trim().is_empty();
            let send_action = {
                let input_st = input_state.clone();
                let on_send = self.on_send.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| {
                    let raw = input_st.read(cx).value().to_string();
                    let trimmed = raw.trim().to_string();
                    if trimmed.is_empty() {
                        return;
                    }
                    input_st.update(cx, |state, cx| {
                        state.set_value("", window, cx);
                    });
                    if let Some(cb) = &on_send {
                        cb(SharedString::from(trimmed), window, cx);
                    }
                })
            };

            let send_on_click = send_action.clone();
            let send_on_key = send_action.clone();
            let arrow_color = if ready {
                theme.colors.accent_foreground
            } else {
                theme.colors.text_muted
            };

            let composer_box = div()
                .w_full()
                .px(px(12.0))
                .py(px(10.0))
                .border_t_1()
                .border_color(theme.colors.border_subtle)
                .child(
                    div()
                        .w_full()
                        .min_h(px(36.0))
                        .pl(px(12.0))
                        .pr(px(5.0))
                        .py(px(4.0))
                        .rounded(Radii::PANEL)
                        .border_1()
                        .border_color(theme.colors.border)
                        .bg(theme.colors.surface)
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                            if event.keystroke.key == "enter" && !event.keystroke.modifiers.shift {
                                send_on_key(window, cx);
                            }
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(KitInput::new(&input_state).appearance(false)),
                        )
                        .child(
                            div()
                                .id(ElementId::Name(
                                    format!("arc-chat-send-{:?}", self.id).into(),
                                ))
                                .role(Role::Button)
                                .aria_label("Send")
                                .w(px(32.0))
                                .h(px(32.0))
                                .rounded(Radii::PILL)
                                .bg(if ready {
                                    theme.colors.accent
                                } else {
                                    gpui_kit::hsla(0.0, 0.0, 0.0, 0.0)
                                })
                                .when(ready, |el| el.cursor_pointer())
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    send_on_click(window, cx);
                                })
                                .child(
                                    canvas(
                                        |b, _, _| b,
                                        move |b, _, window, _| {
                                            let cx = f32::from(b.origin.x)
                                                + f32::from(b.size.width) * 0.5;
                                            let cy = f32::from(b.origin.y)
                                                + f32::from(b.size.height) * 0.5;
                                            paint_arrow_up(cx, cy, arrow_color, window);
                                        },
                                    )
                                    .w(px(16.0))
                                    .h(px(16.0)),
                                ),
                        ),
                );
            root = root.child(composer_box);
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_thread_grouping_bytes_and_reactions() {
        assert_eq!(format_chat_bytes(512), "512 B");
        assert_eq!(format_chat_bytes(2048), "2 KB");
        assert_eq!(format_chat_bytes(2_621_440), "2.5 MB");

        let now = 1_745_000_000_000_i64;
        let msgs = vec![
            ChatMessage::new("m1", "a", "Hello", now - 120_000),
            ChatMessage::new("m2", "a", "Second line", now - 60_000),
            ChatMessage::new("m3", "me", "Got it", now - 10_000),
        ];
        let rows = build_chat_rows(&msgs, "me", CHAT_DEFAULT_GROUP_WINDOW_MS, now);
        assert_eq!(rows.len(), 4); // 1 day + 3 messages
        assert!(matches!(rows[0], ChatRow::Day { .. }));
        assert_eq!(
            rows[1],
            ChatRow::Message {
                index: 0,
                mine: false,
                first: true,
                last: false,
            }
        );
        assert_eq!(
            rows[2],
            ChatRow::Message {
                index: 1,
                mine: false,
                first: false,
                last: true,
            }
        );
        assert_eq!(
            rows[3],
            ChatRow::Message {
                index: 2,
                mine: true,
                first: true,
                last: true,
            }
        );

        let mut rx = Vec::new();
        toggle_chat_reaction(&mut rx, "👍");
        assert_eq!(rx.len(), 1);
        assert_eq!(rx[0].count, 1);
        assert!(rx[0].mine);
        toggle_chat_reaction(&mut rx, "👍");
        assert!(rx.is_empty());
    }
}
