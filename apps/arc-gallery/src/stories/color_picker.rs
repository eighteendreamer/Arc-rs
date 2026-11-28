//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `color-picker`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{ColorFormat, ColorPicker, ColorSwatch};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DOC: ComponentDoc = ComponentDoc {
    id: "color-picker",
    stage: "P4",
    registry_id: "color-picker",
    name: Bilingual::new("取色器 Color picker", "Color picker"),
    description: Bilingual::new(
        "从色块胶囊展开的完整取色面板：支持 2D 饱和度/明度画布、色相与透明度滑块拖拽与方向键微调，内置 Hex / RGB / HSL / OKLCH 精确换算与解析、TextMorph 格式切换读数、一键复制、WCAG 对比度实时评级（AAA / AA / AA large / Fails）以及可保存/重排/删除的色板栏。",
        "A color swatch pill that expands into a full picker: 2D saturation-brightness canvas, hue and opacity sliders with pointer drag and keyboard stepping, exact Hex/RGB/HSL/OKLCH conversion and parsing, TextMorph format readout, one-click copy, live WCAG contrast grading, and a saved swatches bar.",
    ),
    preview_code: r##"ColorPicker::new("brand-color")
    .label("Accent")
    .value(color)
    .background("#FFFFFF")
    .default_open(true)
    .swatches(swatches)
    .on_value_change(cx.listener(|this, hex: &SharedString, _, cx| {
        this.color = hex.clone();
        cx.notify();
    }))"##,
    when_to_use: &[
        Bilingual::new(
            "主题定制、设计令牌编辑器、品牌色配置等需要精确调色与 WCAG 对比度核验的场景。",
            "Theme customizers, token editors, and brand color controls where exact formats and WCAG contrast matter.",
        ),
        Bilingual::new(
            "需要在 Hex / RGB / HSL / OKLCH 间切换并保存常用色板时。",
            "When switching between Hex, RGB, HSL, and OKLCH and saving reusable swatches.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "只需从固定 4–6 个预设色中单选时，用 `ChipGroup` 或 `RadioGroup` 更直观。",
        "For choosing among a small fixed palette of presets, use `ChipGroup` or `RadioGroup`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `ColorPicker::new(id)` 创建取色器，传入 `.value(...)`、`.background(...)` 与 `.swatches(...)`；纯函数 `parse_color`、`format_color`、`contrast_ratio` 也可直接用于表单校验。",
        "Create with `ColorPicker::new(id)`, supplying `.value(...)`, `.background(...)`, and `.swatches(...)`. Pure helpers `parse_color`, `format_color`, and `contrast_ratio` are also exported.",
    ),
    usage_code: r##"use arc_ui::{ColorFormat, ColorPicker, ColorSwatch};

ColorPicker::new("accent-picker")
    .label("Brand Accent")
    .default_value("#2F6BFF")
    .default_format(ColorFormat::Oklch)
    .background("#FFFFFF")
    .swatches(vec![
        ColorSwatch::new("s1", "#2F6BFF"),
        ColorSwatch::new("s2", "#16A34A"),
    ])"##,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "SharedString",
            default: "None / \"#2F6BFF\"",
            description: Bilingual::new(
                "受控或默认颜色字符串（支持 Hex、RGB、HSL、OKLCH）。",
                "Controlled or default color string (Hex, RGB, HSL, or OKLCH).",
            ),
        },
        ApiPropDoc {
            name: "background",
            ty: "SharedString",
            default: "\"#FFFFFF\"",
            description: Bilingual::new(
                "用于 WCAG 对比度计算的参考背景色。",
                "Background color used to compute the live WCAG contrast ratio.",
            ),
        },
        ApiPropDoc {
            name: "default_format / default_open",
            ty: "ColorFormat / bool",
            default: "Hex / false",
            description: Bilingual::new(
                "初始颜色格式与是否默认展开取色面板。",
                "Initial display format and whether the picker panel opens initially.",
            ),
        },
        ApiPropDoc {
            name: "swatches / max_swatches",
            ty: "Vec<ColorSwatch> / usize",
            default: "[] / 7",
            description: Bilingual::new(
                "预置色板列表与最多保存的色板数量。",
                "Initial saved swatches and maximum saved count.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_swatches_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "颜色变化回传 `&SharedString`（Hex），色板变化回传 `&[ColorSwatch]`。",
                "Callbacks emitting `&SharedString` hex on color edits and `&[ColorSwatch]` on swatch changes.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Arrow keys (Shift for 10x)",
            action: Bilingual::new(
                "在 2D 区域微调饱和度/明度，或在色相/透明度滑块上微调数值。",
                "Steps saturation/brightness in the 2D area or nudges hue/opacity sliders.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "将色相或透明度滑块跳至最小值或最大值。",
                "Jumps hue or opacity slider to minimum or maximum.",
            ),
        },
        KeyBindingDoc {
            key: "Alt+Left / Alt+Right / Delete",
            action: Bilingual::new(
                "聚焦色板时左右重排或删除色板。",
                "Reorders or deletes the focused saved swatch.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("关闭取色面板。", "Closes the picker panel."),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "展开面板带 `Role::Dialog`，2D 区域、色相与透明度滑块均暴露 `Role::Slider` 与清晰 `aria_label`。",
            "The panel exposes `Role::Dialog` while the 2D area, hue, and opacity controls expose `Role::Slider` with clear labels.",
        ),
        Bilingual::new(
            "对比度指示器同时呈现 Aa 样本、精确比值与语义评级文字。",
            "The contrast readout pairs an Aa preview, numeric ratio, and text grade badge.",
        ),
    ],
    motion: &[Bilingual::new(
        "格式按钮与颜色读数使用 `TextMorph` 实现共有字符留场变形；减弱动画模式下瞬时切换。",
        "Format labels and color readouts morph shared characters via `TextMorph`, snapping immediately under reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "固定 306px 面板宽度防止 `AA large` 等较长评级文本在拖拽过程中引起画布抖动。",
        "Fixed 306px panel width prevents longer grade labels like `AA large` from shifting controls mid-drag.",
    )],
    performance: &[Bilingual::new(
        "2D 色板、彩虹色相条与透明棋盘格均在 GPUI `canvas` 中直接绘制，拖拽实时刷新无多余 DOM 节点。",
        "The 2D saturation-brightness grid, hue spectrum, and checkerboard alpha track paint directly in GPUI `canvas`.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/color-picker/color-picker.tsx`；桌面端 EyeDropper 与 canvas 绘制差异见 `crates/arc-ui/src/inputs/color_picker.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/color-picker/color-picker.tsx`; desktop EyeDropper and canvas deviations are documented in `crates/arc-ui/src/inputs/color_picker.rs`.",
    )],
};

