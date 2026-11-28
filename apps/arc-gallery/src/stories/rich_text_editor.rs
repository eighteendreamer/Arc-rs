//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `rich-text-editor`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{RichTextEditor, RichTextHistoryState, RichTextValue, rich_text_value_from_markdown};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DOC: ComponentDoc = ComponentDoc {
    id: "rich-text-editor",
    stage: "P4",
    registry_id: "rich-text-editor",
    name: Bilingual::new("富文本编辑器 Rich text editor", "Rich text editor"),
    description: Bilingual::new(
        "轻量无第三方依赖的 Markdown + HTML 富文本编辑器：内置双向 `markdown_to_html` / `html_to_markdown` 转换与链接安全归一化，配备在“格式工具栏”与“链接编辑栏”之间切换的双面工具栏、支持 9 种块类型的 `/` 斜杠命令面板以及 300 步独立撤销/重做栈。",
        "A lightweight dependency-free Markdown + HTML rich text editor: features bidirectional `markdown_to_html` / `html_to_markdown` converters, URL normalization, a two-face toolbar that switches between formatting tools and link editing, a `/` slash block menu across 9 block types, and a 300-step undo/redo history stack.",
    ),
    preview_code: r#"RichTextEditor::new("release-notes")
    .aria_label("Release notes editor")
    .placeholder("Start writing")
    .block_hint("Type / for blocks")
    .on_change(cx.listener(|this, value: &RichTextValue, _, cx| {
        this.value = value.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "评论、发布说明、文档片段等需要标题、列表、引用、代码块与行内标记并同时输出 HTML 与 Markdown 的场景。",
            "Comments, release notes, and documentation fields that need headings, lists, quotes, code blocks, and inline marks with both HTML and Markdown output.",
        ),
        Bilingual::new(
            "需要 `/` 斜杠块菜单与工具栏快捷格式化时。",
            "When a `/` slash block picker and two-face formatting toolbar streamline authoring.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "纯文本多行输入请使用 `Textarea`；带 `@/#` 结构化提及时请使用 `MentionInput`。",
        "Use `Textarea` for plain multi-line text, or `MentionInput` for structured `@/#` mentions.",
    )],
    usage_intro: Bilingual::new(
        "使用 `RichTextEditor::new(id)` 创建编辑器，通过 `.default_markdown(...)` 设定初始文档，并在 `on_change` 中同时获取 `html`、`markdown`、`text` 与 `empty`。",
        "Build with `RichTextEditor::new(id)`, seed content via `.default_markdown(...)`, and subscribe to `on_change` for `{ html, markdown, text, empty }`.",
    ),
    usage_code: r##"use arc_ui::{RichTextEditor, markdown_to_html, html_to_markdown};

let html = markdown_to_html("# Hello **Arc**");
assert_eq!(html_to_markdown(&html), "# Hello **Arc**");

RichTextEditor::new("doc-editor")
    .default_markdown("# Heading\n\nWrite something **bold**.");"##,
    api_props: &[
        ApiPropDoc {
            name: "default_markdown",
            ty: "SharedString",
            default: "内置示例文档",
            description: Bilingual::new(
                "初始 Markdown 内容（自动解析为结构化块与规范 HTML）。",
                "Initial Markdown content parsed into structured blocks and canonical HTML.",
            ),
        },
        ApiPropDoc {
            name: "placeholder / block_hint",
            ty: "SharedString",
            default: "\"Start writing\" / \"Type / for blocks\"",
            description: Bilingual::new(
                "空文档占位提示与底部 `/` 块命令提示语。",
                "Empty document placeholder and `/` slash command hint.",
            ),
        },
        ApiPropDoc {
            name: "read_only",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "只读模式下禁用所有格式化工具栏按钮与快捷键。",
                "Disables formatting controls and keyboard mutations when true.",
            ),
        },
        ApiPropDoc {
            name: "on_change / on_history_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "内容更新时回调 `&RichTextValue`，历史栈更新时回调 `&RichTextHistoryState`。",
                "Emits `&RichTextValue` on document edits and `&RichTextHistoryState` on undo/redo transitions.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Ctrl+B / ⌘B, Ctrl+I / ⌘I",
            action: Bilingual::new(
                "切换加粗或斜体行内标记。",
                "Toggles bold or italic inline mark.",
            ),
        },
        KeyBindingDoc {
            key: "/",
            action: Bilingual::new(
                "打开或关闭 9 项块类型斜杠菜单。",
                "Opens or closes the 9-item slash block menu.",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl+Z / ⌘Z, Ctrl+Shift+Z / ⌘⇧Z",
            action: Bilingual::new(
                "在 300 步历史栈中撤销或重做。",
                "Undoes or redoes across the 300-step history stack.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "关闭斜杠菜单或从链接面板返回格式工具栏。",
                "Closes the slash menu or returns from the link face.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "工具栏带 `Role::Toolbar`，斜杠菜单带 `Role::ListBox`，编辑区域带 `Role::Group` 与可配置 `aria_label`。",
            "The toolbar exposes `Role::Toolbar`, the slash menu exposes `Role::ListBox`, and the surface exposes `Role::Group`.",
        ),
        Bilingual::new(
            "所有行内标记、块类型与链接按钮均具备明确的无障碍名称。",
            "Every inline mark, block shortcut, and link action button carries an explicit accessibility label.",
        ),
    ],
    motion: &[Bilingual::new(
        "工具栏双面切换对标 `RICH_TEXT_TOOLBAR_MORPH_SPRING`（`0.28s, bounce = 0.12`），斜杠高亮对标 `RICH_TEXT_GLIDE_SPRING`（`0.30s, bounce = 0`）。",
        "Toolbar face transitions align with `RICH_TEXT_TOOLBAR_MORPH_SPRING` (`0.28s, bounce = 0.12`) and slash highlight with `RICH_TEXT_GLIDE_SPRING` (`0.30s, bounce = 0`).",
    )],
    responsive: &[Bilingual::new(
        "工具栏支持自动折行，窄容器下保持行内标记与 `/ Blocks` 入口可用。",
        "The toolbar wraps gracefully on narrow widths while keeping inline marks and `/ Blocks` accessible.",
    )],
    performance: &[Bilingual::new(
        "`markdown_to_html` 与 `html_to_markdown` 为零正则依赖的线性扫描转换器，历史快照上限 300 条。",
        "`markdown_to_html` and `html_to_markdown` are zero-regex linear scanners with history capped at 300 snapshots.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/rich-text-editor/rich-text-editor.tsx`；按方案 §5 基于 GPUI 桌面能力裁剪的差异记录在 `crates/arc-ui/src/inputs/rich_text_editor.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/rich-text-editor/rich-text-editor.tsx`; desktop GPUI adaptation details per plan §5 are documented in `crates/arc-ui/src/inputs/rich_text_editor.rs`.",
    )],
};

pub struct RichTextEditorStory {
    value: RichTextValue,
    history: RichTextHistoryState,
}

impl RichTextEditorStory {
    pub fn new() -> Self {
        let seed = "# Quarterly Design Review\n\nEvery motion in **Arc** carries a single coherent velocity from press to settle.\n\n> Keep transitions honest and interruptible.\n\n- Zero hardcoded colors or spring magic numbers\n- Bilateral `HTML` and `Markdown` output";
        Self {
            value: rich_text_value_from_markdown(seed),
            history: RichTextHistoryState {
                can_undo: false,
                can_redo: false,
            },
        }
    }
}

impl Render for RichTextEditorStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let colors = cx.arc_theme().colors;

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                RichTextEditor::new("story-rich-text-editor")
                    .aria_label(locale.text("富文本编辑器", "Rich text editor"))
                    .placeholder(locale.text("开始输入…", "Start writing"))
                    .block_hint(locale.text(
                        "点击工具栏或按 / 插入块",
                        "Click toolbar or press / for blocks",
                    ))
                    .on_change(cx.listener(|this, val: &RichTextValue, _, cx| {
                        this.value = val.clone();
                        cx.notify();
                    }))
                    .on_history_change(cx.listener(|this, h: &RichTextHistoryState, _, cx| {
                        this.history = *h;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .w_full()
                    .p(Spacing::S3)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.text_secondary)
                            .child(SharedString::from(format!(
                                "{} (can_undo: {}, can_redo: {})",
                                locale.text(
                                    "实时 Markdown / HTML 输出预览",
                                    "Live Markdown / HTML output"
                                ),
                                self.history.can_undo,
                                self.history.can_redo
                            ))),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .truncate()
                            .child(self.value.html.clone()),
                    ),
            );

        ComponentDocPage::new(&DOC, preview).into_any_element()
    }
}
