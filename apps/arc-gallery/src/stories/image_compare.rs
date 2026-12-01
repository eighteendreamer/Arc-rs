//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `image-compare`.

use arc_tokens::{
    ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography, oklab_mix,
};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ImageCompare, ImageCompareOrientation,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const IMAGE_COMPARE_DOC: ComponentDoc = ComponentDoc {
    id: "image-compare",
    stage: "P6",
    registry_id: "image-compare",
    name: Bilingual::new("图像对比 Image compare", "Image compare"),
    description: Bilingual::new(
        "交互式前后对比分割框架，支持水平（左右）与垂直（上下）两种方向。画布任意位置按下或拖拽即 1:1 移动分割线，越过 0% / 100% 边界时施加渐近橡胶阻力；中心抓握胶囊拖拽时横向/纵向微微延展，靠近角落的 `Before` / `After` 标签随分割线逼近平滑淡出；双击画布快速复位至 `50%`，并完整支持方向键 1%、`Shift+方向键` / `PageUp` / `PageDown` 10% 与 `Home` / `End` 键盘步进。",
        "An interactive before/after split frame supporting both horizontal and vertical orientations. Dragging anywhere tracks 1:1 with asymptotic rubber-band resistance past edges; the handle capsule widens while dragged; corner labels fade smoothly as the divider approaches; double-clicking resets to 50%; and keyboard controls step 1% / 10% / edges.",
    ),
    preview_code: r#"ImageCompare::new("theme-diff", before_view, after_view)
    .default_position(52.0)
    .orientation(ImageCompareOrientation::Horizontal)
    .labels("Original", "Enhanced")"#,
    when_to_use: &[
        Bilingual::new(
            "亮暗主题对比、图像处理/滤镜前后效果展示、设计稿与实现稿同位比对。",
            "Light vs dark theme previews, photo/shader processing before-and-after, and design vs implementation checks.",
        ),
        Bilingual::new(
            "任意需要同坐标重叠裁切对比的两个自定义 GPUI 元素视图。",
            "Any pair of custom GPUI views that benefit from spatially aligned split comparison.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "多张独立图片按顺序翻页浏览时，请使用 `Carousel`。",
        "Use `Carousel` for browsing a sequence of independent slides.",
    )],
    usage_intro: Bilingual::new(
        "`ImageCompare::new(id, before_builder, after_builder)` 接受两个任意 GPUI 元素构建器，支持受控 `.position(...)` 或非受控 `.default_position(...)` 以及方向切换。",
        "`ImageCompare::new(id, before_builder, after_builder)` accepts any two GPUI element builders with controlled or uncontrolled position and orientation switching.",
    ),
    usage_code: r#"use arc_ui::{ImageCompare, ImageCompareOrientation};

ImageCompare::new(
    "render-compare",
    |_, _| before_layer.into_any_element(),
    |_, _| after_layer.into_any_element(),
)
.height(280.0)
.orientation(ImageCompareOrientation::Horizontal)
.labels("Before", "After")"#,
    api_props: &[
        ApiPropDoc {
            name: "before / after",
            ty: "Fn(&mut Window, &mut App) -> AnyElement",
            default: "required",
            description: Bilingual::new(
                "前后两层视图构建器；`before` 渲染在上层并按分割百分比裁剪，`after` 铺满底层。",
                "Builder closures for the foreground (clipped) and background layers.",
            ),
        },
        ApiPropDoc {
            name: "position / default_position / on_position_change",
            ty: "f32 (0..=100) / Callback",
            default: "50.0 / None",
            description: Bilingual::new(
                "分割线百分比位置（0–100）及拖拽或按键变化时的回调。",
                "Split percentage (0–100) and change callback.",
            ),
        },
        ApiPropDoc {
            name: "orientation / labels / height",
            ty: "ImageCompareOrientation / Option<(SharedString, SharedString)> / f32",
            default: "Horizontal / (\"Before\", \"After\") / 300.0",
            description: Bilingual::new(
                "切换水平/垂直分割、自定义或隐藏角落标签，以及设定画框高度。",
                "Sets horizontal/vertical split axis, corner labels, and frame height.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Arrow keys / Shift + Arrow",
            action: Bilingual::new(
                "单步移动 `1%`，按住 `Shift` 或 `PageUp`/`PageDown` 移动 `10%`。",
                "Steps by `1%`, or `10%` with `Shift` / `PageUp` / `PageDown`.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End / Double-Click",
            action: Bilingual::new(
                "`Home`/`End` 切至 `0%`/`100%`；双击对比框复位至 `50%`。",
                "`Home`/`End` jump to `0%`/`100%`; double-clicking resets to `50%`.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "根容器暴露 `Role::Slider` 并支持完整键盘导航与 `prefers-reduced-motion`。",
        "Exposes `Role::Slider` with full keyboard operation and `prefers-reduced-motion` compliance.",
    )],
    motion: &[
        Bilingual::new(
            "拖拽时分割线零延迟 1:1 跟随；点击跳转、按键步进与双击复位通过 `0.22s` 临界阻尼弹簧平滑滑行。",
            "Dragging tracks 1:1 with zero latency; clicks, keyboard steps, and double-click resets glide on a `0.22s` critically damped spring.",
        ),
        Bilingual::new(
            "拖出 0%/100% 边界时通过 `image_compare_rubber(dist, 9.0)` 产生柔和渐近阻尼并在松手后弹回。",
            "Dragging past 0%/100% applies asymptotic rubber-band resistance (`9px` limit) that settles cleanly on release.",
        ),
    ],
    responsive: &[Bilingual::new(
        "宽度自适应父容器并通过实时 `canvas` 边界测量计算像素裁切，缩放窗口无偏移。",
        "Measures live frame bounds via `canvas` so clipped overlays stay pixel-aligned across resizes.",
    )],
    performance: &[Bilingual::new(
        "仅靠外层 `overflow_hidden` 裁切 `before` 图层，不重建图像纹理，拖拽全程保持高帧率。",
        "Clips the `before` layer via container bounds without re-rasterizing layer content.",
    )],
    ai_notes: &[Bilingual::new(
        "不仅限于位图图片，也可传入任意两个 GPUI 组件树实现主题/布局实时对照。",
        "Works with any pair of GPUI element trees, making live theme or layout A/B comparisons trivial.",
    )],
};

pub struct ImageCompareStory {
    position: f32,
    orientation: ImageCompareOrientation,
}

impl ImageCompareStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            position: 54.0,
            orientation: ImageCompareOrientation::Horizontal,
        }
    }
}

