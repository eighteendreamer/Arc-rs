//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `badge`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Badge, BadgeColor, BadgeSize, BadgeTone, Button, ButtonSize, ButtonVariant};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, assets::IconName, div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const BADGE_DOC: ComponentDoc = ComponentDoc {
    id: "badge",
    stage: "P2",
    registry_id: "badge",
    name: Bilingual::new("徽章 Badge", "Badge"),
    description: Bilingual::new(
        "统一 Oklab 调色公式驱动的语义状态与分类标签，支持状态圆点、图标、描边、全圆角胶囊、三档尺寸以及文本变更时的 `spring.morph` 宽度变形。",
        "Semantic and categorical tag driven by one Oklab tint formula, supporting dots, icons, outlines, pills, three sizes, and spring width morphing on label changes.",
    ),
    preview_code: r#"Badge::new("deploy-status", "已上线")
    .tone(BadgeTone::Success)
    .dot(true)
    .outline(true)

Badge::new("http-post", "POST")
    .color(BadgeColor::Violet)
    .size(BadgeSize::Sm)
    .pill(true)"#,
    when_to_use: &[Bilingual::new(
        "展示简短的只读状态（运行中/成功/告警）、分类标签或 HTTP 方法徽标。",
        "Short read-only status indicators, category labels, or HTTP method tags.",
    )],
    when_not_to_use: &[Bilingual::new(
        "需要点击触发操作——应使用 Button、Action swap 或 Toggle group。",
        "Interactive controls — use Button, Action swap, or Toggle group.",
    )],
    usage_intro: Bilingual::new(
        "使用 `.tone(BadgeTone::*)` 指定语义状态，或 `.color(BadgeColor::*)` 覆盖为 6 种分类色；支持 `.dot(true)`、`.icon(...)`、`.outline(true)` 与 `.pill(true)`。",
        "Use `.tone(...)` for semantic status or `.color(...)` for 6 categorical hues; combine with `.dot`, `.icon`, `.outline`, and `.pill`.",
    ),
    usage_code: r#"use arc_ui::{Badge, BadgeColor, BadgeSize, BadgeTone};

Badge::new("build", "Building").tone(BadgeTone::Info).dot(true);
Badge::new("tag", "Rust").color(BadgeColor::Teal).size(BadgeSize::Md);"#,
    api_props: &[
        ApiPropDoc {
            name: ".tone(BadgeTone)",
            ty: "Neutral | Info | Success | Warning | Danger",
            default: "Neutral",
            description: Bilingual::new("语义状态色。", "Semantic status tone."),
        },
        ApiPropDoc {
            name: ".color(BadgeColor)",
            ty: "Teal | Sky | Orchid | Violet | Rose | Amber",
            default: "None",
            description: Bilingual::new(
                "分类色覆盖（优先级高于 `tone`）。",
                "Categorical palette override (takes precedence over `tone`).",
            ),
        },
        ApiPropDoc {
            name: ".size(BadgeSize)",
            ty: "Sm | Md | Lg",
            default: "Md",
            description: Bilingual::new(
                "4pt 网格三档高度：20px / 24px / 28px。",
                "Three 4pt-grid heights: 20px, 24px, and 28px.",
            ),
        },
        ApiPropDoc {
            name: ".dot / .icon / .outline / .pill",
            ty: "bool / IconName",
            default: "false / None",
            description: Bilingual::new(
                "前缀状态点或图标、细描边与全圆角胶囊开关。",
                "Leading status dot or icon, hairline outline, and pill radius flags.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "徽章为纯展示文本，Oklab 亮暗配色公式保证浅色底（10% 混色 + 84% 深化文字）与深色底（12% 混色 + 94% 亮色文字）均满足 AA 对比度。",
        "Read-only status text whose Oklab ink/tint formula maintains AA contrast in both light and dark themes.",
    )],
    motion: &[Bilingual::new(
        "当同一 ID 的徽章文本变更时，外框宽度沿 `motion.spring.morph` 弹簧平滑过渡，新文本伴随 `BlurFallback::soft` 显现。",
        "Label changes spring badge width via `motion.spring.morph` while new copy enters with `BlurFallback::soft`.",
    )],
    responsive: &[Bilingual::new(
        "行内不换行（single-line），适合在流式 `flex_wrap` 标签行与表格单元格中使用。",
        "Compact single-line inline badges suitable for wrapping tag rows and table cells.",
    )],
    performance: &[Bilingual::new(
        "纯静态展示零帧请求，仅在文案动态变更时请求弹簧帧。",
        "Zero idle frames; only animates when badge text dynamically changes.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/badge/badge.tsx`；已完整复用 `arc-tokens` 内 `--tone-*` 分类令牌与 `oklab_mix`。",
        "Upstream reference: `Arc源码/arc-library/registry/components/badge/badge.tsx`; reuses `arc-tokens` `--tone-*` tokens and `oklab_mix`.",
    )],
};

