//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `alert`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Alert, AlertTone, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const ALERT_DOC: ComponentDoc = ComponentDoc {
    id: "alert",
    stage: "P2",
    registry_id: "alert",
    name: Bilingual::new("提示条 Alert", "Alert"),
    description: Bilingual::new(
        "行内状态提示：语义色图标、标题与可选说明；可关闭的提示条以 `spring.smooth` 折叠高度并淡出，下方内容平滑补位而非跳变。",
        "Inline status message with tone icon, title and optional details; dismissible alerts collapse height on `spring.smooth` while fading so content below closes the gap.",
    ),
    preview_code: r#"Alert::new("deploy", "部署失败")
    .tone(AlertTone::Danger)
    .description("构建以退出码 1 结束。")
    .open(self.open)
    .on_dismiss(cx.listener(|this, _, _, cx| {
        this.open = false;
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "需要在页面流中持续展示的状态、警告或错误说明。",
        "Persistent in-flow status, warning, or error messages.",
    )],
    when_not_to_use: &[Bilingual::new(
        "短暂的操作反馈——应使用 Toast stack。",
        "Transient action feedback — use Toast stack.",
    )],
    usage_intro: Bilingual::new(
        "用 `.tone(...)` 选择语义，`.description(...)` 追加说明；`.on_dismiss(...)` 启用关闭按钮，受控场景配合 `.open(bool)`。",
        "Pick `.tone(...)`, add `.description(...)`; `.on_dismiss(...)` enables the close button, pair with `.open(bool)` for controlled use.",
    ),
    usage_code: r#"use arc_ui::{Alert, AlertTone};

Alert::new("saved", "已保存").tone(AlertTone::Success)"#,
    api_props: &[
        ApiPropDoc {
            name: ".tone(AlertTone)",
            ty: "Info | Success | Warning | Danger",
            default: "Info",
            description: Bilingual::new("图标语义色。", "Icon tone."),
        },
        ApiPropDoc {
            name: ".description(text)",
            ty: "SharedString",
            default: "None",
            description: Bilingual::new("标题下方的说明。", "Details below the title."),
        },
        ApiPropDoc {
            name: ".open(bool) / .on_dismiss(fn)",
            ty: "bool / Fn(&(), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "受控显隐与关闭回调；未传 `open` 时自管理关闭状态。",
                "Controlled presence and dismiss callback; self-managed when `open` is omitted.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "关闭按钮提供 `Dismiss: <标题>` 无障碍名称；状态不只靠颜色，图标形状随语义变化。",
        "Dismiss button is named `Dismiss: <title>`; tone is conveyed by icon shape as well as color.",
    )],
    motion: &[Bilingual::new(
        "关闭：高度沿 `motion.spring.smooth` 收至 0，同时按 `duration.exit` 淡出；重新打开按 `duration.standard` 淡入。减弱动画下即时切换。",
        "Dismiss: height springs to 0 on `motion.spring.smooth` while fading over `duration.exit`; reopening fades in over `duration.standard`. Instant under reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "全宽，说明文字自动换行，高度由内容测量决定。",
        "Full-width; copy wraps and height follows measured content.",
    )],
    performance: &[Bilingual::new(
        "静止时不设固定高度、不请求帧；仅折叠/展开动画期间驱动弹簧。",
        "At rest it uses natural height with no frame requests; springs run only while collapsing or expanding.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/alert/alert.tsx`；本地设计：图标/文案的模糊换入与 `危险` 的 `role=alert` 实时区域简化（GPUI 无 live region），仅保留折叠动效。",
        "Upstream: `Arc源码/arc-library/registry/components/alert/alert.tsx`; local design: text/icon blur-swaps and `role=alert` live regions are omitted (no GPUI live region); the collapse motion is kept.",
    )],
};

pub struct AlertStory {
    open: bool,
}

impl AlertStory {
    pub fn new() -> Self {
        Self { open: true }
    }
}

impl Render for AlertStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div().max_w(px(520.0)).child(
                    Alert::new(
                        "story-alert-info",
                        locale.text("有新版本可用", "Update available"),
                    )
                    .tone(AlertTone::Info)
                    .description(locale.text(
                        "重启应用即可应用最新改动。",
                        "Restart the app to apply the latest changes.",
                    )),
                ),
            )
            .child(
                div().max_w(px(520.0)).child(
                    Alert::new("story-alert-success", locale.text("已保存", "Saved"))
                        .tone(AlertTone::Success),
                ),
            )
            .child(
                div().max_w(px(520.0)).child(
                    Alert::new(
                        "story-alert-warning",
                        locale.text("配额即将用尽", "Quota almost used"),
                    )
                    .tone(AlertTone::Warning)
                    .description(locale.text("本月已使用 92%。", "You have used 92% this month."))
                    .dismissible(true),
                ),
            )
            .child(
                div().max_w(px(520.0)).child(
                    Alert::new(
                        "story-alert-danger",
                        locale.text("部署失败", "Deploy failed"),
                    )
                    .tone(AlertTone::Danger)
                    .description(locale.text(
                        "构建以退出码 1 结束，请查看日志。",
                        "Build exited with code 1. Check the logs.",
                    ))
                    .open(self.open)
                    .on_dismiss(cx.listener(|this, _, _, cx| {
                        this.open = false;
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().child(
                    Button::new("story-alert-reopen")
                        .label(locale.text("重新显示错误提示", "Show error alert again"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open = true;
                            cx.notify();
                        })),
                ),
            );

        ComponentDocPage::new(&ALERT_DOC, preview)
    }
}
