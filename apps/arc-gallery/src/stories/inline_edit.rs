//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `inline-edit`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::InlineEdit;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const INLINE_DOC: ComponentDoc = ComponentDoc {
    id: "inline-edit",
    stage: "P4",
    registry_id: "inline-edit",
    name: Bilingual::new("就地编辑 Inline edit", "Inline edit"),
    description: Bilingual::new(
        "读多写少的点击编辑文本：文本就地变输入框且尺寸一致（周围内容不动），Enter 乐观保存并在保存落地时画一个手写对勾（1.8s 后淡出），Escape 回滚文本；保存失败时恢复上次保存的值并给出原因；`validate` 在保存前校验并就地揭示错误信息；词语按值移动方向滚动（后值升入、回滚降入）。",
        "Click-to-edit text for fields read far more often than changed: the text turns into a field in place with the same metrics, Enter saves optimistically and a hand-drawn check pops once the save lands (fading after 1.8s), Escape rolls the text back, and a failed save restores the last saved value and says why; `validate` runs before saving and reveals errors in place; words roll in the direction the value moved (later values rise, rollbacks drop).",
    ),
    preview_code: r#"InlineEdit::new("project-name", "Project name", name.clone())
    .placeholder("Untitled project")
    .validate(|next| {
        if next.trim().is_empty() {
            Some("The name cannot be empty".into())
        } else {
            None
        }
    })
    .on_save(move |next| {
        // Persist; Err rolls the field back with the message.
        save_project(next)
    })"#,
    when_to_use: &[
        Bilingual::new(
            "项目名、标题、简短描述等单独字段——读远多于改，改动就地发生且不打断上下文。",
            "Single fields such as project names, headings, or short descriptions — read far more often than changed, edited in place without leaving context.",
        ),
        Bilingual::new(
            "保存需要即时反馈（对勾 / 失败回滚 + 原因）时。",
            "When saving needs immediate feedback (a check / a rollback with a reason).",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "多个字段一起保存用常规表单；长文本编辑用完整编辑器。",
        "Several fields saved together call for a regular form; long text calls for a full editor.",
    )],
    usage_intro: Bilingual::new(
        "通过 `InlineEdit::new(id, label, value)` 创建；`on_save` 返回 `Result<(), SharedString>`——`Ok(())` 显示保存对勾，`Err(msg)` 回滚并就地揭示原因。",
        "Build with `InlineEdit::new(id, label, value)`; `on_save` returns `Result<(), SharedString>` — `Ok(())` shows the saved check, `Err(msg)` rolls back and reveals the message.",
    ),
    usage_code: r#"use arc_ui::InlineEdit;

