//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `mention-input`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{MentionChannel, MentionInput, MentionPerson, MentionValue, mention_find_trigger};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const MENTION_DOC: ComponentDoc = ComponentDoc {
    id: "mention-input",
    stage: "P4",
    registry_id: "mention-input",
    name: Bilingual::new("提及输入框 Mention input", "Mention input"),
    description: Bilingual::new(
        "带 `@` 人员和 `#` 频道提及的输入框：键入触发符（空白或开括号后）打开按「前缀 > 词首 > 子串 > 元数据」排序的建议列表（`max_suggestions` 封顶）；方向键循环、Enter/Tab 选中、Escape 暂时关闭；选中后触发查询被替换为 `@Name ` 并记录一条带字符偏移的结构化提及——`mention_reconcile` 随编辑移动提及并丢弃被触及的提及，值以纯文本 + 提及数组输出，可直接存储或通知。",
        "A field with `@` people and `#` channel mentions: typing a trigger (after whitespace or openers) opens a suggestion list ranked prefix > word-start > substring > meta and capped at `max_suggestions`; ArrowUp/Down walk it, Enter/Tab choose, Escape dismisses; choosing replaces the trigger query with `@Name ` and records a structured mention with character offsets — `mention_reconcile` moves mentions along with edits and drops touched ones, and the value outputs as plain text plus a mentions array ready to store or notify.",
    ),
    preview_code: r#"MentionInput::new("composer", "Message")
    .people(people.iter().cloned())
    .channels(channels.iter().cloned())
    .submit_on_enter(true)
    .placeholder("Type @ to mention someone")
    .on_change(cx.listener(|this, value: &MentionValue, _, cx| {
        this.value = value.clone();
        cx.notify();
    }))
    .on_mention_add(cx.listener(|this, mention: &Mention, _, cx| {
        this.mentions.push(mention.clone());
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "聊天、协作文档、任务分配等需要 @ 人或 # 频道的输入场景。",
            "Chats, collaborative docs, and task assignments that mention people or channels.",
        ),
        Bilingual::new(
            "值需要以「纯文本 + 结构化提及（偏移量）」形式存储时。",
            "When the value must store as plain text plus structured mentions with offsets.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "不需要提及的普通多行输入用 `Textarea`。",
        "Plain multi-line input belongs to `Textarea`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `MentionInput::new(id, label)` 创建；`.people(...)` / `.channels(...)` 提供候选；`on_change` 回传 `&MentionValue`。",
        "Build with `MentionInput::new(id, label)`; `.people(...)` / `.channels(...)` feed the candidates; `on_change` emits `&MentionValue`.",
    ),
    usage_code: r#"use arc_ui::{MentionInput, MentionPerson};

MentionInput::new("chat-box", "Message")
    .people([
        MentionPerson::new("u1", "Ada Lovelace").role("Engineer"),
        MentionPerson::new("u2", "Grace Hopper").role("Rear Admiral"),
    ])
    .submit_on_enter(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<MentionValue> / MentionValue",
            default: "None / 空",
            description: Bilingual::new(
                "受控/非受控值（text + mentions 偏移数组）。",
                "The controlled/uncontrolled value (text + mention offsets).",
            ),
        },
        ApiPropDoc {
            name: "people / channels",
            ty: "Vec<MentionPerson> / Vec<MentionChannel>",
            default: "[] / []",
            description: Bilingual::new(
                "`@` 与 `#` 的候选；留空即关闭对应触发符。",
                "Candidates for `@` and `#`; leaving one out disables its trigger.",
            ),
        },
        ApiPropDoc {
            name: "submit_on_enter / max_suggestions",
            ty: "bool / usize",
            default: "false / 6",
            description: Bilingual::new(
                "Enter 提交（Shift+Enter 换行）与建议数量上限。",
                "Enter submits (Shift+Enter adds a line) and the suggestion cap.",
            ),
        },
        ApiPropDoc {
            name: "on_change / on_mention_add / on_submit",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "值变化、提及添加与提交回调。",
                "Value-change, mention-add, and submit callbacks.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "@ / #",
            action: Bilingual::new(
                "空白或开括号后键入即打开对应建议列表。",
                "Typing after whitespace/openers opens the matching suggestion list.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new("循环移动建议高亮。", "Wraps the suggestion highlight."),
        },
        KeyBindingDoc {
            key: "Enter / Tab",
            action: Bilingual::new(
                "选中建议并插入提及 token。",
                "Picks the suggestion and inserts the mention token.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "暂时关闭列表；句子继续时重新打开。",
                "Dismisses the list; a continuing sentence reopens it.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "建议列表声明 `Role::ListBox`，每个建议声明 `Role::ListBoxOption` 与 `aria_selected`。",
            "The suggestion list exposes `Role::ListBox`, and each suggestion `Role::ListBoxOption` with `aria_selected`.",
        ),
        Bilingual::new(
            "减弱动画模式下建议列表瞬移展开，仅保留透明度过渡。",
            "Under reduced motion, the suggestion list jumps open and keeps opacity transitions only.",
        ),
    ],
    motion: &[Bilingual::new(
        "建议列表在字段下方以浮层展开（`fast` 透明度），高亮行随指针滑移；选中后 `@Name ` 即时替换触发查询。",
        "The suggestion list unfolds below the field as an overlay (`fast` opacity) with a sliding highlight row; choosing replaces the trigger query with `@Name ` immediately.",
    )],
    responsive: &[Bilingual::new(
        "建议浮层固定 272px 宽、`max_suggestions` 封顶；字段占满可用宽度（或 `.width(...)` 固定）。",
        "The popover is a fixed 272px wide and capped at `max_suggestions`; the field fills the available width (or a fixed `.width(...)`).",
    )],
    performance: &[Bilingual::new(
        "触发检测向后扫描至多 48 个字符；提及调和为一次线性扫描；浮层走 deferred（priority 25）。",
        "Trigger detection scans back at most 48 characters; mention reconciliation is a single linear pass; the popover renders through a deferred overlay (priority 25).",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/mention-input/mention-input.tsx`；已知差异见 `crates/arc-ui/src/inputs/mention_input.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/mention-input/mention-input.tsx`; known deviations in the `crates/arc-ui/src/inputs/mention_input.rs` header.",
    )],
};

pub struct MentionInputStory {
    value: MentionValue,
}

impl MentionInputStory {
    pub fn new() -> Self {
        Self {
            value: MentionValue::default(),
        }
    }
}

impl Render for MentionInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let _value = self.value.clone();

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).child(
            div().w(px(480.0)).child(
                MentionInput::new(
                    "story-mention-input",
                    locale.text("消息（@ 人员 / # 频道）", "Message (@ people / # channels)"),
                )
                .people([
                    MentionPerson::new("u1", "Ada Lovelace").role("Engineer"),
                    MentionPerson::new("u2", "Grace Hopper").role("Rear Admiral"),
                    MentionPerson::new("u3", "Alan Turing").role("Mathematician"),
                ])
                .channels([
                    MentionChannel::new("c1", "general").description("Company-wide"),
                    MentionChannel::new("c2", "engineering").description("Builds & ships"),
                ])
                .submit_on_enter(true)
                .placeholder(locale.text(
                    "输入 @ 提及人员，# 提及频道",
                    "Type @ to mention someone, # for channels",
                ))
                .on_change(cx.listener(|this, value: &MentionValue, _, cx| {
                    this.value = value.clone();
                    cx.notify();
                })),
            ),
        );

        let _ = mention_find_trigger;
        ComponentDocPage::new(&MENTION_DOC, preview).into_any_element()
    }
}
