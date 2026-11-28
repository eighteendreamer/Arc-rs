//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `shortcut-recorder`.

use arc_tokens::{ActiveArcLocale as _, Spacing, Typography};
use arc_ui::{
    ShortcutBinding, ShortcutPlatform, ShortcutRecorder, format_shortcut, normalize_shortcut,
    shortcut_tokens,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const REC_DOC: ComponentDoc = ComponentDoc {
    id: "shortcut-recorder",
    stage: "P4",
    registry_id: "shortcut-recorder",
    name: Bilingual::new("快捷键录制 Shortcut recorder", "Shortcut recorder"),
    description: Bilingual::new(
        "录制键盘快捷键的字段：点击后按键组合——已占用的组合先询问再占用（\"Use anyway\" / \"Cancel\"），浏览器/系统保留组合（⌘W、⌘C…）默认也询问；Escape 取消、Backspace 清空、重置按钮恢复默认；键帽随平台显示（Mac 为 ⌘，其他为 Ctrl），修饰键按固定顺序排列；`require_modifier` 默认拒绝无修饰键的裸键（功能键除外）并给出提示。",
        "A field that records a keyboard shortcut: click it, then press a combination — one already taken asks before taking (\"Use anyway\" / \"Cancel\"), and browser/system-reserved combos (⌘W, ⌘C…) ask by default; Escape cancels, Backspace clears, and a reset button restores the default; key caps follow the platform (⌘ on a Mac, Ctrl elsewhere) with modifiers in a fixed order; `require_modifier` rejects bare keys by default (function keys excepted) with a hint.",
    ),
    preview_code: r#"ShortcutRecorder::new("record-shortcut", "Global shortcut")
    .placeholder("Record shortcut")
    .require_modifier(true)
    .warn_reserved(true)
    .bindings(vec![ShortcutBinding::new("mod+k", "Command menu")])
    .value(shortcut)
    .on_value_change(cx.listener(|this, value: &Option<SharedString>, _, cx| {
        this.shortcut = value.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "设置页里为命令录制快捷键——冲突处理与重置都内置。",
            "Settings pages that record a command shortcut — conflict handling and reset are built in.",
        ),
        Bilingual::new(
            "需要平台正确的键帽显示（⌘/Ctrl）时。",
            "When platform-correct key caps (⌘/Ctrl) matter.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "只展示快捷键不录制时用键帽文本（见 format_shortcut）。",
        "Displaying a shortcut without recording uses key-cap text (see format_shortcut).",
    )],
    usage_intro: Bilingual::new(
        "通过 `ShortcutRecorder::new(id, label)` 创建；`.value(Option<SharedString>)` 受控；`on_value_change` 回传新组合（`None` 表示清空）。",
        "Build with `ShortcutRecorder::new(id, label)`; `.value(Option<SharedString>)` controls it; `on_value_change` emits the new combo (`None` means cleared).",
    ),
    usage_code: r#"use arc_ui::{ShortcutRecorder, ShortcutBinding, ShortcutPlatform};

ShortcutRecorder::new("toggle-sidebar", "Toggle sidebar")
    .default_value(Some("mod+b".into()))
    .bindings([ShortcutBinding::new("mod+b", "Bold")])
    .platform(ShortcutPlatform::Mac)"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SharedString> / Option<SharedString>",
            default: "None / None",
            description: Bilingual::new(
                "受控/非受控快捷键（`\"mod+shift+k\"` 形式）。",
                "The controlled/uncontrolled shortcut (a `\"mod+shift+k\"` string).",
            ),
        },
        ApiPropDoc {
            name: "reset_value",
            ty: "Option<SharedString>",
            default: "default_value",
            description: Bilingual::new(
                "重置按钮恢复到的组合。",
                "What the reset button restores.",
            ),
        },
        ApiPropDoc {
            name: "bindings / warn_reserved",
            ty: "Vec<ShortcutBinding> / bool",
            default: "[] / true",
            description: Bilingual::new(
                "已占用组合与保留组合询问开关；冲突先询问再占用。",
                "Taken bindings and the reserved-combo ask; conflicts confirm before taking.",
            ),
        },
        ApiPropDoc {
            name: "require_modifier / platform",
            ty: "bool / ShortcutPlatform",
            default: "true / 按环境",
            description: Bilingual::new(
                "拒绝无修饰键的裸键（功能键除外）与键帽显示平台。",
                "Rejecting bare keys (function keys excepted) and the key-cap platform.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "提交组合或清空时回传 `&Option<SharedString>`。",
                "Emits `&Option<SharedString>` on commit or clear.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "组合（如 Ctrl+Shift+K）",
            action: Bilingual::new(
                "录制为快捷键；无修饰键时提示 \"Include Ctrl or Alt\"。",
                "Records as the shortcut; bare keys hint \"Include Ctrl or Alt\".",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("取消录制。", "Cancels recording."),
        },
        KeyBindingDoc {
            key: "Backspace / Delete",
            action: Bilingual::new(
                "录制中清空；空闲时清空当前值。",
                "Clears while recording; clears the current value when idle.",
            ),
        },
        KeyBindingDoc {
            key: "Tab",
            action: Bilingual::new(
                "停止录制并让焦点走默认顺序。",
                "Stops recording and lets focus move on.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "录制按钮带 \"Recording\" / 口述形式的 `aria_label`（如 \"Control Shift K\"）；冲突消息与 Use anyway / Cancel 均为可聚焦按钮。",
            "The record button carries an `aria_label` of \"Recording\" or the spoken form (\"Control Shift K\"); the conflict message and Use anyway / Cancel are focusable buttons.",
        ),
        Bilingual::new(
            "减弱动画模式下键帽与消息瞬移出现。",
            "Under reduced motion, key caps and messages appear instantly.",
        ),
    ],
    motion: &[Bilingual::new(
        "键帽以 `spring.snappy` 弹入（自 0.72 缩放 + 4px 升起 + 模糊锐化）；录制中键帽点亮（surface_muted）；冲突时键帽描边变为 warning 色。",
        "Key caps pop in on `spring.snappy` (from 0.72 scale + 4px rise + blur sharpen); while recording they light up (surface_muted); a conflict turns their border warning-colored.",
    )],
    responsive: &[Bilingual::new(
        "录制按钮占满字段宽度；键帽按内容收缩。",
        "The record button fills the field width; key caps shrink to content.",
    )],
    performance: &[Bilingual::new(
        "快捷键归一化与键帽生成为纯字符串运算；无窗口级监听（GPUI 键盘事件即焦点链）。",
        "Normalization and cap generation are pure string work; no window-level listeners (GPUI keyboard events ride the focus chain).",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/shortcut-recorder/shortcut-recorder.tsx`；已知差异见 `crates/arc-ui/src/actions/shortcut_recorder.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/shortcut-recorder/shortcut-recorder.tsx`; known deviations in the `crates/arc-ui/src/actions/shortcut_recorder.rs` header.",
    )],
};

pub struct ShortcutRecorderStory {
    shortcut: Option<SharedString>,
}

impl ShortcutRecorderStory {
    pub fn new() -> Self {
        Self {
            shortcut: Some("mod+shift+p".into()),
        }
    }
}

impl Render for ShortcutRecorderStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let shortcut = self.shortcut.clone();

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).children([
            div().w(px(420.0)).child(
                ShortcutRecorder::new(
                    "story-shortcut-recorder",
                    locale.text(
                        "全局快捷键（冲突先询问）",
                        "Global shortcut (conflicts ask first)",
                    ),
                )
                .placeholder(locale.text("点击后按下组合", "Click, then press a combination"))
                .require_modifier(true)
                .warn_reserved(true)
                .bindings(vec![ShortcutBinding::new("mod+k", "Command menu")])
                .value(shortcut)
                .on_value_change(cx.listener(
                    |this, value: &Option<SharedString>, _, cx| {
                        this.shortcut = value.clone();
                        cx.notify();
                    },
                )),
            ),
            div().w(px(420.0)).child(
                // A read-only cap row for the same shortcut (platform comparison).
                {
                    let (mac_text, _mac_spoken) =
                        format_shortcut("mod+shift+p", ShortcutPlatform::Mac);
                    let (other_text, _other_spoken) =
                        format_shortcut("mod+shift+p", ShortcutPlatform::Other);
                    let caps = shortcut_tokens("mod+shift+p", ShortcutPlatform::Other);
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .text_color(gpui_kit::Hsla::default())
                                .child(SharedString::from(format!(
                                    "{} · Mac: {} · Other: {}",
                                    locale.text("同组合的键帽", "The same combo's caps"),
                                    mac_text,
                                    other_text
                                ))),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(4.0))
                                .children(caps.iter().map(|token| {
                                    div()
                                        .px(px(6.0))
                                        .h(px(24.0))
                                        .flex()
                                        .items_center()
                                        .rounded(px(6.0))
                                        .border_1()
                                        .border_color(gpui_kit::Hsla::default())
                                        .text_size(Typography::TEXT_XS)
                                        .child(token.label.clone())
                                })),
                        )
                },
            ),
        ]);

        let _ = normalize_shortcut;
        ComponentDocPage::new(&REC_DOC, preview).into_any_element()
    }
}
