//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `text-morph`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, TextMorph};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const TEXT_MORPH_DOC: ComponentDoc = ComponentDoc {
    id: "text-morph",
    stage: "P2",
    registry_id: "text-morph",
    name: Bilingual::new("文字形变 Text morph", "Text morph"),
    description: Bilingual::new(
        "短标签原地变成下一个：共有的字母留场、新增字母依次变清晰、消失字母模糊淡出，整行宽度按 `spring.morph` 跟随，周边布局平滑让位。适合 Publish / Publishing / Published 这类只差几个字母的状态词。",
        "A short label morphs into the next in place: shared letters stay, new letters sharpen in order, removed letters blur away, and the line width follows `spring.morph` so surrounding layout glides. Built for status words that differ by a few letters, such as Publish / Publishing / Published.",
    ),
    preview_code: r#"TextMorph::new("publish", self.label)
    .text_size(Typography::TEXT_2XL)"#,
    when_to_use: &[Bilingual::new(
        "按钮或状态词在同一位置切换，且两次文案大部分字母相同。",
        "A button or status word changes in place and the two labels share most letters.",
    )],
    when_not_to_use: &[Bilingual::new(
        "完全不相关的两句文案——使用 Text reveal 或直接替换。",
        "Unrelated sentences — use Text reveal or plain text replacement.",
    )],
    usage_intro: Bilingual::new(
        "传入当前标签，替换文本即触发形变；字母按「字符 + 出现次序」配对，因此重复字母也能稳定对上。",
        "Pass the current label; replacing it morphs. Letters pair by character and occurrence, so repeated letters match stably.",
    ),
    usage_code: r#"use arc_ui::TextMorph;

TextMorph::new("follow", if following { "Following" } else { "Follow" })"#,
    api_props: &[
        ApiPropDoc {
            name: "TextMorph::new(id, label)",
            ty: "&str | String",
            default: "—",
            description: Bilingual::new("当前标签，单行。", "Current label, one line."),
        },
        ApiPropDoc {
            name: ".text_size(px)",
            ty: "Pixels",
            default: "16px",
            description: Bilingual::new("字号覆盖。", "Size override."),
        },
        ApiPropDoc {
            name: ".role(Role)",
            ty: "Role",
            default: "Label",
            description: Bilingual::new(
                "无障碍角色，按钮内的文字可保持 Label。",
                "Accessibility role; keep Label for text inside a button.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "读屏读取完整纯文本（不是逐字母），形变过程不影响无障碍名称。",
        "Screen readers get the plain label rather than individual letters; the morph does not change the accessible name.",
    )],
    motion: &[Bilingual::new(
        "新字母延迟 `50ms + min(order,8) × stagger.char × 2`，`0.28s` / `ease.enter` 变清晰并上浮 0.14em；消失字母 `0.18s` / `ease.standard` 模糊淡出；宽度走 `spring.morph`。减弱动画直接切换。",
        "New letters wait `50ms + min(order,8) × stagger.char × 2` then sharpen over `0.28s` / `ease.enter` with a 0.14em rise; removed letters blur out over `0.18s` / `ease.standard`; width uses `spring.morph`. Reduced motion swaps instantly.",
    )],
    responsive: &[Bilingual::new(
        "单行不换行，宽度随标签长度弹性变化，容器高度固定为 1.4em。",
        "One line only; width springs with the label while height stays at 1.4em.",
    )],
    performance: &[Bilingual::new(
        "仅在入场/退场未完成时请求帧；字母数决定绘制层数，短标签开销极小。",
        "Frames are requested only while entering or exiting; layer count follows the letter count, trivial for short labels.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/text-morph/text-morph.tsx`；本地设计：字形位置由估算步进表给出（无 DOM 测量与逐字 FLIP 位移），入场缩放改为透明度 + 0.14em 上浮，省略 frame 的 `mask-image` 尾部渐隐。",
        "Upstream: `Arc源码/arc-library/registry/components/text-morph/text-morph.tsx`; local design: glyph x comes from an estimated advance table (no DOM measurement or per-letter FLIP glide), entry scale becomes opacity + a 0.14em rise, and the frame's trailing `mask-image` edge is omitted.",
    )],
};

const PUBLISH: &[(&str, &str)] = &[
    ("发布", "Publish"),
    ("发布中", "Publishing"),
    ("已发布", "Published"),
];

pub struct TextMorphStory {
    step: usize,
    following: bool,
}

impl TextMorphStory {
    pub fn new() -> Self {
        Self {
            step: 0,
            following: false,
        }
    }
}

impl Render for TextMorphStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let (zh, en) = PUBLISH[self.step % PUBLISH.len()];

        let preview =
            div()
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
                            TextMorph::new("story-morph-publish", locale.text(zh, en))
                                .text_size(Typography::TEXT_3XL),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(Spacing::S2)
                                .child(
                                    Button::new("story-morph-next")
                                        .label(locale.text("下一个状态", "Next state"))
                                        .variant(ButtonVariant::Primary)
                                        .size(ButtonSize::Sm)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.step += 1;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("story-morph-reset")
                                        .label(locale.text("重置", "Reset"))
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.step = 0;
                                            cx.notify();
                                        })),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(Spacing::S4)
                        .child(
                            TextMorph::new(
                                "story-morph-follow",
                                if self.following {
                                    locale.text("已关注", "Following")
                                } else {
                                    locale.text("关注", "Follow")
                                },
                            )
                            .text_size(Typography::TEXT_XL),
                        )
                        .child(
                            Button::new("story-morph-follow-toggle")
                                .label(locale.text("切换关注", "Toggle follow"))
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.following = !this.following;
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
                                .child(locale.text(
                                    "小字号与长一点的标签",
                                    "Smaller size with a longer label",
                                )),
                        )
                        .child(
                            TextMorph::new(
                                "story-morph-small",
                                if self.following {
                                    locale.text("正在同步组件清单", "Syncing components")
                                } else {
                                    locale.text("同步完成", "Synced")
                                },
                            )
                            .text_size(Typography::TEXT_SM),
                        ),
                );

        ComponentDocPage::new(&TEXT_MORPH_DOC, preview)
    }
}