pub struct BadgeStory {
    step: usize,
}

impl BadgeStory {
    pub fn new() -> Self {
        Self { step: 0 }
    }
}

impl Render for BadgeStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let (dyn_label, dyn_tone, dyn_icon) = match self.step % 3 {
            0 => (
                locale.text("排队中", "Queued"),
                BadgeTone::Warning,
                IconName::Clock,
            ),
            1 => (
                locale.text("构建中 · 82%", "Building · 82%"),
                BadgeTone::Info,
                IconName::Loader,
            ),
            _ => (
                locale.text("已部署", "Deployed"),
                BadgeTone::Success,
                IconName::Check,
            ),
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
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("动态状态变形（点击切换）", "Live status morph")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                Badge::new("story-badge-live", dyn_label)
                                    .tone(dyn_tone)
                                    .icon(dyn_icon)
                                    .outline(true)
                                    .pill(true),
                            )
                            .child(
                                Button::new("story-badge-cycle")
                                    .label(locale.text("切换状态", "Cycle status"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.step += 1;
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
                            .child(locale.text("语义色 + 状态圆点", "Semantic tones & dots")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new("b-neutral", locale.text("中性", "Neutral")).dot(true),
                            )
                            .child(
                                Badge::new("b-info", locale.text("信息", "Info"))
                                    .tone(BadgeTone::Info)
                                    .dot(true),
                            )
                            .child(
                                Badge::new("b-success", locale.text("成功", "Success"))
                                    .tone(BadgeTone::Success)
                                    .dot(true),
                            )
                            .child(
                                Badge::new("b-warning", locale.text("警告", "Warning"))
                                    .tone(BadgeTone::Warning)
                                    .dot(true),
                            )
                            .child(
                                Badge::new("b-danger", locale.text("危险", "Danger"))
                                    .tone(BadgeTone::Danger)
                                    .dot(true),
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
                                "6 种分类色（含描边 / 胶囊 / 三档尺寸）",
                                "6 categorical colors (outline / pill / sizes)",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new("c-teal", "GET")
                                    .color(BadgeColor::Teal)
                                    .size(BadgeSize::Sm),
                            )
                            .child(
                                Badge::new("c-sky", "HEAD")
                                    .color(BadgeColor::Sky)
                                    .outline(true),
                            )
                            .child(
                                Badge::new("c-violet", "POST")
                                    .color(BadgeColor::Violet)
                                    .pill(true),
                            )
                            .child(
                                Badge::new("c-orchid", "PATCH")
                                    .color(BadgeColor::Orchid)
                                    .outline(true),
                            )
                            .child(
                                Badge::new("c-amber", "PUT")
                                    .color(BadgeColor::Amber)
                                    .size(BadgeSize::Lg),
                            )
                            .child(
                                Badge::new("c-rose", "DELETE")
                                    .color(BadgeColor::Rose)
                                    .pill(true),
                            ),
                    ),
            );

        ComponentDocPage::new(&BADGE_DOC, preview)
    }
}
