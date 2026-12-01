//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `code-block`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, CodeBlock};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CODE_BLOCK_DOC: ComponentDoc = ComponentDoc {
    id: "code-block",
    stage: "P6",
    registry_id: "code-block",
    name: Bilingual::new("代码块 Code block", "Code block"),
    description: Bilingual::new(
        "带轻量词法语法高亮、文件名与语言标签、系统剪贴板一键复制（内置 `CopyButton`）及可选长代码折叠条的代码展示容器。内置零依赖词法分析器支持 Rust、TypeScript、JSON、SQL 与 CSS 常见 Token 着色，超出行数上限时在底部显示带弹簧旋转箭头的展开/收起按钮。",
        "A framed source code viewer with lightweight zero-dependency syntax highlighting (Rust, TypeScript, JSON, SQL, CSS), filename + language header, integrated OS clipboard `CopyButton`, and an optional `max_lines` collapse/expand footer with a spring-rotating chevron.",
    ),
    preview_code: r#"CodeBlock::new("snippet", source)
    .filename("tree_table.rs")
    .language("rs")
    .max_lines(8)"#,
    when_to_use: &[
        Bilingual::new(
            "文档示例、API 响应片段、配置模板或终端命令的只读展示与一键复制。",
            "Read-only documentation snippets, API examples, config templates, and copyable commands.",
        ),
        Bilingual::new(
            "代码较长时配合 `.max_lines(n)` 避免占据过多首屏空间，让用户按需展开全文。",
            "Long code listings where `.max_lines(n)` keeps the initial layout compact while preserving full inspection.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "展示结构化嵌套 JSON 并需要按字段折叠与搜索路径时，请使用 `JsonViewer`。",
        "Use `JsonViewer` when inspecting nested JSON payloads that require branch folding, search, and path copying.",
    )],
    usage_intro: Bilingual::new(
        "通过 `CodeBlock::new(id, code)` 传入源码字符串，并链式配置 `.filename(...)`、`.language(...)`、`.max_lines(...)` 与 `.show_line_numbers(bool)`。",
        "Pass raw source into `CodeBlock::new(id, code)` and chain `.filename`, `.language`, `.max_lines`, and `.show_line_numbers`.",
    ),
    usage_code: r#"use arc_ui::CodeBlock;

CodeBlock::new("hello-rs", "pub fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}")
    .filename("lib.rs")
    .language("rs")
    .max_lines(10)"#,
    api_props: &[
        ApiPropDoc {
            name: "code",
            ty: "SharedString",
            default: "required",
            description: Bilingual::new(
                "待展示与复制的原始源代码文本。",
                "Source text displayed and written to the clipboard on Copy.",
            ),
        },
        ApiPropDoc {
            name: "filename / language",
            ty: "Option<SharedString> / SharedString",
            default: "None / \"rs\"",
            description: Bilingual::new(
                "顶栏展示的文件名以及用于高亮规则和语言角标的标识符。",
                "Header filename and language identifier driving tokenization and badge text.",
            ),
        },
        ApiPropDoc {
            name: "max_lines / show_line_numbers",
            ty: "Option<usize> / bool",
            default: "None / true",
            description: Bilingual::new(
                "超过设定行数时自动折叠并显示底部展开栏；控制左侧行号列显示与否。",
                "Collapses long blocks beyond `max_lines` with an expand footer, and toggles the line-number gutter.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab / Enter / Space",
        action: Bilingual::new(
            "聚焦顶部复制按钮执行剪贴板写入并播放手绘勾选确认。",
            "Focuses the integrated Copy button to write source to the clipboard with drawn-check confirmation.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "外层标记 `Role::Region`，所有语法高亮色均基于主题语义色与 Oklab 混色计算，兼顾亮暗双主题可读性。",
        "Uses `Role::Region` and derives all token colors from theme semantic tokens and Oklab mixes for light/dark legibility.",
    )],
    motion: &[Bilingual::new(
        "底部展开栏箭头通过 `0.22s` 临界阻尼弹簧在 `0°` 与 `180°` 间平滑翻转，复制按钮自带 `0.22s` 宽度变形与手绘对勾。",
        "The collapse chevron rotates on a `0.22s` critically damped spring, paired with `CopyButton`'s width morph and self-drawing checkmark.",
    )],
    responsive: &[Bilingual::new(
        "单行内 Token 支持自然折行且左侧固定 `28px` 行号槽，适配任意文档列宽。",
        "Token spans wrap cleanly alongside a fixed `28px` line-number gutter across container widths.",
    )],
    performance: &[Bilingual::new(
        "折叠态仅对可见的前 `max_lines` 行进行词法切分与渲染，长文件初始渲染开销恒定。",
        "When collapsed, only the visible `max_lines` slice is tokenized and laid out.",
    )],
    ai_notes: &[Bilingual::new(
        "配套导出 `tokenize_code_line(line, lang)` 纯函数，可直接用于自定义编辑器或文档高亮。",
        "The `tokenize_code_line(line, lang)` helper is exported for reuse in custom code views.",
    )],
};

const RUST_SAMPLE: &str = r#"// Sibling-only sorting preserves parent-child hierarchy
pub fn flatten_visible(rows: &[TreeTableRow], expanded: &HashSet<SharedString>) -> Vec<usize> {
    let mut out = Vec::new();
    for (idx, row) in rows.iter().enumerate() {
        out.push(idx);
        if expanded.contains(&row.id) && !row.children.is_empty() {
            // Recurse into open branch children
            let nested = flatten_visible(&row.children, expanded);
            out.extend(nested);
        }
    }
    out
}"#;

const JSON_SAMPLE: &str = r#"{
  "package": "arc-ui",
  "stage": "P6",
  "components": 28,
  "motion": {
    "spring": "critically-damped",
    "reducedMotion": true
  },
  "license": "MIT"
}"#;

pub struct CodeBlockStory {
    tab: usize,
}

impl CodeBlockStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { tab: 0 }
    }
}

impl Render for CodeBlockStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);
        let e_rs = cx.entity().clone();
        let e_json = cx.entity().clone();

        let (filename, lang, code) = if self.tab == 0 {
            ("tree_table.rs", "rs", RUST_SAMPLE)
        } else {
            ("arc-tokens.json", "json", JSON_SAMPLE)
        };

        let preview = div()
            .w_full()
            .max_w(px(680.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("cb-tab-rs")
                            .label(if is_zh {
                                "Rust 示例（可折叠）"
                            } else {
                                "Rust (collapsible)"
                            })
                            .variant(if self.tab == 0 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_rs.update(cx, |this, cx| {
                                    this.tab = 0;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Button::new("cb-tab-json")
                            .label(if is_zh { "JSON 配置" } else { "JSON config" })
                            .variant(if self.tab == 1 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_json.update(cx, |this, cx| {
                                    this.tab = 1;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                CodeBlock::new("code-block-preview", code)
                    .filename(filename)
                    .language(lang)
                    .max_lines(6),
            );

        ComponentDocPage::new(&CODE_BLOCK_DOC, preview)
    }
}
