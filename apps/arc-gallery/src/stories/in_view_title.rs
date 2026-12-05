//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `in-view-title`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, InViewTitle, InViewTitleLevel, InViewTitleVariant,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const IN_VIEW_TITLE_DOC: ComponentDoc = ComponentDoc {
    id: "in-view-title",
    stage: "P2",
    registry_id: "in-view-title",
    name: Bilingual::new("入场标题 In-view title", "In-view title"),
    description: Bilingual::new(
        "滚动进入视口（45% 可见）时揭示一次的分节标题。`blur` 逐词变清晰（默认，适合多数标题），`word` 与 `line` 从裁剪框升起（编辑风格），`tracking` 收紧字距，`wipe` 从左到右柔和揭开。已在视口上方的标题立即显示。",
        "A section title that reveals once it scrolls into view (45% visible). `blur` sharpens word by word (default), `word`/`line` rise out of a clip, `tracking` opens tight letter spacing and `wipe` uncovers softly from left to right. Titles already above the viewport show immediately.",
    ),
    preview_code: r#"InViewTitle::new("section", "为桌面端写的动效")
    .variant(InViewTitleVariant::Blur)
    .level(InViewTitleLevel::H2)
    .once(true)"#,
    when_to_use: &[Bilingual::new(
        "长页面里的章节标题，希望滚动到此处时有一次克制的入场。",
        "Section headings in long pages that deserve one restrained entrance when scrolled to.",
    )],
    when_not_to_use: &[Bilingual::new(
        "首屏已在视口内的标题——使用 Text reveal 更直接。",
        "Above-the-fold titles already in view — use Text reveal instead.",
    )],
    usage_intro: Bilingual::new(
        "`.variant(...)` 选择揭示方式，`Line` 变体用 `.lines([...])` 指定断行；`.once(false)` 让每次进入都重播。",
        "Pick a `.variant(...)`; the `Line` variant takes explicit breaks via `.lines([...])`; `.once(false)` replays on every entry.",
    ),
    usage_code: r#"use arc_ui::{InViewTitle, InViewTitleVariant};

InViewTitle::new("features", "每一帧都值得")
    .variant(InViewTitleVariant::Wipe)
    .lines(["每一帧", "都值得"])"#,
    api_props: &[
        ApiPropDoc {
            name: "InViewTitle::new(id, text)",
            ty: "&str | String",
            default: "—",
            description: Bilingual::new("标题文本。", "Title copy."),
        },
        ApiPropDoc {
            name: ".variant(InViewTitleVariant)",
            ty: "Word | Line | Blur | Tracking | Wipe",
            default: "Blur",
            description: Bilingual::new("揭示方式。", "Reveal style."),
        },
        ApiPropDoc {
            name: ".level(InViewTitleLevel)",
            ty: "H1 | H2 | H3",
            default: "H2",
            description: Bilingual::new("默认字号 52/36/28px。", "Default size 52/36/28px."),
        },
        ApiPropDoc {
            name: ".lines(iter)",
            ty: "IntoIterator<Item = &str>",
            default: "[]",
            description: Bilingual::new(
                "`Line` 变体的显式断行。",
                "Explicit breaks for the `Line` variant.",
            ),
        },
        ApiPropDoc {
            name: ".once(bool)",
            ty: "bool",
            default: "true",
            description: Bilingual::new("是否只揭示一次。", "Whether to reveal only once."),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "标题以 `Heading` 角色暴露完整文本，读屏一次读出整句；视觉分层不参与朗读。",
        "The title is a `Heading` with the whole sentence as its name, so it is announced once; visual layers are not read.",
    )],
    motion: &[Bilingual::new(
        "不透明度先行（`settle × 0.56`）、模糊次之（`× 0.78`）、变换最后落定（`settle`）；`settle` 为 0.80/0.86/1.00/0.90s，词间错层 `min(60ms, 400ms/词数)`。减弱动画下直接显示。",
        "Opacity leads (`settle × 0.56`), the filter clears next (`× 0.78`) and the transform settles last (`settle` of 0.80/0.86/1.00/0.90s); word stagger is `min(60ms, 400ms/words)`. Reduced motion shows instantly.",
    )],
    responsive: &[Bilingual::new(
        "标题占满容器宽度并按词/行换行；`Tracking` 与 `Wipe` 保持单行。",
        "Fills the container and wraps per word/line; `Tracking` and `Wipe` stay on one line.",
    )],
    performance: &[Bilingual::new(
        "仅在揭示未收敛时请求帧；静止后不再读取时钟。",
        "Frames are requested only until the reveal settles; the clock is not read at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/in-view-title/in-view-title.tsx`；本地设计：无 `mask-image`（裁剪为硬边，`wipe` 用逐字软边模拟），省略服务端 2.4s 兜底计时与隐藏时的退场动画（触发在视口外）。",
        "Upstream: `Arc源码/arc-library/registry/components/in-view-title/in-view-title.tsx`; local design: no `mask-image` (hard clips, `wipe` emulated per glyph), and the 2.4s server fallback plus the hide animation are omitted (the trigger is off-screen).",
    )],
};

const VARIANTS: &[(InViewTitleVariant, &str, &str)] = &[
    (
        InViewTitleVariant::Blur,
        "Blur · 逐词变清晰",
        "Blur · sharpens word by word",
    ),
    (
        InViewTitleVariant::Word,
        "Word · 逐词升起",
        "Word · rises word by word",
    ),
    (
        InViewTitleVariant::Line,
        "Line · 整行升起",
        "Line · rises line by line",
    ),
    (
        InViewTitleVariant::Tracking,
        "Tracking · 收紧字距",
        "Tracking · tightens spacing",
    ),
    (
        InViewTitleVariant::Wipe,
        "Wipe · 从左揭开",
        "Wipe · uncovers from the left",
    ),
];

pub struct InViewTitleStory {
    generation: usize,
    replay: bool,
}

impl InViewTitleStory {
    pub fn new() -> Self {
        Self {
            generation: 0,
            replay: false,
        }
    }
}

impl Render for InViewTitleStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let generation = self.generation;

        let mut list = div().flex().flex_col().gap(Spacing::S8);
        for (index, (variant, zh, en)) in VARIANTS.iter().enumerate() {
            let id = SharedString::from(format!("story-in-view-{generation}-{index}"));
            let mut title = InViewTitle::new(id, locale.text(zh, en))
                .variant(*variant)
                .level(InViewTitleLevel::H3)
                .once(!self.replay);
            if *variant == InViewTitleVariant::Line {
                title = title.lines([
                    locale.text("每一行都", "Every line"),
                    locale.text("值得一个节拍", "deserves a beat"),
                ]);
            }
            list = list.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("向下滚动触发揭示", "Scroll down to reveal")),
                    )
                    .child(title),
            );
        }

        let controls = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("story-in-view-replay")
                            .label(locale.text("重播全部", "Replay all"))
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.generation += 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("story-in-view-repeat")
                            .label(if self.replay {
                                locale.text("每次进入都重播", "Replays on every entry")
                            } else {
                                locale.text("只揭示一次", "Reveals once")
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.replay = !this.replay;
                                this.generation += 1;
                                cx.notify();
                            })),
                    ),
            );
        // 保留内部滚动距离，让标题在进入展示区域时触发揭示。
        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(div().h(px(260.0)).flex_none())
            .child(list)
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(locale.text(
                        "已经滚过的标题会被视为可见，不会一直隐藏。",
                        "Titles already scrolled past count as visible and never stay hidden.",
                    )),
            );

        ComponentDocPage::new(&IN_VIEW_TITLE_DOC, preview).preview_controls(controls)
    }
}
