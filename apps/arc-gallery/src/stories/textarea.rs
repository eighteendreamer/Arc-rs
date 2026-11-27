//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `textarea`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, Textarea, TextareaState};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TEXTAREA_DOC: ComponentDoc = ComponentDoc {
    id: "textarea",
    stage: "P2",
    registry_id: "textarea",
    name: Bilingual::new("多行文本框 Textarea", "Textarea"),
    description: Bilingual::new(
        "多行长文本输入区域，基于 GPUI Kit `TextareaState` 提供软换行、多行选择与撤销重做，并复用 `FieldMessage` 弹簧提示行。",
        "Multi-line text area backed by GPUI Kit `TextareaState` with soft-wrapping, focus border transitions, and spring-animated helper/error rows.",
    ),
    preview_code: r#"let notes = cx.new(|cx| {
    TextareaState::new(window, cx)
        .rows(4)
        .soft_wrap(true)
        .placeholder("输入版本说明...")
});

Textarea::new("release-notes", "版本说明", &notes)
    .description("支持多行内容与自动换行。")
    .error_opt(self.error.clone())"#,
    when_to_use: &[Bilingual::new(
        "需要输入备注、反馈、提示词或发布说明等多行段落时。",
        "Multi-line notes, prompts, comments, or release summaries.",
    )],
    when_not_to_use: &[Bilingual::new(
        "单行短文本（姓名、邮箱、搜索词）——应使用 Input 或 Search field。",
        "Short single-line values — use Input or Search field.",
    )],
    usage_intro: Bilingual::new(
        "先在视图中持有 `Entity<TextareaState>`（可配置 `.rows(n)` 与 `.soft_wrap(true)`），再传入 `Textarea::new(id, label, &state)`。",
        "Store an `Entity<TextareaState>` in your view with `.rows(n)` and `.soft_wrap(true)`, then pass it to `Textarea::new`.",
    ),
    usage_code: r#"use arc_ui::{Textarea, TextareaState};

let bio = cx.new(|cx| TextareaState::new(window, cx).rows(4).soft_wrap(true));
Textarea::new("bio", "个人简介", &bio).min_height(110.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "Textarea::new(id, label, &state)",
            ty: "ElementId, SharedString, &Entity<TextareaState>",
            default: "必填",
            description: Bilingual::new(
                "元素 ID、标签与 `TextareaState` 实体。",
                "Element ID, visible label, and `TextareaState` entity.",
            ),
        },
        ApiPropDoc {
            name: ".min_height(px)",
            ty: "f32",
            default: "110.0",
            description: Bilingual::new(
                "输入区域最小高度（px），与 Arc 默认 `110px` 一致。",
                "Minimum control height in px (matches Arc's `110px` default).",
            ),
        },
        ApiPropDoc {
            name: ".description / .error_opt",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "弹簧展开的辅助说明与错误提示行。",
                "Spring-animated helper and validation error copy.",
            ),
        },
        ApiPropDoc {
            name: ".disabled(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new("禁用编辑态。", "Disables user edits."),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new("插入换行符。", "Inserts a newline."),
        },
        KeyBindingDoc {
            key: "Ctrl+Z / Ctrl+Shift+Z",
            action: Bilingual::new(
                "多步撤销与重做，原生由 GPUI Kit 引擎驱动。",
                "Multi-step undo and redo via GPUI Kit's text engine.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "复用 GPUI Kit `Textarea` 无障碍文本角色，搭配可见标签与错误配色。",
        "Inherits GPUI Kit `Textarea` accessible text role with explicit labels and danger state.",
    )],
    motion: &[Bilingual::new(
        "与 Input 共用 `FieldMessage` 高度弹簧（`motion.spring.smooth`）与 `BlurFallback::soft` 文字入场。",
        "Shares `FieldMessage` height spring (`motion.spring.smooth`) and `BlurFallback::soft` text entrance with `Input`.",
    )],
    responsive: &[Bilingual::new(
        "全宽自适应容器，内部文本按 `soft_wrap(true)` 自动折行，最小高度可通过 `.min_height(...)` 调整。",
        "Full-width container with soft-wrapping text and configurable `.min_height(...)`.",
    )],
    performance: &[Bilingual::new(
        "文本缓冲由 Ropey 驱动，支持大段文本低延迟输入；静态时零动画帧请求。",
        "Backed by Ropey rope buffers for responsive typing with zero idle animation frames.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/textarea/textarea.tsx`；已通过多行读写与错误提示切换单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/textarea/textarea.tsx`; unit-tested for multiline content and error toggling.",
    )],
};

pub struct TextareaStory {
    notes: Entity<TextareaState>,
    show_error: bool,
}

impl TextareaStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(4)
                .soft_wrap(true)
                .placeholder("输入本次发布变更摘要...")
                .default_value("已完成 P2 基础按钮与单选组件移植。\n正在继续推进输入类组件。")
        });
        Self {
            notes,
            show_error: false,
        }
    }
}

impl Render for TextareaStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let error: Option<SharedString> = if self.show_error {
            Some(
                locale
                    .text(
                        "请至少填写 20 个字符以说明变更原因。",
                        "Please enter at least 20 characters explaining the change.",
                    )
                    .into(),
            )
        } else {
            None
        };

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
                    .max_w(px(460.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        Textarea::new(
                            "story-textarea-notes",
                            locale.text("版本说明", "Release notes"),
                            &self.notes,
                        )
                        .description(locale.text(
                            "支持多行输入、软换行与原生快捷键。",
                            "Supports multiline editing, soft wrap, and native shortcuts.",
                        ))
                        .error_opt(error),
                    )
                    .child(
                        Button::new("story-textarea-toggle-error")
                            .label(if self.show_error {
                                locale.text("清除错误提示", "Clear error")
                            } else {
                                locale.text("显示校验错误", "Show validation error")
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_error = !this.show_error;
                                cx.notify();
                            })),
                    ),
            );

        ComponentDocPage::new(&TEXTAREA_DOC, preview)
    }
}