InlineEdit::new("doc-title", "Document title", title.clone())
    .placeholder("Untitled document")
    .on_save(move |next| {
        if next.len() > 120 {
            Err("Titles are limited to 120 characters".into())
        } else {
            rename_document(next);
            Ok(())
        }
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "value",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "已保存的值；外部新值在非编辑态替换文本。",
                "The saved value; a new value from outside replaces the text while not editing.",
            ),
        },
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "可访问名称（如 \"Project name\"）。",
                "The accessible name (e.g. \"Project name\").",
            ),
        },
        ApiPropDoc {
            name: "validate",
            ty: "Option<Fn(&str) -> Option<SharedString>>",
            default: "None",
            description: Bilingual::new(
                "草稿不可保存时返回消息；错误就地揭示。",
                "Returns a message when the draft cannot be saved; errors reveal in place.",
            ),
        },
        ApiPropDoc {
            name: "on_save",
            ty: "Fn(&str) -> Result<(), SharedString>",
            default: "None",
            description: Bilingual::new(
                "持久化新值；`Ok` 显示对勾，`Err` 回滚并显示原因。",
                "Persists the value; `Ok` shows the check, `Err` rolls back with the reason.",
            ),
        },
        ApiPropDoc {
            name: "placeholder / disabled",
            ty: "SharedString / bool",
            default: "\"\" / false",
            description: Bilingual::new(
                "值为空时的占位与禁用态。",
                "The placeholder for empty values and the disabled state.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new(
                "保存草稿（校验失败则就地揭示错误）。",
                "Saves the draft (validation errors reveal in place).",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "取消编辑并把文本滚回。",
                "Cancels editing and rolls the text back.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space（未编辑时）",
            action: Bilingual::new(
                "进入编辑态（键盘激活等价点击）。",
                "Enters edit mode (keyboard activation mirrors a click).",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "显示态与编辑态共用一个 `Role::Button` 焦点域并带 `aria_label`；错误信息通过 FieldMessage 揭示。",
            "Display and edit states share one `Role::Button` focus scope with an `aria_label`; errors reveal through the FieldMessage.",
        ),
        Bilingual::new(
            "减弱动画模式下文本交叉淡换、对勾与回滚瞬时落位。",
            "Under reduced motion, text crossfades and the check and rollback land instantly.",
        ),
    ],
    motion: &[Bilingual::new(
        "文本按方向滚动（±0.3em + 2–8px 模糊锐化，`standard` 退场）；保存对勾沿 `spring.snappy` 从 0.6 弹到 1 并保持 `1.8s`；失败回滚反向滚动。",
        "Text rolls by direction (±0.3em with a 2–8px blur sharpen, `standard` exit); the saved check pops from 0.6 to 1 on `spring.snappy` and holds `1.8s`; rollbacks roll the other way.",
    )],
    responsive: &[Bilingual::new(
        "字段占满可用宽度（或 `.width(...)` 固定）；单行模式下文本溢出截断。",
        "The field fills the available width (or a fixed `.width(...)`); single-line text truncates on overflow.",
    )],
    performance: &[Bilingual::new(
        "保存为同步 `Result`（无 Promise 悬挂态）；每帧仅一条文本弹簧通道。",
        "Saving is a synchronous `Result` (no pending Promise state); one text spring channel per frame.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/inline-edit/inline-edit.tsx`；已知差异见 `crates/arc-ui/src/inputs/inline_edit.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/inline-edit/inline-edit.tsx`; known deviations in the `crates/arc-ui/src/inputs/inline_edit.rs` header.",
    )],
};

pub struct InlineEditStory {
    name: SharedString,
    description: SharedString,
}

impl InlineEditStory {
    pub fn new() -> Self {
        Self {
            name: "Apollo Mission".into(),
            description: "Read-only most of the time".into(),
        }
    }
}

impl Render for InlineEditStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let name = self.name.clone();
        let description = self.description.clone();

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).children([
            div().w(px(420.0)).child(
                InlineEdit::new(
                    "story-inline-name",
                    locale.text(
                        "项目名（Enter 保存 / Escape 回滚）",
                        "Project name (Enter saves / Escape rolls back)",
                    ),
                    name,
                )
                .placeholder("Untitled project")
                .validate(|next| {
                    if next.trim().is_empty() {
                        Some("The name cannot be empty".into())
                    } else {
                        None
                    }
                })
                .on_save({
                    let name_cell = std::rc::Rc::new(std::cell::RefCell::new(None::<SharedString>));
                    move |next: &str| {
                        *name_cell.borrow_mut() = Some(next.into());
                        Ok(())
                    }
                }),
            ),
            div().w(px(420.0)).child(
                InlineEdit::new(
                    "story-inline-desc",
                    locale.text(
                        "备注（空值校验 + 失败回滚）",
                        "Note (empty validation + failed rollback)",
                    ),
                    description,
                )
                .validate(|next| {
                    if next.contains("bad") {
                        Some("The note may not contain \"bad\"".into())
                    } else {
                        None
                    }
                })
                .on_save(|_next| Ok(())),
            ),
        ]);

        ComponentDocPage::new(&INLINE_DOC, preview).into_any_element()
    }
}
