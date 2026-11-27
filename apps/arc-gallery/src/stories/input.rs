//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `input`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, Input, InputState};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const INPUT_DOC: ComponentDoc = ComponentDoc {
    id: "input",
    stage: "P2",
    registry_id: "input",
    name: Bilingual::new("单行输入框 Input", "Input"),
    description: Bilingual::new(
        "单行文本输入域，基于 GPUI Kit `InputState` 提供完整 IME/选区/撤销能力；聚焦仅通过边框加深响应，辅助说明与错误提示行按 `spring.smooth` 弹簧平滑展开。",
        "Single-line text field powered by GPUI Kit `InputState`. Focus darkens the border with zero layout shift while helper and error rows spring open smoothly.",
    ),
    preview_code: r#"let state = cx.new(|cx| {
    InputState::new(window, cx).placeholder("name@company.com")
});

Input::new("work-email", "工作邮箱", &state)
    .description("仅用于接收版本发布摘要。")
    .error_opt(self.error.clone())"#,
    when_to_use: &[
        Bilingual::new(
            "表单中的单行文本、邮箱、名称、URL 等基础字段。",
            "Standard single-line form fields such as names, emails, or URLs.",
        ),
        Bilingual::new(
            "需要随校验结果平滑展开/收起错误提示且不造成生硬跳动时。",
            "Fields where inline helper or validation errors should open smoothly without layout snaps.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "多行段落输入——应使用 Textarea。",
            "Multi-line notes or descriptions — use Textarea.",
        ),
        Bilingual::new(
            "密码或带一键清空的搜索框——应使用 Password field 或 Search field。",
            "Secrets or clearable search queries — use Password field or Search field.",
        ),
    ],
    usage_intro: Bilingual::new(
        "先用 `cx.new(|cx| InputState::new(window, cx))` 持有输入状态，再传入 `Input::new(id, label, &state)`，通过 `.description(...)` 与 `.error_opt(...)` 驱动辅助与校验消息。",
        "Own an `Entity<InputState>` in your view, pass it to `Input::new(id, label, &state)`, and attach `.description(...)` or `.error_opt(...)`.",
    ),
    usage_code: r#"use arc_ui::{Input, InputState};

let email = cx.new(|cx| InputState::new(window, cx).placeholder("you@arc.dev"));
Input::new("email", "邮箱", &email).description("我们不会对外共享您的邮箱")"#,
    api_props: &[
        ApiPropDoc {
            name: "Input::new(id, label, &state)",
            ty: "ElementId, SharedString, &Entity<InputState>",
            default: "必填",
            description: Bilingual::new(
                "元素 ID、字段标签与 GPUI Kit `InputState` 状态实体。",
                "Element ID, visible label, and underlying GPUI Kit `InputState`.",
            ),
        },
        ApiPropDoc {
            name: ".description(text)",
            ty: "SharedString",
            default: "None",
            description: Bilingual::new(
                "输入框下方的说明文案，展开/收起带平滑高度弹簧。",
                "Helper text below the control with spring-animated height.",
            ),
        },
        ApiPropDoc {
            name: ".error / .error_opt",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "校验错误信息；存在时边框切换为 `colors.danger` 并弹簧展开错误行。",
                "Validation error message; sets danger border and animates open.",
            ),
        },
        ApiPropDoc {
            name: ".disabled(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "禁用编辑并切换为柔和底色与 50% 不透明度。",
                "Disables editing with muted surface and 50% opacity.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "在输入框与其他控件间移动焦点，聚焦时边框平滑切换至前景色。",
                "Moves focus into/out of the input, highlighting the border.",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl+Z / Ctrl+A / IME",
            action: Bilingual::new(
                "原生继承 GPUI Kit 文本编辑、全选、剪贴板与中文输入法组合。",
                "Full GPUI Kit text editing, clipboard, undo/redo, and IME support.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "直接复用 GPUI Kit `Input` 的文本编辑无障碍节点，配合显式可见标签与高对比度错误提示。",
        "Inherits GPUI Kit `Input` text-field accessibility with visible labels and high-contrast error copy.",
    )],
    motion: &[
        Bilingual::new(
            "辅助与错误消息行通过 `FieldMessage` 以 `motion.spring.smooth` 从真正 `0px` 高度平滑展开，文字伴随 `BlurFallback::soft` 与 4.5px 上浮入场。",
            "Helper and error rows animate from a true `0px` height via `motion.spring.smooth` with `BlurFallback::soft` entrance.",
        ),
        Bilingual::new(
            "减弱动画模式下消息行即时显现与消失，不播放位移动画。",
            "Under reduced motion, helper and error rows appear immediately without vertical motion.",
        ),
    ],
    responsive: &[Bilingual::new(
        "输入壳体自适应父容器全宽（最小高度 44px `ControlHeights::MD`），错误文案可多行折行并动态重测高度。",
        "Full-width shell (`ControlHeights::MD` = 44px); wrapping messages dynamically re-measure their height.",
    )],
    performance: &[Bilingual::new(
        "聚焦与悬停仅切换描边颜色无重排；无消息变更时零帧请求。",
        "Focus/hover only swap border color with zero reflow and zero idle frames.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/input/input.tsx`；已抽离共享 `FieldMessage` 供 `textarea` / `password-field` 复用。",
        "Upstream reference: `Arc源码/arc-library/registry/components/input/input.tsx`; shared `FieldMessage` is reused by `textarea` and `password-field`.",
    )],
};

pub struct InputStory {
    email: Entity<InputState>,
    disabled_field: Entity<InputState>,
    show_error: bool,
}

impl InputStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let email = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("you@company.com")
                .default_value("eighteen@arc.dev")
        });
        let disabled_field =
            cx.new(|cx| InputState::new(window, cx).default_value("org_arc_rs_readonly"));
        Self {
            email,
            disabled_field,
            show_error: false,
        }
    }
}

impl Render for InputStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let error_msg: Option<SharedString> = if self.show_error {
            Some(
                locale
                    .text(
                        "请输入有效的企业邮箱地址（例如 name@company.com）。",
                        "Enter a valid work email address (e.g. name@company.com).",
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
                    .max_w(px(380.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        Input::new(
                            "story-input-email",
                            locale.text("工作邮箱", "Work email"),
                            &self.email,
                        )
                        .description(locale.text(
                            "我们仅用于发送发布摘要，不会发送垃圾邮件。",
                            "We only send release summaries, never spam.",
                        ))
                        .error_opt(error_msg),
                    )
                    .child(
                        Input::new(
                            "story-input-disabled",
                            locale.text("工作区标识（只读禁用）", "Workspace ID (Disabled)"),
                            &self.disabled_field,
                        )
                        .disabled(true),
                    )
                    .child(
                        Button::new("story-input-toggle-error")
                            .label(if self.show_error {
                                locale.text("清除校验错误", "Clear validation error")
                            } else {
                                locale.text("模拟校验错误", "Simulate validation error")
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_error = !this.show_error;
                                cx.notify();
                            })),
                    ),
            );

        ComponentDocPage::new(&INPUT_DOC, preview)
    }
}
