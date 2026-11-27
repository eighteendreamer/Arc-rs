//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `icon-morph`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{IconMorph, IconMorphName};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window, div,
    prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ICON_MORPH_DOC: ComponentDoc = ComponentDoc {
    id: "icon-morph",
    stage: "P2",
    registry_id: "icon-morph",
    name: Bilingual::new("图标变形 Icon morph", "Icon morph"),
    description: Bilingual::new(
        "8 组双态矢量变形图标家族：线条旋转滑移、顶点插值、铃铛阻尼摇铃与点赞火花绽放，全部运行在可中断弹簧上。",
        "A family of 8 decorative stateful vector icons that morph directly between two states via interruptible springs, including bell ringing and heart burst.",
    ),
    preview_code: r#"IconMorph::new("play-toggle", IconMorphName::Play)
    .state(self.playing)
    .size(px(24.0))"#,
    when_to_use: &[Bilingual::new(
        "播放/暂停、菜单/关闭、加号/勾选、复制/已复制、日/月切换、展开箭头、提醒开关与点赞等双态交互按钮内。",
        "Two-state action buttons such as play/pause, menu/close, plus/check, copy/check, theme, chevron, bell, and heart.",
    )],
    when_not_to_use: &[Bilingual::new(
        "作为独立无容器交互按钮使用——`IconMorph` 是纯装饰图标，必须包裹在承载 `Role::Button` 与 `aria-label` 的按钮内。",
        "As a standalone interactive button — `IconMorph` is decorative and must be placed inside a labelled button.",
    )],
    usage_intro: Bilingual::new(
        "通过 `IconMorph::new(id, IconMorphName::...).state(bool)` 驱动任意一组双态矢量变形；可按需自定义 `.size(...)`、`.stroke_width(...)` 与 `.color(...)`。",
        "Choose a variant via `IconMorphName` and drive transitions with `.state(bool)`. Optionally customize `.size`, `.stroke_width`, and `.color`.",
    ),
    usage_code: r#"use arc_ui::{IconMorph, IconMorphName};
use gpui_kit::px;

IconMorph::new("like-heart", IconMorphName::Heart)
    .state(self.liked)
    .size(px(28.0))"#,
    api_props: &[
        ApiPropDoc {
            name: "IconMorph::new(id, name)",
            ty: "ElementId, IconMorphName",
            default: "必填",
            description: Bilingual::new(
                "选择 8 组变形图标之一：`Menu | Play | Plus | Copy | Theme | Chevron | Bell | Heart`。",
                "Selects one of the 8 morphing icons: `Menu | Play | Plus | Copy | Theme | Chevron | Bell | Heart`.",
            ),
        },
        ApiPropDoc {
            name: ".state(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "切换至第二状态（关闭/暂停/勾选/月亮/旋转/响铃/点赞）。",
                "Drives the icon into its second state.",
            ),
        },
        ApiPropDoc {
            name: ".size / .stroke_width / .color",
            ty: "Pixels / f32 / Hsla",
            default: "24px / 1.75 / foreground",
            description: Bilingual::new(
                "图标渲染尺寸、24 网格线宽与颜色覆写。",
                "Rendered size, 24-unit stroke width, and optional color override.",
            ),
        },
        ApiPropDoc {
            name: ".turn_deg / .pointing",
            ty: "f32 / ChevronPointing",
            default: "180° / Down",
            description: Bilingual::new(
                "`Chevron` 专属旋转角度与初始指向（Down / Right）。",
                "`Chevron`-specific rotation angle and resting direction.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "宿主按钮 Enter / Space",
        action: Bilingual::new(
            "由外层按钮触发状态翻转，图标自动从当前插值点平滑反向过渡。",
            "Host button toggles `state`; the spring seamlessly reverses from its mid-flight position.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "`IconMorph` 为纯装饰矢量层，请始终置于携带明确 `accessibility_label` 的按钮内部。",
        "Decorative vector layer — always wrap inside a button carrying the accessible name and state.",
    )],
    motion: &[
        Bilingual::new(
            "主形变走 `motion.spring.morph` / `smooth`；`Play` 通过双四边形顶点插值、`Bell` 在开启时触发 900ms 阻尼摇铃、`Heart` 触发弹性弹出 + 扩散圆环 + 7 颗径向火花。",
            "Morphs ride `spring.morph`/`smooth`; `Play` interpolates dual quads, `Bell` rings over 900ms, and `Heart` bursts a ring + 7 radial sparks.",
        ),
        Bilingual::new(
            "减弱动画下立即切换目标形态并抑制摇铃与火花爆发。",
            "Reduce Motion snaps immediately and suppresses bell ringing and heart bursts.",
        ),
    ],
    responsive: &[Bilingual::new(
        "基于 24×24 矢量网格按 `.size(...)` 等比缩放，在任意 DPI 与尺寸下保持锐利描边。",
        "Vector 24×24 coordinate grid scales crisply to any pixel size or display DPI.",
    )],
    performance: &[Bilingual::new(
        "单 Canvas 直接调用 GPUI `PathBuilder` 绘制，静止后立即停止帧请求。",
        "Renders directly via GPUI `PathBuilder` in one canvas with zero idle animation frames.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/icon-morph/icon-morph.tsx`；8 组图标双态渲染均已覆盖单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/icon-morph/icon-morph.tsx`; all 8 variants are tested in both states.",
    )],
};

pub struct IconMorphStory {
    states: [bool; 8],
}

impl IconMorphStory {
    pub fn new() -> Self {
        Self { states: [false; 8] }
    }
}

impl Render for IconMorphStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let hover_bg = colors.surface_muted;

        let entries = [
            (
                IconMorphName::Menu,
                "Menu",
                locale.text("菜单 ↔ 关闭", "Menu ↔ Close"),
            ),
            (
                IconMorphName::Play,
                "Play",
                locale.text("播放 ↔ 暂停", "Play ↔ Pause"),
            ),
            (
                IconMorphName::Plus,
                "Plus",
                locale.text("加号 ↔ 勾选", "Plus ↔ Check"),
            ),
            (
                IconMorphName::Copy,
                "Copy",
                locale.text("复制 ↔ 完成", "Copy ↔ Check"),
            ),
            (
                IconMorphName::Theme,
                "Theme",
                locale.text("太阳 ↔ 新月", "Sun ↔ Moon"),
            ),
            (
                IconMorphName::Chevron,
                "Chevron",
                locale.text("箭头旋转", "Chevron Turn"),
            ),
            (
                IconMorphName::Bell,
                "Bell",
                locale.text("静音 ↔ 响铃", "Muted ↔ Ring"),
            ),
            (
                IconMorphName::Heart,
                "Heart",
                locale.text("点赞火花", "Heart Burst"),
            ),
        ];

        let preview = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(Spacing::S3)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .children(
                entries
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (name, key, caption))| {
                        let active = self.states[idx];
                        div()
                            .id(format!("story-im-card-{key}"))
                            .test_support()
                            .w(px(148.0))
                            .p(Spacing::S4)
                            .rounded(Radii::CONTROL)
                            .border_1()
                            .border_color(if active { colors.accent } else { colors.border })
                            .bg(if active {
                                colors.accent_subtle
                            } else {
                                colors.surface
                            })
                            .when(!active, |this| this.hover(move |s| s.bg(hover_bg)))
                            .cursor_pointer()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(Spacing::S2)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.states[idx] = !this.states[idx];
                                cx.notify();
                            }))
                            .child(
                                IconMorph::new(format!("story-im-{key}"), name)
                                    .state(active)
                                    .size(px(28.0)),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_secondary)
                                    .child(caption),
                            )
                    }),
            );

        ComponentDocPage::new(&ICON_MORPH_DOC, preview)
    }
}
