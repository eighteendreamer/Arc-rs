//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `copy-button`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{CopyButton, CopyButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const COPY_BUTTON_DOC: ComponentDoc = ComponentDoc {
    id: "copy-button",
    stage: "P2",
    registry_id: "copy-button",
    name: Bilingual::new("复制按钮 Copy button", "Copy button"),
    description: Bilingual::new(
        "写入系统剪贴板并展示安静克制的「已复制」状态切换：零过冲 0.22s 宽度弹簧过渡 + 手绘绿色勾选路径，1.9 秒后自动复位。",
        "Quiet clipboard action button with a 0.22s zero-overshoot width spring, hand-drawn success checkmark, and automatic 1.9s reset.",
    ),
    preview_code: r#"CopyButton::new("copy-model", "arc-rs/gpui-kit@0.11.0")
    .label("复制模型 ID")
    .on_copied(cx.listener(|this, _, _, cx| {
        this.copied_count += 1;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "代码块、API Key、模型 ID、邀请链接或命令行片段等需要一键复制到剪贴板的场景。",
            "Code snippets, API keys, model IDs, invite URLs, and CLI commands.",
        ),
        Bilingual::new(
            "希望在按钮原地给出简短的复制成功反馈（无需打断式弹窗或多余 Toast）。",
            "When quiet in-place confirmation is preferable to interrupting the user with a toast.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "涉及网络请求的异步操作——请使用 Action button。",
        "Async server mutations — use Action button instead.",
    )],
    usage_intro: Bilingual::new(
        "传入待复制文本 `value` 即可自动接入系统剪贴板；提供 `Outline` / `Plain` 两种外观以及 `.icon_only(true)` 纯图标紧凑形态。",
        "Pass the clipboard string `value` to write directly to the OS clipboard. Supports `Outline` and `Plain` variants plus `.icon_only(true)`.",
    ),
    usage_code: r#"use arc_ui::{CopyButton, CopyButtonVariant};

CopyButton::new("copy-cmd", "cargo run -p arc-gallery")
    .variant(CopyButtonVariant::Outline)
    .label("复制命令")

CopyButton::new("copy-compact", "https://uiarc.dev")
    .variant(CopyButtonVariant::Plain)
    .icon_only(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "CopyButton::new(id, value)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID 与点击后写入剪贴板的文本值。",
                "Stable element ID and string written to the OS clipboard on click.",
            ),
        },
        ApiPropDoc {
            name: ".label / .copied_label",
            ty: "SharedString",
            default: "复制 / 已复制",
            description: Bilingual::new(
                "空闲态与复制成功态文案，默认自动跟随中英语言包。",
                "Idle and copied labels; defaults follow the active zh-CN / en-US locale.",
            ),
        },
        ApiPropDoc {
            name: ".variant(CopyButtonVariant)",
            ty: "Outline | Plain",
            default: "Outline",
            description: Bilingual::new(
                "带边框表面（Outline）或无边框轻按钮（Plain）。",
                "Bordered surface (`Outline`) or borderless subtle button (`Plain`).",
            ),
        },
        ApiPropDoc {
            name: ".icon_only(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "纯图标正方形模式（36×36px），适合紧贴输入框或代码块右上角。",
                "Compact square icon-only mode (36×36px) for code block headers and toolbars.",
            ),
        },
        ApiPropDoc {
            name: ".reset_after(Duration)",
            ty: "Duration",
            default: "1900ms",
            description: Bilingual::new(
                "「已复制」状态自动恢复为初始态的延迟时长。",
                "Delay before resetting from Copied back to Idle.",
            ),
        },
        ApiPropDoc {
            name: ".disabled / .on_copied",
            ty: "bool / Fn(&(), &mut Window, &mut App)",
            default: "false / None",
            description: Bilingual::new(
                "禁用开关与成功写入剪贴板后的通知回调。",
                "Disables interaction; callback invoked immediately after writing to clipboard.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "移入或移出复制按钮焦点。",
                "Moves focus to or from the copy button.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "写入剪贴板并展示「已复制」勾选反馈。",
                "Copies value to clipboard and plays checkmark feedback.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "底层复用 `gpui_kit::base::Button`，提供 `Role::Button` 与稳定 `accessibility_label`（纯图标模式同样保持完整读屏名称）。",
        "Built on `gpui_kit::base::Button` (`Role::Button`) with a stable accessible name in both labelled and icon-only modes.",
    )],
    motion: &[
        Bilingual::new(
            "文案槽宽度采用 `SpringSpec::visual(0.22, 0.0)` 临界阻尼弹簧平滑收放（如「复制模型 ID」→「已复制」不留突兀空白）。",
            "Label slot width eases via `SpringSpec::visual(0.22, 0.0)` (zero overshoot) so long labels shrink smoothly to `Copied`.",
        ),
        Bilingual::new(
            "图标在 16×16 槽内淡换，`Copied` 态以 `colors.success` 绘制 220ms 手绘路径勾选（40ms 延迟）；按压缩放 `0.97`（纯图标 `0.96`）。",
            "16×16 icon crossfades to a 220ms `colors.success` drawn checkmark (40ms delay); press scales to `0.97` (`0.96` icon-only).",
        ),
        Bilingual::new(
            "减弱动画开启时所有切换均即时完成，勾选路径直接全量绘制且无按压缩放。",
            "Reduce Motion disables press scale and snaps label/checkmark transitions immediately.",
        ),
    ],
    responsive: &[Bilingual::new(
        "最小高度遵循 `ControlHeights::SM`（36px），宽度紧贴文案且限制不超过父容器宽度。",
        "Uses `ControlHeights::SM` (36px) height and hugs content cleanly within parent bounds.",
    )],
    performance: &[Bilingual::new(
        "直接调用原生 `cx.write_to_clipboard`，1.9 秒复位后立即停止动画帧轮询。",
        "Uses native GPUI clipboard API directly and stops requesting frames once the 1.9s feedback resets.",
    )],
    ai_notes: &[
        Bilingual::new(
            "后续 `code-block` 与 `changelog-feed` 等组件均依赖本组件；建议复用 `CopyButton` 而非手写复制按钮。",
            "Downstream components (`code-block`, `changelog-feed`) depend on `CopyButton` — reuse it rather than reimplementing clipboard feedback.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/copy-button/copy-button.tsx`；真实剪贴板写入与 0.22s 弹簧曲线已通过单测。",
            "Upstream reference: `Arc源码/arc-library/registry/components/copy-button/copy-button.tsx`; clipboard write and 0.22s spring curve are unit-tested.",
        ),
    ],
};

