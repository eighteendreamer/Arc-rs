//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `slot-text`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, SlotAlign, SlotText};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const SLOT_TEXT_DOC: ComponentDoc = ComponentDoc {
    id: "slot-text",
    stage: "P2",
    registry_id: "slot-text",
    name: Bilingual::new("老虎机文字 Slot text", "Slot text"),
    description: Bilingual::new(
        "每个字符是一只老虎机滚轮：数字朝数字变化的方向循环滚动、字母在自己的字母表里洗牌，滚轮从左到右依次停稳，缓动快速起步、柔和落地且不过冲。",
        "Every character is a slot reel: digits count through the wheel in the direction the number moved, letters shuffle through their alphabet, and reels stop left to right with a fast-out, soft-landing ease that never overshoots.",
    ),
    preview_code: r#"SlotText::new("price", self.price)
    .align(SlotAlign::End)
    .duration(0.9)
    .stagger(0.07)"#,
    when_to_use: &[Bilingual::new(
        "价格、统计与发布时刻——变化本身值得一个节拍。",
        "Prices, stats and launch moments where the change deserves a beat.",
    )],
    when_not_to_use: &[Bilingual::new(
        "长段落或被频繁更新的数值——逐字滚轮会分散注意力且成本更高。",
        "Long paragraphs or rapidly updated numbers — per-character reels distract and cost more.",
    )],
    usage_intro: Bilingual::new(
        "传入字符串或数字；数字默认按 `en-US` 分组，可用 `.format(fn)` 覆盖。`.align(SlotAlign::End)` 让数字增长时在左侧增加滚轮。",
        "Pass a string or number; numbers use `en-US` grouping unless `.format(fn)` overrides it. `.align(SlotAlign::End)` adds reels on the left as numbers grow.",
    ),
    usage_code: r#"use arc_ui::{SlotAlign, SlotText};

SlotText::new("price", 12480.0)
    .align(SlotAlign::End)
    .spins(1)
    .format(|value| format!("¥{value:.0}"))"#,
    api_props: &[
        ApiPropDoc {
            name: "SlotText::new(id, value)",
            ty: "&str | String | f64",
            default: "—",
            description: Bilingual::new(
                "展示值：数字会被格式化，字符串原样渲染。",
                "Value: numbers are formatted, strings render as they are.",
            ),
        },
        ApiPropDoc {
            name: ".format(fn)",
            ty: "Fn(f64) -> String",
            default: "en-US 分组",
            description: Bilingual::new("数字格式化回调。", "Number formatter callback."),
        },
        ApiPropDoc {
            name: ".duration(secs) / .stagger(secs)",
            ty: "f64",
            default: "0.9 / 0.07",
            description: Bilingual::new(
                "首只滚轮时长与相邻滚轮停机间隔。",
                "First reel duration and the gap between reels stopping.",
            ),
        },
        ApiPropDoc {
            name: ".spins(n)",
            ty: "usize",
            default: "1",
            description: Bilingual::new("落定前额外整圈数。", "Extra full turns before landing."),
        },
        ApiPropDoc {
            name: ".align(SlotAlign)",
            ty: "Start | End",
            default: "数字 End / 文本 Start",
            description: Bilingual::new(
                "长度变化时从哪一端对齐滚轮。",
                "Which end reels are matched from when the length changes.",
            ),
        },
        ApiPropDoc {
            name: ".announce(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "变更时把完整文本交给读屏（GPUI 以无障碍名称承载）。",
                "Hands the full text to screen readers on change (GPUI exposes it as the accessible name).",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "整段文本作为无障碍名称，滚轮本身不参与朗读，避免逐字念出洗牌字母。",
        "The whole string is the accessible name; the reels are not read, so shuffled letters never get announced.",
    )],
    motion: &[Bilingual::new(
        "缓动为 `cubic-bezier(.12,.8,.16,1)`，滚轮时长 `duration + order × stagger`，同帧启动、依次停稳；减弱动画下直接落位。",
        "Easing is `cubic-bezier(.12,.8,.16,1)`; each reel runs `duration + order × stagger`, so they start together and land in order. Reduced motion snaps into place.",
    )],
    responsive: &[Bilingual::new(
        "不换行（`white-space: nowrap`），滚轮宽度随字符自然变化。",
        "Never wraps (`nowrap`); reel widths follow their own character.",
    )],
    performance: &[Bilingual::new(
        "仅未落定的滚轮请求下一帧；落定后不再读取时钟，滚动期间每个滚轮绘制一条 1.6em 高的条带。",
        "Only reels that have not landed request the next frame; settled reels stop reading the clock, and each reel paints one 1.6em strip while spinning.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/slot-text/slot-text.tsx`；本地设计：省略逐字运动模糊、滚轮宽度弹簧与增删滚轮的宽度收展（宽度直接贴齐字宽），`aria-live` 改为无障碍名称。",
        "Upstream: `Arc源码/arc-library/registry/components/slot-text/slot-text.tsx`; local design: per-glyph motion blur, reel width springs and add/remove width collapse are omitted (width snaps to the glyph), and `aria-live` becomes the accessible name.",
    )],
};

pub struct SlotTextStory {
    price: f64,
    word_index: usize,
}

const WORDS: &[(&str, &str)] = &[
    ("发布", "Launch"),
    ("已就绪", "Ready"),
    ("已上线", "Shipped"),
];

impl SlotTextStory {
    pub fn new() -> Self {
        Self {
            price: 12_480.0,
            word_index: 0,
        }
    }
}

impl Render for SlotTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let (word_zh, word_en) = WORDS[self.word_index % WORDS.len()];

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
                        SlotText::new("story-slot-price", self.price)
                            .align(SlotAlign::End)
                            .format(|value| format!("¥{value:.0}"))
                            .text_size(Typography::TEXT_4XL),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-slot-plus")
                                    .label("+1,000")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.price += 1_000.0;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-slot-minus")
                                    .label("-250")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.price = (this.price - 250.0).max(0.0);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-slot-reset")
                                    .label(locale.text("重置", "Reset"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.price = 12_480.0;
                                        cx.notify();
                                    })),
                            ),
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
                            .child(locale.text("文本滚轮：字母洗牌", "Text reels shuffle letters")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S4)
                            .child(
                                SlotText::new("story-slot-word", locale.text(word_zh, word_en))
                                    .spins(1)
                                    .text_size(Typography::TEXT_2XL),
                            )
                            .child(
                                Button::new("story-slot-word-next")
                                    .label(locale.text("换一个词", "Next word"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.word_index += 1;
                                        cx.notify();
                                    })),
                            ),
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
                            .child(locale.text(
                                "两次整圈 + 更长错层（慢放 0.25x 观察停机顺序）",
                                "Two extra turns with a longer stagger (try 0.25x slow-mo)",
                            )),
                    )
                    .child(
                        SlotText::new("story-slot-spins", 8_640.0)
                            .align(SlotAlign::End)
                            .spins(2)
                            .duration(1.1)
                            .stagger(0.12)
                            .text_size(Typography::TEXT_2XL),
                    ),
            )
            .child(div().w_full().h(px(1.0)).bg(colors.border))
            .child(
                SlotText::new("story-slot-text", locale.text("Arc 动效", "Arc motion"))
                    .duration(0.6)
                    .text_size(Typography::TEXT_XL),
            );

        ComponentDocPage::new(&SLOT_TEXT_DOC, preview)
    }
}
