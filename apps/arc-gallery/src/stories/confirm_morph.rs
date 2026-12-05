//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `confirm-morph`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ConfirmMorph, ConfirmMorphMode,
    ConfirmMorphTone,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CONFIRM_MORPH_DOC: ComponentDoc = ComponentDoc {
    id: "confirm-morph",
    stage: "P5",
    registry_id: "confirm-morph",
    name: Bilingual::new("原地变形确认胶囊 Confirm morph", "Confirm morph"),
    description: Bilingual::new(
        "将二次确认直接折叠进触发器自身的原地变形胶囊：点击触发后，单枚 `36px` 药丸按钮无需打开模态弹窗即可沿 `motion.spring.morph` 拓宽为「询问文案 + 取消 + 确认」；支持点击确认（`Press`，带 `280ms` 防误触保护期）、按住填充确认（`Hold`，双层 `ContentMask` 反色裁剪与 `spring.smooth` 释放倒带）以及圆环排空倒计时自动提交（`Countdown`）三种模式；完成态弹出成功圆盘并在 `140ms` 延迟后以 `300ms ease.enter` 手绘写出对勾，可选展示内联 `Undo` 撤销按钮或 `Error / Retry` 失败重试面板。",
        "An in-place confirmation pill that folds the confirmation question into the trigger itself: clicking widens a single `36px` pill along `motion.spring.morph` into prompt + Cancel + Confirm without opening a modal dialog; supports `Press` (with a `280ms` arming guard), `Hold` (dual-layer `ContentMask` fill with `spring.smooth` rewind), and `Countdown` (draining progress ring), followed by a popped success disc with a `140ms`-delayed `300ms ease.enter` self-drawing checkmark, optional inline `Undo`, and `Error / Retry` recovery.",
    ),
    preview_code: r#"// 1. Press mode + inline Undo recovery
ConfirmMorph::new("clear-cache", "Clear build cache")
    .confirm_mode(ConfirmMorphMode::Press)
    .tone(ConfirmMorphTone::Danger)
    .prompt("Purge 124 MB?")
    .confirm_label("Clear")
    .done_label("Cache cleared")
    .on_confirm(|_, _window, _cx| {})
    .on_undo(|_, _window, _cx| {})

// 2. Hold-to-fill mode inside the morphing pill
ConfirmMorph::new("revoke-keys", "Revoke API keys")
    .confirm_mode(ConfirmMorphMode::Hold)
    .hold_duration_ms(1000)
    .prompt("Drops 18 nodes")
    .confirm_label("Hold to revoke")

// 3. Countdown ring auto-commit mode
ConfirmMorph::new("deploy-edge", "Deploy to edge")
    .confirm_mode(ConfirmMorphMode::Countdown)
    .tone(ConfirmMorphTone::Neutral)
    .countdown(4)
    .confirm_label("Deploy")"#,
    when_to_use: &[
        Bilingual::new(
            "表格行操作、设置卡片、API 密钥吊销或缓存清理等需要防止误触、但弹出全屏 `Dialog` 又显得过于打断心流的场景。",
            "Row actions, settings cards, token revocation, or cache purging where a misclick guard is required but a full modal `Dialog` would disrupt flow.",
        ),
        Bilingual::new(
            "根据风险等级灵活分级：普通可逆操作用 `Press + on_undo(...)`，不可逆高危操作用 `Hold` 长按填充，延迟生效广播或发布用 `Countdown` 倒计时。",
            "Calibrate friction to risk: use `Press + on_undo(...)` for reversible edits, `Hold` for irreversible destructive actions, and `Countdown` for delayed auto-commit.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要用户输入附加表单字段（如输入仓库名称确认删除或填写原因）的重度破坏性流程，请改用 `Dialog`。",
        "Heavy destructive workflows that require typing a repository name or reason field — use `Dialog` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `ConfirmMorph::new(id, label)` 构建胶囊，使用 `.confirm_mode(ConfirmMorphMode::Press | Hold | Countdown)` 切换确认机制，搭配 `.on_confirm(...)`、`.on_undo(...)`（传入 `on_undo` 即自动在完成态展示 Undo 按钮）与 `.on_cancel(...)` 响应生命周期事件。",
        "Construct with `ConfirmMorph::new(id, label)`, select `.confirm_mode(ConfirmMorphMode::Press | Hold | Countdown)`, and wire `.on_confirm(...)`, `.on_undo(...)` (automatically enables the inline Undo pill on the Done face), and `.on_cancel(...)`.",
    ),
    usage_code: r#"use arc_ui::{ConfirmMorph, ConfirmMorphMode, ConfirmMorphTone};

ConfirmMorph::new("purge-cache", "Purge cache")
    .confirm_mode(ConfirmMorphMode::Press)
    .tone(ConfirmMorphTone::Danger)
    .prompt("Delete 124 MB?")
    .confirm_label("Purge")
    .cancel_label("Cancel")
    .done_label("Cache purged")
    .undo_label("Undo")
    .on_confirm(|_, _window, _cx| {})
    .on_undo(|_, _window, _cx| {})"#,
    api_props: &[
        ApiPropDoc {
            name: "confirm_mode",
            ty: "ConfirmMorphMode",
            default: "ConfirmMorphMode::Press",
            description: Bilingual::new(
                "确认面板的交互机制：`Press`（点击确认，含 `280ms` 防误触保护期）、`Hold`（按住填充确认）或 `Countdown`（圆环排空倒计时自动提交）。",
                "Confirmation mechanism: `Press` (with `280ms` arming guard), `Hold` (press-and-hold fill), or `Countdown` (draining ring auto-commit).",
            ),
        },
        ApiPropDoc {
            name: "tone",
            ty: "ConfirmMorphTone",
            default: "ConfirmMorphTone::Danger",
            description: Bilingual::new(
                "内部确认动作的语义色调：`Danger`（危险红）或 `Neutral`（前景色对比胶囊）。",
                "Semantic tone of the inner Confirm action: `Danger` or `Neutral`.",
            ),
        },
        ApiPropDoc {
            name: "hold_duration_ms / countdown",
            ty: "u64 / u32",
            default: "1000 / 3",
            description: Bilingual::new(
                "`Hold` 模式下按住填满所需毫秒数（最小 `100ms`），以及 `Countdown` 模式下的倒计时秒数。",
                "Hold duration in milliseconds (min `100ms`) for `Hold` mode, and countdown seconds for `Countdown` mode.",
            ),
        },
        ApiPropDoc {
            name: "on_confirm / on_undo / on_cancel",
            ty: "Fn(&(), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "确认提交、点击撤销（设置 `on_undo` 后自动在 `Done` 面板显示 Undo 按钮）或取消回退时触发的回调。",
                "Callbacks invoked when confirmed, undone (wiring `on_undo` automatically shows the inline Undo button in `Done`), or cancelled.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "在 `Idle` 态展开确认面板；在 `Confirming` 态（`Press` 模式）提交确认，或在 `Hold` 模式按住蓄力、松开回弹。",
                "Opens confirmation from `Idle`; commits in `Press` mode, or holds/rewinds in `Hold` mode.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "在 `Confirming` 或 `Countdown` 倒计时期间立即取消并沿 `spring.smooth` 收拢回 `Idle`。",
                "Cancels `Confirming` or `Countdown` immediately and contracts back to `Idle` along `spring.smooth`.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "组件容器暴露 `Role::Group` 并支持键盘焦点跟踪；展开后具备 `280ms` 防误触保护期（`CONFIRM_MORPH_ARM_SECS`），防止打开点击的尾端误触确认。",
            "Exposes `Role::Group` with focus tracking and a `280ms` arming guard (`CONFIRM_MORPH_ARM_SECS`) so the tail of the opening press cannot misfire Confirm.",
        ),
        Bilingual::new(
            "指针悬停在胶囊上时自动暂停无操作自动收起计时器，遵循 WCAG 2.2.1 时间可调原则；开启 `prefers-reduced-motion` 时跳过宽度弹簧与对勾描边动画。",
            "Hovering pauses the idle auto-dismiss timer (WCAG 2.2.1 Timing Adjustable); honors `prefers-reduced-motion` by skipping width springs and stroke drawing.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "非对称宽度弹簧：胶囊展开变宽时采用 `motion.spring.morph`（`380 / 28`）展现清脆膨胀感，取消或完成后收窄时切换为 `motion.spring.smooth`（`300 / 30`）平稳落位。",
            "Asymmetric width springs: widening uses `motion.spring.morph` (`380 / 28`) while contracting back to `Idle` uses `motion.spring.smooth` (`300 / 30`).",
        ),
        Bilingual::new(
            "长按填充与释放倒带：`Hold` 模式下内部确认胶囊以线性时间轴从左向右推进双层 `ContentMask` 反色遮罩，中途松手沿 `motion.spring.smooth` 倒带归零。",
            "Hold fill & rewind: `Hold` mode advances a dual-layer `ContentMask` linearly while held and rewinds along `motion.spring.smooth` if released early.",
        ),
        Bilingual::new(
            "完成圆盘与手绘对勾：进入 `Done` 后绿色圆盘沿 `motion.spring.bouncy` 弹出，`140ms` 延迟后沿 `300ms ease.enter` 手绘写出完成对勾。",
            "Done disc & drawn tick: the success disc pops with `motion.spring.bouncy`, then draws the checkmark over `300ms ease.enter` after a `140ms` delay.",
        ),
    ],
    responsive: &[Bilingual::new(
        "胶囊保持 `36px` 单行高度并在主轴内联伸缩；建议将 `prompt` 与 `confirm_label` 控制在 2~4 个词以内以适配紧凑卡片。",
        "Maintains a single `36px` row height while morphing width inline; keep `prompt` and `confirm_label` within 2–4 words for compact cards.",
    )],
    performance: &[Bilingual::new(
        "仅在宽度弹簧过渡、长按蓄力或倒计时排空期间请求动画帧，静止在 `Idle` 态时零后台重绘开销。",
        "Requests animation frames only while morphing width, holding, or counting down — zero background redraw cost at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/confirm-morph/confirm-morph.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/confirm-morph/confirm-morph.tsx` & `.module.css`.",
    )],
};

pub struct ConfirmMorphStory {
    cleared_count: usize,
    revoked_count: usize,
    deployed_count: usize,
    last_event_zh: SharedString,
    last_event_en: SharedString,
}

impl ConfirmMorphStory {
    pub fn new() -> Self {
        Self {
            cleared_count: 0,
            revoked_count: 0,
            deployed_count: 0,
            last_event_zh: SharedString::from(
                "点击下方任意胶囊，体验 Press（点击+撤销）、Hold（长按填充）与 Countdown（圆环倒计时）三种原地变形确认流程",
            ),
            last_event_en: SharedString::from(
                "Click any pill below to test Press (+ Undo), Hold-to-fill, and Countdown ring in-place confirmation flows",
            ),
        }
    }
}

impl Render for ConfirmMorphStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let status_text = match locale {
            arc_tokens::Locale::ZhCn => self.last_event_zh.clone(),
            arc_tokens::Locale::EnUs => self.last_event_en.clone(),
        };

        let cleared_badge = match locale {
            arc_tokens::Locale::ZhCn => {
                SharedString::from(format!("已清理 {} 次", self.cleared_count))
            }
            arc_tokens::Locale::EnUs => {
                SharedString::from(format!("Cleared {}×", self.cleared_count))
            }
        };
        let revoked_badge = match locale {
            arc_tokens::Locale::ZhCn => {
                SharedString::from(format!("已吊销 {} 次", self.revoked_count))
            }
            arc_tokens::Locale::EnUs => {
                SharedString::from(format!("Revoked {}×", self.revoked_count))
            }
        };
        let deployed_badge = match locale {
            arc_tokens::Locale::ZhCn => {
                SharedString::from(format!("已发布 {} 次", self.deployed_count))
            }
            arc_tokens::Locale::EnUs => {
                SharedString::from(format!("Deployed {}×", self.deployed_count))
            }
        };

        let controls = div()
            .w_full()
            .max_w(px(760.0))
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .w_full()
                    .px(Spacing::S3)
                    .py(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new("story-cm-cleared-badge", cleared_badge)
                                    .tone(BadgeTone::Neutral),
                            )
                            .child(
                                Badge::new("story-cm-revoked-badge", revoked_badge)
                                    .tone(BadgeTone::Danger),
                            )
                            .child(
                                Badge::new("story-cm-deployed-badge", deployed_badge)
                                    .tone(BadgeTone::Info),
                            ),
                    )
                    .child(
                        Button::new("story-cm-reset")
                            .label(locale.text("重置计数", "Reset"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.cleared_count = 0;
                                this.revoked_count = 0;
                                this.deployed_count = 0;
                                this.last_event_zh = SharedString::from("已重置全部确认计数");
                                this.last_event_en = SharedString::from("Reset all counters");
                                cx.notify();
                            })),
                    ),
            );
        let preview = div().w_full().max_w(px(760.0)).flex().flex_col().gap(Spacing::S3)
            // Row 1: Press + Undo
            .child(
                div()
                    .w_full()
                    .p(Spacing::S4)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(240.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(Spacing::S2)
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .font_semibold()
                                            .text_color(colors.foreground)
                                            .child(locale.text(
                                                "1. 点击确认 + 撤销恢复（Press + Undo）",
                                                "1. Press confirmation + Undo recovery",
                                            )),
                                    )
                                    .child(
                                        Badge::new("story-cm-press-tag", "Press · 280ms guard")
                                            .tone(BadgeTone::Neutral),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(locale.text(
                                        "原地拓宽为询问胶囊，确认后手绘写出绿色对勾并在胶囊内提供 Undo 一键撤回。",
                                        "Widens in place into a prompt pill, draws a green tick on commit, and offers inline Undo.",
                                    )),
                            ),
                    )
                    .child(
                        ConfirmMorph::new(
                            "story-cm-press-undo",
                            locale.text("清理构建缓存", "Clear build cache"),
                        )
                        .confirm_mode(ConfirmMorphMode::Press)
                        .tone(ConfirmMorphTone::Danger)
                        .icon(IconName::Trash)
                        .prompt(locale.text("清除 124 MB？", "Purge 124 MB?"))
                        .confirm_label(locale.text("确认清理", "Clear"))
                        .cancel_label(locale.text("取消", "Cancel"))
                        .pending_label(locale.text("清理中…", "Clearing…"))
                        .done_label(locale.text("缓存已清理", "Cache cleared"))
                        .undo_label(locale.text("撤销", "Undo"))
                        .pending_duration_ms(320)
                        .result_timeout_ms(3800)
                        .on_confirm(cx.listener(|this, _, _, cx| {
                            this.cleared_count += 1;
                            this.last_event_zh = SharedString::from(
                                "已执行「清理构建缓存」——可在胶囊内点击「撤销」恢复",
                            );
                            this.last_event_en = SharedString::from(
                                "Build cache cleared — click Undo inside the pill to restore",
                            );
                            cx.notify();
                        }))
                        .on_undo(cx.listener(|this, _, _, cx| {
                            this.cleared_count = this.cleared_count.saturating_sub(1);
                            this.last_event_zh =
                                SharedString::from("已撤销构建缓存清理，缓存已恢复");
                            this.last_event_en = SharedString::from("Undid build cache purge");
                            cx.notify();
                        })),
                    ),
            )
            // Row 2: Hold mode
            .child(
                div()
                    .w_full()
                    .p(Spacing::S4)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(240.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(Spacing::S2)
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .font_semibold()
                                            .text_color(colors.foreground)
                                            .child(locale.text(
                                                "2. 长按填充确认（Hold inside morph）",
                                                "2. Hold-to-fill inside morphing pill",
                                            )),
                                    )
                                    .child(
                                        Badge::new("story-cm-hold-tag", "Hold · 1.0s")
                                            .tone(BadgeTone::Danger),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(locale.text(
                                        "展开后需按住右侧红色胶囊直至进度填满，中途松开沿 spring.smooth 平滑倒带。",
                                        "Expand first, then press and hold the inner danger pill until filled; releasing early rewinds smoothly.",
                                    )),
                            ),
                    )
                    .child(
                        ConfirmMorph::new(
                            "story-cm-hold-revoke",
                            locale.text("吊销生产密钥", "Revoke API keys"),
                        )
                        .confirm_mode(ConfirmMorphMode::Hold)
                        .tone(ConfirmMorphTone::Danger)
                        .hold_duration_ms(1000)
                        .icon(IconName::Close)
                        .prompt(locale.text("将断开 18 个节点", "Drops 18 nodes"))
                        .confirm_label(locale.text("按住以吊销", "Hold to revoke"))
                        .cancel_label(locale.text("取消", "Cancel"))
                        .pending_label(locale.text("吊销中…", "Revoking…"))
                        .done_label(locale.text("密钥已吊销", "Keys revoked"))
                        .pending_duration_ms(360)
                        .on_confirm(cx.listener(|this, _, _, cx| {
                            this.revoked_count += 1;
                            this.last_event_zh =
                                SharedString::from("生产 API 密钥已完成长按吊销");
                            this.last_event_en = SharedString::from(
                                "Production API keys revoked after hold",
                            );
                            cx.notify();
                        })),
                    ),
            )
            // Row 3: Countdown mode
            .child(
                div()
                    .w_full()
                    .p(Spacing::S4)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(240.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(Spacing::S2)
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .font_semibold()
                                            .text_color(colors.foreground)
                                            .child(locale.text(
                                                "3. 圆环倒计时自动提交（Countdown ring）",
                                                "3. Countdown ring auto-commit",
                                            )),
                                    )
                                    .child(
                                        Badge::new("story-cm-countdown-tag", "Countdown · 4s")
                                            .tone(BadgeTone::Info),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(locale.text(
                                        "点击确认后启动 4 秒圆环排空倒计时，归零时自动触发边缘发布，期间可随时点击「中止」撤回。",
                                        "Starts a 4-second draining ring and auto-commits at zero unless aborted.",
                                    )),
                            ),
                    )
                    .child(
                        ConfirmMorph::new(
                            "story-cm-countdown-deploy",
                            locale.text("发布至边缘节点", "Deploy to edge"),
                        )
                        .confirm_mode(ConfirmMorphMode::Countdown)
                        .tone(ConfirmMorphTone::Neutral)
                        .countdown(4)
                        .icon(IconName::Check)
                        .prompt(locale.text("推送至全球节点？", "Push to global PoPs?"))
                        .confirm_label(locale.text("开始发布", "Deploy"))
                        .countdown_label(locale.text("即将发布", "Deploying"))
                        .cancel_label(locale.text("中止", "Abort"))
                        .pending_label(locale.text("同步节点中…", "Syncing edge…"))
                        .done_label(locale.text("已发布上线", "Live on edge"))
                        .pending_duration_ms(400)
                        .on_confirm(cx.listener(|this, _, _, cx| {
                            this.deployed_count += 1;
                            this.last_event_zh =
                                SharedString::from("倒计时结束，已自动发布至边缘节点");
                            this.last_event_en = SharedString::from(
                                "Countdown finished — automatically deployed to edge",
                            );
                            cx.notify();
                        }))
                        .on_cancel(cx.listener(|this, _, _, cx| {
                            this.last_event_zh =
                                SharedString::from("已在倒计时期间中止边缘节点发布");
                            this.last_event_en = SharedString::from(
                                "Aborted edge deployment during countdown",
                            );
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(status_text),
            );

        ComponentDocPage::new(&CONFIRM_MORPH_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{ElementId, TestAppContext, size, test::TestWindowExt as _};
    use std::time::Duration;

    fn press_part(name: &'static str) -> ElementId {
        ElementId::NamedChild(ElementId::from("story-cm-press-undo").into(), name.into())
    }

    #[gpui_kit::test]
    fn confirm_morph_gallery_preview_click_confirm_and_undo(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, window) = cx.add_window_view(|_, _| ConfirmMorphStory::new());
        window.simulate_resize(size(px(1000.0), px(1200.0)));
        for theme in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
            window.update(|w, cx| {
                install_arc_theme(theme, Accent::Neutral, cx);
                w.render_frame(cx);
                w.render_frame(cx);
                let frame = w.find("doc-preview-frame-confirm-morph").bounds();
                assert_eq!(frame.size.height, px(360.0));
                let trigger = w.find(press_part("trigger-btn")).bounds();
                assert!(frame.contains(&trigger.center()));
                w.click(press_part("trigger-btn"), cx);
                w.render_frame(cx);
                assert!(w.try_find(press_part("cancel-btn")).is_some());
                w.click(press_part("cancel-btn"), cx);
                assert!(w.try_find(press_part("trigger-btn")).is_some());
                w.click(press_part("trigger-btn"), cx);
                assert_eq!(w.find("doc-preview-frame-confirm-morph").bounds(), frame);
            });
            window.executor().advance_clock(Duration::from_millis(350));
            window.update(|w, cx| {
                w.click(press_part("confirm-btn"), cx);
            });
            window.executor().advance_clock(Duration::from_millis(400));
            window.update(|w, cx| {
                w.render_frame(cx);
            });
            // 完成回调通过 window.defer 派发，需退出本次绘制更新后再检查宿主状态。
            window.update(|w, cx| {
                assert_eq!(view.read(cx).cleared_count, 1);
                w.click(press_part("undo-btn"), cx);
            });
            window.executor().advance_clock(Duration::from_millis(400));
            window.update(|w, cx| {
                w.render_frame(cx);
            });
            window.update(|w, cx| {
                assert_eq!(view.read(cx).cleared_count, 0);
                assert!(w.try_find(press_part("trigger-btn")).is_some());
            });
        }
    }
}