pub struct CopyButtonStory {
    copied_count: usize,
}

impl CopyButtonStory {
    pub fn new() -> Self {
        Self { copied_count: 0 }
    }
}

impl Render for CopyButtonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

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
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        CopyButton::new("story-copy-long", "arc-rs/gpui-kit@0.11.0")
                            .label(locale.text("复制模型 ID", "Copy model id"))
                            .on_copied(cx.listener(|this, _, _, cx| {
                                this.copied_count += 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        CopyButton::new("story-copy-plain", "cargo test --workspace")
                            .variant(CopyButtonVariant::Plain)
                            .label(locale.text("复制命令", "Copy command"))
                            .on_copied(cx.listener(|this, _, _, cx| {
                                this.copied_count += 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        CopyButton::new("story-copy-icon", "https://uiarc.dev")
                            .icon_only(true)
                            .label(locale.text("复制链接", "Copy link"))
                            .on_copied(cx.listener(|this, _, _, cx| {
                                this.copied_count += 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        CopyButton::new("story-copy-disabled", "disabled")
                            .label(locale.text("禁用态", "Disabled"))
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{}: {}",
                        locale.text("已复制次数", "Copy count"),
                        self.copied_count
                    )),
            );

        ComponentDocPage::new(&COPY_BUTTON_DOC, preview)
    }
}
