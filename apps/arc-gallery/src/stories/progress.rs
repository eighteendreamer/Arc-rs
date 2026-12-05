//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `progress`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, Progress};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const PROGRESS_DOC: ComponentDoc = ComponentDoc {
    id: "progress",
    stage: "P2",
    registry_id: "progress",
    name: Bilingual::new("进度条 Progress", "Progress"),
    description: Bilingual::new(
        "7px 细长确定性进度条：一根 `spring.smooth` 弹簧同时驱动填充与计数百分比，完成时填充色渐变为成功色并在数字旁落下一枚对勾。",
        "Slim 7px determinate bar: one `spring.smooth` spring drives both fill and the counted percentage; on completion the fill turns success-green and a check settles in.",
    ),
    preview_code: r#"Progress::new("upload")
    .label("上传中")
    .show_value(true)
    .value(self.percent)"#,
    when_to_use: &[Bilingual::new(
        "进度已知的任务：上传、安装、分步向导完成度。",
        "Tasks with known progress: uploads, installs, wizard completion.",
    )],
    when_not_to_use: &[Bilingual::new(
        "进度未知的等待——应使用 Skeleton 或加载指示器。",
        "Unknown-duration waits — use Skeleton or a spinner.",
    )],
    usage_intro: Bilingual::new(
        "传入 `.value(n)` 与可选 `.max(n)`；`.label(...)` 与 `.show_value(true)` 在条上方显示文字与计数。",
        "Pass `.value(n)` and optional `.max(n)`; `.label(...)` and `.show_value(true)` render copy and count above the bar.",
    ),
    usage_code: r#"use arc_ui::Progress;

Progress::new("install").value(64.0).show_value(true)"#,
    api_props: &[
        ApiPropDoc {
            name: ".value(f32) / .max(f32)",
            ty: "f32",
            default: "0 / 100",
            description: Bilingual::new(
                "当前值与上限，自动夹取到 `0..=max`。",
                "Current value and maximum, clamped to `0..=max`.",
            ),
        },
        ApiPropDoc {
            name: ".label(text)",
            ty: "SharedString",
            default: "None",
            description: Bilingual::new(
                "条上方左侧说明文字。",
                "Copy above the bar, left aligned.",
            ),
        },
        ApiPropDoc {
            name: ".show_value(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "在右侧显示弹簧计数百分比，完成后追加对勾。",
                "Shows the spring-counted percentage on the right, plus a check on completion.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "数值以文本形式（`NN%`）暴露，填充色与轨道满足非文本对比度；完成态同时使用对勾而非仅靠颜色。",
        "Value is exposed as text (`NN%`); completion uses a check mark rather than color alone.",
    )],
    motion: &[
        Bilingual::new(
            "填充与计数由同一 `motion.spring.smooth` 弹簧驱动，从左侧滑入，圆角端永不缩放变形。",
            "Fill and count share one `motion.spring.smooth` spring; the fill slides from the left so its rounded end never scales.",
        ),
        Bilingual::new(
            "完成时填充色 `accent -> success` 渐变，对勾延迟落下；减弱动画下即时切换。",
            "Completion cross-fades `accent -> success` and settles the check; snaps under reduced motion.",
        ),
    ],
    responsive: &[Bilingual::new(
        "全宽自适应父容器，轨道高度恒为 7px。",
        "Full-width with a constant 7px track.",
    )],
    performance: &[Bilingual::new(
        "单 Canvas 绘制填充，仅在数值变化期间请求动画帧。",
        "Single canvas fill; frames requested only while the value is animating.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/progress/progress.tsx`；标签文字切换的模糊换入动效按方案降级为直接替换（本地设计）。",
        "Upstream: `Arc源码/arc-library/registry/components/progress/progress.tsx`; the label text blur-swap is simplified to a direct replace (local design).",
    )],
};

pub struct ProgressStory {
    percent: f32,
}

impl ProgressStory {
    pub fn new() -> Self {
        Self { percent: 36.0 }
    }
}

impl Render for ProgressStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let btn = |id: &'static str, label: &'static str, delta: f32, cx: &mut Context<Self>| {
            Button::new(id)
                .label(label)
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.percent = (this.percent + delta).clamp(0.0, 100.0);
                    cx.notify();
                }))
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div().max_w(px(420.0)).child(
                    Progress::new("story-progress")
                        .label(locale.text("正在上传资源包", "Uploading bundle"))
                        .show_value(true)
                        .value(self.percent),
                ),
            );
        let controls = div().child(
            div()
                .flex()
                .gap(Spacing::S2)
                .child(btn("story-progress-minus", "-20%", -20.0, cx))
                .child(btn("story-progress-plus", "+20%", 20.0, cx))
                .child(btn("story-progress-done", "100%", 100.0, cx)),
        );

        ComponentDocPage::new(&PROGRESS_DOC, preview).preview_controls(controls)
    }
}