impl Render for ImageCompareStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let e_pos = cx.entity().clone();
        let e_h = cx.entity().clone();
        let e_v = cx.entity().clone();
        let e_50 = cx.entity().clone();

        let before_bg = oklab_mix(colors.surface_muted, colors.border, 0.25);
        let before_card = colors.surface;
        let before_fg = colors.foreground;
        let before_muted = colors.text_muted;
        let before_border = colors.border;

        let after_bg = oklab_mix(colors.accent, colors.surface_raised, 0.22);
        let after_accent = colors.accent;
        let after_success = colors.success;
        let after_fg = colors.foreground;

        let compare = ImageCompare::new(
            "image-compare-preview",
            move |_, _| {
                // Wireframe / Draft UI ("Before")
                div()
                    .w_full()
                    .h_full()
                    .bg(before_bg)
                    .p(Spacing::S6)
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .w(px(180.0))
                            .h(px(14.0))
                            .rounded(Radii::CONTROL)
                            .bg(before_border),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(Spacing::S4)
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(before_border)
                            .bg(before_card)
                            .flex()
                            .flex_col()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_medium()
                                    .text_color(before_fg)
                                    .child("Wireframe Draft · Raw Metrics"),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(before_muted)
                                    .child("Static borders · Flat typography · No semantic tint"),
                            ),
                    )
                    .into_any_element()
            },
            move |_, _| {
                // Polished Arc UI ("After")
                div()
                    .w_full()
                    .h_full()
                    .bg(after_bg)
                    .p(Spacing::S6)
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(10.0))
                                    .rounded(Radii::PILL)
                                    .bg(after_success),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .font_medium()
                                    .text_color(after_accent)
                                    .child("ARC TOKENS · OKLAB CALIBRATED"),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(Spacing::S4)
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(after_accent)
                            .bg(before_card)
                            .flex()
                            .flex_col()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_medium()
                                    .text_color(after_fg)
                                    .child("Production Surface · Live Telemetry"),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(after_success)
                                    .child("99.98% uptime · 18.4ms P95 · Spring physics active"),
                            ),
                    )
                    .into_any_element()
            },
        )
        .position(self.position)
        .orientation(self.orientation)
        .labels(
            if is_zh { "优化前 Before" } else { "Before" },
            if is_zh { "优化后 After" } else { "After" },
        )
        .height(270.0)
        .on_position_change(move |pos, _, cx| {
            e_pos.update(cx, |this, cx| {
                this.position = pos;
                cx.notify();
            });
        });

        let preview = div()
            .w_full()
            .max_w(px(660.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("ic-orient-h")
                                    .label(if is_zh { "水平分割" } else { "Horizontal" })
                                    .variant(
                                        if self.orientation == ImageCompareOrientation::Horizontal {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                    )
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_h.update(cx, |this, cx| {
                                            this.orientation = ImageCompareOrientation::Horizontal;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("ic-orient-v")
                                    .label(if is_zh { "垂直分割" } else { "Vertical" })
                                    .variant(
                                        if self.orientation == ImageCompareOrientation::Vertical {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                    )
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_v.update(cx, |this, cx| {
                                            this.orientation = ImageCompareOrientation::Vertical;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("ic-reset-50")
                                    .label("50%")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_50.update(cx, |this, cx| {
                                            this.position = 50.0;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        Badge::new(
                            "ic-pos-badge",
                            format!(
                                "{}{:.0}%",
                                if is_zh { "分割位置：" } else { "Split: " },
                                self.position
                            ),
                        )
                        .tone(BadgeTone::Info),
                    ),
            )
            .child(compare);

        ComponentDocPage::new(&IMAGE_COMPARE_DOC, preview)
    }
}