pub struct ColorPickerStory {
    color: SharedString,
    swatches: Vec<ColorSwatch>,
}

impl ColorPickerStory {
    pub fn new() -> Self {
        Self {
            color: "#2F6BFF".into(),
            swatches: vec![
                ColorSwatch::new("s1", "#2F6BFF"),
                ColorSwatch::new("s2", "#7C3AED"),
                ColorSwatch::new("s3", "#16A34A"),
                ColorSwatch::new("s4", "#EA580C"),
                ColorSwatch::new("s5", "#E11D48"),
            ],
        }
    }
}

impl Render for ColorPickerStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let colors = cx.arc_theme().colors;

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                ColorPicker::new("story-color-picker")
                    .label(locale.text("品牌强调色", "Brand Accent"))
                    .value(self.color.clone())
                    .background("#FFFFFF")
                    .default_format(ColorFormat::Hex)
                    .default_open(true)
                    .swatches(self.swatches.clone())
                    .on_value_change(cx.listener(|this, hex: &SharedString, _, cx| {
                        this.color = hex.clone();
                        cx.notify();
                    }))
                    .on_swatches_change(cx.listener(|this, list: &[ColorSwatch], _, cx| {
                        this.swatches = list.to_vec();
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(SharedString::from(format!(
                        "{}: {} · {}: {}",
                        locale.text("当前值", "Selected"),
                        self.color,
                        locale.text("色板数", "Swatches"),
                        self.swatches.len()
                    ))),
            );

        ComponentDocPage::new(&DOC, preview).into_any_element()
    }
}
