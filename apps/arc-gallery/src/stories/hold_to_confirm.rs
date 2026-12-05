//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `hold-to-confirm`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, HoldToConfirm, HoldToConfirmTone};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, assets::IconName, div,
    prelude::FluentBuilder as _,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const HOLD_TO_CONFIRM_DOC: ComponentDoc = ComponentDoc {
    id: "hold-to-confirm",
    stage: "P5",
    registry_id: "hold-to-confirm",
    name: Bilingual::new("长按确认按钮 Hold to confirm", "Hold to confirm"),
    description: Bilingual::new(
        "用于破坏性或难以撤销操作的长按确认按钮——偶然误点绝不生效：按住按钮或按住键盘 `Space` / `Enter` 时，高对比度填充层从当前进度开始沿线性时间轴向右推进，并在精确的填充边界处翻转文字与图标颜色（双层 Face 裁剪）；中途松开或指针滑出按钮外 `24px` 以上时，填充沿 `spring.smooth` 弹簧倒带；长按满时长后，文案框沿 `spring.morph` 形变至新宽度，并以 `80ms` 延迟 + `320ms` `ease.enter` 手绘写出完成对勾。",
        "A button that commits only after it is held, for destructive or hard-to-undo actions where a stray tap must not count: a fill tracks the hold on a linear timeline and flips text colour right at the advancing clip edge; letting go early or sliding `24px` off the button rewinds on `spring.smooth`, while finishing morphs the label width on `spring.morph` and draws a hand-written checkmark.",
    ),
    preview_code: r#"HoldToConfirm::new("delete-project", "长按删除项目")
    .confirmed_label("已删除项目")
    .tone(HoldToConfirmTone::Danger)
    .duration_ms(1200)
    .confirmed(is_deleted)
    .on_hold_change(cx.listener(|this, holding: &bool, _, cx| {
        this.holding = *holding;
        cx.notify();
    }))
    .on_confirm(cx.listener(|this, _, _, cx| {
        this.is_deleted = true;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "删除工作区、吊销密钥、重置集群或归档生产流水线等代价较高但后果已直接展示在界面上、无需再弹出一层模态对话框打断心流的操作。",
            "High-consequence actions (deleting a workspace, revoking an API key, resetting a cluster) where consequences are already visible on screen and a modal confirmation dialog would add unnecessary friction.",
        ),
        Bilingual::new(
            "需要防止误触（如紧邻常用操作的危险按钮），同时给用户随时松手反悔的物理安全感。",
            "When you want to prevent accidental clicks while giving users an intuitive physical escape hatch by releasing early.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "用户需要先仔细阅读详细后果清单或输入资源名称二次校验的极高危操作——请改用 `Dialog`。",
        "Actions where users must read a detailed list of consequences or type a resource name to confirm — use a `Dialog` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `HoldToConfirm::new(id, label)` 构建按钮，配置 `.confirmed_label(...)`、`.tone(HoldToConfirmTone::Danger | Accent | Neutral)`、`.duration_ms(1200)` 以及 `.on_confirm(...)` 回调。支持非受控自动锁定完成态，或通过 `.confirmed(bool)` 受控重置。",
        "Build with `HoldToConfirm::new(id, label)` and configure `.confirmed_label(...)`, `.tone(HoldToConfirmTone::Danger | Accent | Neutral)`, `.duration_ms(1200)`, and `.on_confirm(...)`. Supports both uncontrolled self-latching and controlled `.confirmed(bool)` reset.",
    ),
    usage_code: r#"use arc_ui::{HoldToConfirm, HoldToConfirmTone};

HoldToConfirm::new("purge-cache", "Hold to purge cache")
    .confirmed_label("Cache purged")
    .tone(HoldToConfirmTone::Danger)
    .duration_ms(1200)
    .on_confirm(|_, _, _| {
        // Trigger destructive action once hold completes
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "label / confirmed_label",
            ty: "SharedString",
            default: "required / \"Done\"",
            description: Bilingual::new(
                "常规引导文案（如“长按删除项目”）与长按完成后的确认文案（如“已删除”）。",
                "Instruction label before completion and confirmation label shown once the hold finishes.",
            ),
        },
        ApiPropDoc {
            name: "duration / duration_ms",
            ty: "Duration / u64",
            default: "1200ms",
            description: Bilingual::new(
                "从 0% 到 100% 所需的完整长按时长；若松手回退途中快速再次按住，会从当前剩余进度继续推进而非归零重来。",
                "Full hold duration in milliseconds; re-pressing while rewinding resumes from the current fill fraction rather than starting over.",
            ),
        },
        ApiPropDoc {
            name: "tone",
            ty: "HoldToConfirmTone",
            default: "HoldToConfirmTone::Accent",
            description: Bilingual::new(
                "色彩语义：`Accent`（使用当前主题强调色填充）、`Danger`（不可逆危险操作，红色边框与红色填充）、`Neutral`（前景色填充）。",
                "Visual tone: `Accent` (selected accent fill), `Danger` (irreversible action in danger red), or `Neutral` (foreground fill).",
            ),
        },
        ApiPropDoc {
            name: "confirmed",
            ty: "Option<bool>",
            default: "None (uncontrolled)",
            description: Bilingual::new(
                "受控完成状态；将其重新设为 `false` 可让填充沿 `spring.smooth` 倒带并形变回初始按钮。",
                "Controlled done state; set back to `false` to rewind the fill on `spring.smooth` and morph the label back.",
            ),
        },
        ApiPropDoc {
            name: "on_confirm / on_hold_change",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "`on_confirm` 在进度达到 100% 时触发一次；`on_hold_change` 在开始按住（`true`）与松开/完成（`false`）时通知外围提示文案。",
                "`on_confirm` fires once when the hold reaches 100%; `on_hold_change` reports hold start (`true`) and release/completion (`false`).",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Space / Enter (Hold)",
        action: Bilingual::new(
            "聚焦按钮后按住 `Space` 或 `Enter` 推进填充，满时长后触发确认；提前松开按键立即弹簧倒带。",
            "Hold `Space` or `Enter` while focused to advance the fill and commit; releasing early rewinds on a spring.",
        ),
    }],
    accessibility: &[
        Bilingual::new(
            "声明 `Role::Button` 并随状态动态更新 `aria_label`（未完成时为 `label`，完成后为 `confirmed_label`）。",
            "Exposes `Role::Button` with an `aria_label` reflecting the active phase (`label` when idle, `confirmed_label` when done).",
        ),
        Bilingual::new(
            "减弱动画模式（`prefers-reduced-motion`）下，省去按压缩放、标签上下位移与弹簧倒带，松开立即归零、完成立即显示完整对勾。",
            "Under `prefers-reduced-motion`, press scaling, vertical label slide, and spring rewind are skipped.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "双层异色裁剪 (`Face` × 2 + `fill`)：底层绘制常规表面文字，顶层填充层以 `progress * width` 实时裁剪反色副本，使文字与图标在填充前沿扫过的瞬间逐像素变色。",
            "Dual-layer split-colour clip (`Face` × 2 + `fill`): an inverted copy of the icon and label is clipped to `progress * width`, flipping glyph colour cleanly at the advancing edge.",
        ),
        Bilingual::new(
            "续接推进与弹簧倒带：按住时沿线性时间轴走完剩余比例 `(1 - progress) * duration`；松手或滑出 `24px` 容差区外时沿 `motion.spring.smooth` 柔顺回卷；完成时标签框沿 `motion.spring.morph` 伸缩宽度并手绘对勾（`80ms` 延迟 + `320ms` `ease.enter`）。",
            "Resumable linear fill & `spring.smooth` rewind: holding advances linearly over `(1 - progress) * duration`, early release or sliding past `24px` slack rewinds on `spring.smooth`, and completion morphs label width on `spring.morph` while drawing the checkmark (`80ms` delay + `320ms` `ease.enter`).",
        ),
    ],
    responsive: &[Bilingual::new(
        "自适应按压深度：按钮宽度 `> 220px` 时按压缩放为 `0.985`，紧凑按钮为 `0.97`。",
        "Adaptive press depth: buttons wider than `220px` scale to `0.985` while compact buttons scale to `0.97`.",
    )],
    performance: &[Bilingual::new(
        "仅在按住推进、弹簧回退或文字切换的过渡窗口内请求动画帧（`request_animation_frame`），静止与完成态零帧开销。",
        "Requests animation frames only during active holds, spring rewinds, or label morphs; zero frame cost at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/hold-to-confirm/hold-to-confirm.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/hold-to-confirm/hold-to-confirm.tsx` & `.module.css`.",
    )],
};

pub struct HoldToConfirmStory {
    danger_confirmed: bool,
    danger_holding: bool,
    accent_confirmed: bool,
    neutral_confirmed: bool,
}

impl HoldToConfirmStory {
    pub fn new() -> Self {
        Self {
            danger_confirmed: false,
            danger_holding: false,
            accent_confirmed: false,
            neutral_confirmed: false,
        }
    }
}

impl Render for HoldToConfirmStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let danger_confirmed = self.danger_confirmed;
        let danger_holding = self.danger_holding;
        let accent_confirmed = self.accent_confirmed;
        let neutral_confirmed = self.neutral_confirmed;
        let any_confirmed = danger_confirmed || accent_confirmed || neutral_confirmed;

        let status_text = if danger_confirmed {
            locale.text(
                "状态：生产集群已销毁（点击右侧重置可倒带恢复）",
                "Status: Production cluster destroyed (click Reset to rewind)",
            )
        } else if danger_holding {
            locale.text(
                "状态：正在长按…继续按住直到填充完成，松手即刻倒带取消",
                "Status: Holding… keep holding until full, or release to rewind",
            )
        } else {
            locale.text("提示：按住任意按钮（或聚焦后按住 Space / Enter）体验双层扫光变色与中途松手弹簧倒带", "Tip: Press and hold any button (or focus and hold Space / Enter) to see split-colour fill and spring rewind")
        };

        let controls = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(Spacing::S2)
            .when(any_confirmed, |this| {
                this.child(
                    Button::new("story-hold-reset")
                        .label(locale.text("重置全部状态", "Reset all"))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.danger_confirmed = false;
                            this.danger_holding = false;
                            this.accent_confirmed = false;
                            this.neutral_confirmed = false;
                            cx.notify();
                        })),
                )
            });

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(if danger_holding {
                        colors.danger
                    } else {
                        colors.text_muted
                    })
                    .child(status_text),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        HoldToConfirm::new(
                            "story-hold-danger",
                            locale.text("长按删除项目", "Hold to delete project"),
                        )
                        .confirmed_label(locale.text("已删除项目", "Project deleted"))
                        .tone(HoldToConfirmTone::Danger)
                        .icon(IconName::Delete)
                        .duration_ms(1200)
                        .confirmed(danger_confirmed)
                        .on_hold_change(cx.listener(|this, holding: &bool, _, cx| {
                            this.danger_holding = *holding;
                            cx.notify();
                        }))
                        .on_confirm(cx.listener(|this, _, _, cx| {
                            this.danger_confirmed = true;
                            this.danger_holding = false;
                            cx.notify();
                        })),
                    )
                    .child(
                        HoldToConfirm::new(
                            "story-hold-accent",
                            locale.text("长按发布到生产环境", "Hold to deploy production"),
                        )
                        .confirmed_label(locale.text("已发布", "Deployed"))
                        .tone(HoldToConfirmTone::Accent)
                        .icon(IconName::Check)
                        .duration_ms(1000)
                        .confirmed(accent_confirmed)
                        .on_confirm(cx.listener(|this, _, _, cx| {
                            this.accent_confirmed = true;
                            cx.notify();
                        })),
                    )
                    .child(
                        HoldToConfirm::new(
                            "story-hold-neutral",
                            locale
                                .text("长按归档工作区 (1.6s)", "Hold to archive workspace (1.6s)"),
                        )
                        .confirmed_label(locale.text("已归档", "Archived"))
                        .tone(HoldToConfirmTone::Neutral)
                        .icon(IconName::Folder)
                        .duration_ms(1600)
                        .confirmed(neutral_confirmed)
                        .on_confirm(cx.listener(|this, _, _, cx| {
                            this.neutral_confirmed = true;
                            cx.notify();
                        })),
                    ),
            );

        ComponentDocPage::new(&HOLD_TO_CONFIRM_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
