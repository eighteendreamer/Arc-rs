//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `text-shimmer`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, TextShimmer};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const TEXT_SHIMMER_DOC: ComponentDoc = ComponentDoc {
    id: "text-shimmer",
    stage: "P2",
    registry_id: "text-shimmer",
    name: Bilingual::new("状态扫光 Text shimmer", "Text shimmer"),
    description: Bilingual::new(
        "一条安静的光带扫过短状态行（如「正在思考」「正在生成摘要」），说明工作仍在进行；底色为 12% 文字色混入 `text-muted` 的低调灰，光带使用当前文字色。",
        "A calm light band sweeps across a short status line such as \"Thinking\" to show work is ongoing; the base is 12% text colour mixed into `text-muted` and the band uses the current text colour.",
    ),
    preview_code: r#"TextShimmer::new("status", "正在生成摘要")
    .active(self.generating)
    .duration(1.8)"#,
    when_to_use: &[Bilingual::new(
        "等待中的一行状态说明，需要表示「仍在进行」而不是进度百分比。",
        "A one-line status while waiting, where \"still working\" matters more than a percentage.",
    )],
    when_not_to_use: &[Bilingual::new(
        "可量化的进度——使用 Progress；需要强调的标题——使用 Text reveal。",
        "Measurable progress — use Progress; headlines that need emphasis — use Text reveal.",
    )],
    usage_intro: Bilingual::new(
        "`.active(false)` 让光带停下并把文字落回实色（0.36s），避免硬切；`.duration(...)` 控制单次扫过时长，扫完休息 32% 后再次开始。",
        "`.active(false)` stops the band and settles the text to solid over 0.36s instead of hard-cutting; `.duration(...)` sets one pass, after which it rests 32% before the next.",
    ),
    usage_code: r#"use arc_ui::TextShimmer;

TextShimmer::new("status", "正在思考")
    .active(true)
    .duration(1.8)"#,
    api_props: &[
        ApiPropDoc {
            name: "TextShimmer::new(id, text)",
            ty: "&str | String",
            default: "—",
            description: Bilingual::new(
                "状态文案，建议保持一行。",
                "Status copy; keep it to one short line.",
            ),
        },
        ApiPropDoc {
            name: ".active(bool)",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "是否持续扫光；关闭时文字落回实色。",
                "Whether to keep sweeping; turning it off settles the text to solid.",
            ),
        },
        ApiPropDoc {
            name: ".duration(secs)",
            ty: "f64",
            default: "1.8",
            description: Bilingual::new("单次扫过时长。", "Seconds for one sweep."),
        },
        ApiPropDoc {
            name: ".text_size(px)",
            ty: "Pixels",
            default: "14px",
            description: Bilingual::new("字号覆盖。", "Size override."),
        },
        ApiPropDoc {
            name: ".role(Role)",
            ty: "Role",
            default: "Label",
            description: Bilingual::new(
                "无障碍角色，长句可传 `Role::Paragraph`。",
                "Accessibility role; pass `Role::Paragraph` for longer copy.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "状态文案作为无障碍名称；GPUI 无 `aria-busy`，请在完成后由调用方自己的区域播报结果。",
        "The status copy is the accessible name; GPUI has no `aria-busy`, so announce completion from the caller's own region.",
    )],
    motion: &[Bilingual::new(
        "线性扫过 `duration`（默认 1.8s），随后静止 32% 时长；关闭时底色按 0.36s / `ease.standard` 落回实色。减弱动画下不扫光、直接实色。",
        "A linear pass over `duration` (1.8s default) then a 32% rest; disabling settles the base over 0.36s / `ease.standard`. Reduced motion never sweeps and stays solid.",
    )],
    responsive: &[Bilingual::new(
        "不换行，最大宽度约 32em；超长状态文案请改用普通文本。",
        "Never wraps and caps near 32em; use plain text for longer status copy.",
    )],
    performance: &[Bilingual::new(
        "仅当 `active`、可见且允许动效时请求帧；静止后无额外绘制。",
        "Frames are requested only while active, visible and motion is allowed; nothing extra paints at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/text-shimmer/text-shimmer.tsx`；本地设计：GPUI 无 `background-clip: text`，光带按每个字形的估算步进给字符上色（非渐变采样），省略标签退出的上升/模糊、逐字运动模糊与行宽弹簧。",
        "Upstream: `Arc源码/arc-library/registry/components/text-shimmer/text-shimmer.tsx`; local design: GPUI lacks `background-clip: text`, so the band tints each glyph by its estimated advance instead of sampling a gradient; the label exit, per-glyph motion blur and width spring are omitted.",
    )],
};

pub struct TextShimmerStory {
    generating: bool,
    phase: usize,
    fast: bool,
}

impl TextShimmerStory {
    pub fn new() -> Self {
        Self {
            generating: true,
            phase: 0,
            fast: false,
        }
    }
}

impl Render for TextShimmerStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let phase_label = match self.phase % 3 {
            0 => locale.text("正在生成摘要", "Generating summary"),
            1 => locale.text("正在检索 12 个文件", "Searching 12 files"),
            _ => locale.text("即将完成", "Almost done"),
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        TextShimmer::new("story-shimmer-main", phase_label)
                            .active(self.generating)
                            .duration(if self.fast { 0.9 } else { 1.8 })
                            .text_size(Typography::TEXT_BASE),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-shimmer-toggle")
                                    .label(if self.generating {
                                        locale.text("结束任务", "Finish")
                                    } else {
                                        locale.text("重新开始", "Restart")
                                    })
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.generating = !this.generating;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-shimmer-next")
                                    .label(locale.text("换文案", "Change copy"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.phase += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-shimmer-speed")
                                    .label(if self.fast {
                                        locale.text("1.8s 扫过", "1.8s pass")
                                    } else {
                                        locale.text("0.9s 扫过", "0.9s pass")
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.fast = !this.fast;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("不同字号与角色", "Sizes and roles")),
                    )
                    .child(
                        TextShimmer::new(
                            "story-shimmer-h2",
                            locale.text("正在分析项目结构", "Analyzing the project"),
                        )
                        .active(self.generating)
                        .text_size(Typography::TEXT_2XL),
                    )
                    .child(
                        TextShimmer::new(
                            "story-shimmer-small",
                            locale.text(
                                "同步令牌与组件清单…",
                                "Syncing tokens and the component list…",
                            ),
                        )
                        .active(self.generating)
                        .text_size(Typography::TEXT_XS),
                    ),
            );

        ComponentDocPage::new(&TEXT_SHIMMER_DOC, preview)
    }
}
