//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `text-reveal`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, TextReveal, TextRevealLevel};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const TEXT_REVEAL_DOC: ComponentDoc = ComponentDoc {
    id: "text-reveal",
    stage: "P2",
    registry_id: "text-reveal",
    name: Bilingual::new("文字揭示 Text reveal", "Text reveal"),
    description: Bilingual::new(
        "挂载时每个词从自己的裁剪框里升起，同时从柔和模糊中变清晰、由透明变实——一次性的入场，给短标题一个语气。",
        "On mount every word rises out of its own clip while sharpening from a soft blur and fading in — a one-shot entrance that gives short headlines their tone.",
    ),
    preview_code: r#"TextReveal::new("headline", "动效是界面的语气\n而不是装饰")
    .level(TextRevealLevel::H1)
    .delay(0.1)"#,
    when_to_use: &[Bilingual::new(
        "首屏标题、章节开头等需要一次引人注意的短句。",
        "Hero titles and chapter openers where a short sentence deserves attention once.",
    )],
    when_not_to_use: &[Bilingual::new(
        "正文段落、反复更新的文案，或用户会反复回到的界面。",
        "Body copy, frequently updated strings, or screens the user returns to constantly.",
    )],
    usage_intro: Bilingual::new(
        "按词拆分后依次升起，`\\n` 表示强制换行；改变传入文本或重新创建（换 id）即可重播。`.level(...)` 决定语义角色、默认字号与模糊强度。",
        "Words rise in sequence, `\\n` forces a line break, and changing the text or remounting (new id) replays it. `.level(...)` sets the semantic role, default size and blur strength.",
    ),
    usage_code: r#"use arc_ui::{TextReveal, TextRevealLevel};

TextReveal::new("title", "慢下来\n才看得见细节")
    .level(TextRevealLevel::H1)
    .delay(0.15)"#,
    api_props: &[
        ApiPropDoc {
            name: "TextReveal::new(id, text)",
            ty: "&str | String",
            default: "—",
            description: Bilingual::new(
                "要揭示的文本，`\\n` 强制换行。",
                "Copy to reveal; `\\n` forces a line break.",
            ),
        },
        ApiPropDoc {
            name: ".level(TextRevealLevel)",
            ty: "H1 | H2 | H3 | Paragraph",
            default: "H2",
            description: Bilingual::new(
                "语义角色、默认字号（52/36/28/16px）与模糊（8/8/8/4px）。",
                "Semantic role, default size (52/36/28/16px) and blur (8/8/8/4px).",
            ),
        },
        ApiPropDoc {
            name: ".delay(secs)",
            ty: "f64",
            default: "0.0",
            description: Bilingual::new(
                "首个词升起前的等待。",
                "Wait before the first word rises.",
            ),
        },
        ApiPropDoc {
            name: ".text_size(px)",
            ty: "Pixels",
            default: "按 level",
            description: Bilingual::new("字号覆盖。", "Size override."),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "整句作为标题/段落角色的无障碍名称，读屏一次读出整句而不是逐词朗读；视觉裁剪层不参与朗读。",
        "The sentence is the accessible name of a heading/paragraph, so it is announced once rather than word by word; the clipped visual layer is not announced.",
    )],
    motion: &[Bilingual::new(
        "上升 `0.76s` / `ease.enter`（0.62em）、淡入 `0.44s` / `ease.standard`、清晰化 `0.58s` / `ease.enter`；词间错层 `min(40ms, 480ms/词数)`。减弱动画只保留 `duration.fast` 淡入。",
        "Rise `0.76s` / `ease.enter` (0.62em), fade `0.44s` / `ease.standard`, focus `0.58s` / `ease.enter`; stagger `min(40ms, 480ms/words)`. Reduced motion keeps only the `duration.fast` fade.",
    )],
    responsive: &[Bilingual::new(
        "最大宽度约 24ch，超出自动换行；逐词排列避免行内文字重排跳动。",
        "Capped near 24ch and wraps; per-word layout keeps lines from reflowing mid-animation.",
    )],
    performance: &[Bilingual::new(
        "仅入场期间请求帧，所有轨道结束后不再读取时钟；静止时没有额外图层。",
        "Frames are requested only during the entrance; once every track settles the clock is no longer read and no extra layers remain.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/text-reveal/text-reveal.tsx`；本地设计：裁剪框无 `mask-image` 羽化（硬裁剪），未实现 `text-wrap: balance`，模糊以统一透明度降级模拟。",
        "Upstream: `Arc源码/arc-library/registry/components/text-reveal/text-reveal.tsx`; local design: the clip has no `mask-image` feather (hard clip), `text-wrap: balance` is not available, and blur uses the unified opacity fallback.",
    )],
};

pub struct TextRevealStory {
    generation: usize,
    delayed: usize,
}

impl TextRevealStory {
    pub fn new() -> Self {
        Self {
            generation: 0,
            delayed: 0,
        }
    }
}

impl Render for TextRevealStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let headline_id = SharedString::from(format!("story-text-reveal-{}", self.generation));
        let delayed_id = SharedString::from(format!("story-text-reveal-delay-{}", self.delayed));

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
                    .gap(Spacing::S4)
                    .child(
                        TextReveal::new(
                            headline_id,
                            locale.text(
                                "动效是界面的语气\n而不是装饰",
                                "Motion is the interface's tone\nnot decoration",
                            ),
                        )
                        .level(TextRevealLevel::H1),
                    )
                    .child(
                        Button::new("story-reveal-replay")
                            .label(locale.text("重播", "Replay"))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.generation += 1;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("延迟 0.25s 的 H3", "H3 with a 0.25s delay")),
                    )
                    .child(
                        TextReveal::new(
                            delayed_id,
                            locale.text(
                                "延迟让标题等页面就位后再开口。",
                                "A delay lets the headline speak once the page has settled.",
                            ),
                        )
                        .level(TextRevealLevel::H3)
                        .delay(0.25),
                    )
                    .child(
                        Button::new("story-reveal-delay")
                            .label(locale.text("重播延迟版", "Replay delayed"))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.delayed += 1;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("段落级（4px 模糊）", "Paragraph level (4px blur)")),
                    )
                    .child(
                        TextReveal::new(
                            "story-text-reveal-paragraph",
                            locale.text(
                                "段落用更小的字号与更轻的模糊，仍然逐词升起，读起来像被轻声说出。",
                                "Paragraphs use a smaller size and lighter blur while still rising word by word.",
                            ),
                        )
                        .level(TextRevealLevel::Paragraph),
                    ),
            );

        ComponentDocPage::new(&TEXT_REVEAL_DOC, preview)
    }
}
