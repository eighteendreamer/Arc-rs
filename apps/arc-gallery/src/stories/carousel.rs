//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `carousel`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography, oklab_mix};
use arc_ui::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Carousel};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CAROUSEL_DOC: ComponentDoc = ComponentDoc {
    id: "carousel",
    stage: "P6",
    registry_id: "carousel",
    name: Bilingual::new("轮播 Carousel", "Carousel"),
    description: Bilingual::new(
        "支持 1:1 拖拽、动量轻甩（`360 px/s`）、触控板水平滑轨与方向键切换的居中窥视卡片轮播。当前卡片居中显示，相邻卡片按距离连续缩放至 `0.90` 并淡化至 `0.50`；底部指示器从圆点（`6px`）随进度连续形变为胶囊（`22px`），并在开启自动轮播时在胶囊内渲染平滑排空进度条（悬停或拖拽时自动暂停）。",
        "A centered peeking slide carousel driven by 1:1 pointer drag, momentum flicks (`360 px/s`), horizontal trackpad swipes, or arrow keys. Neighbouring slides scale (`0.90`) and dim (`0.50`) continuously with track progress; page dots morph continuously into a `22px` pill that drains during auto-rotation and pauses on hover or drag.",
    ),
    preview_code: r#"Carousel::new("harbour-suites", "Harbour suites")
    .slide("Suite 1", |active, _, _| render_suite(0, active))
    .slide("Suite 2", |active, _, _| render_suite(1, active))
    .interval_ms(4500)
    .on_index_change(|idx, _, _| ...)"#,
    when_to_use: &[
        Bilingual::new(
            "展示 3–8 个同级有序对象（如产品卡片、案例精选、模板套件），需要两侧窥视暗示还有更多内容。",
            "Presenting 3–8 ordered peers (products, case studies, template suites) where peeking neighbours hint at more items.",
        ),
        Bilingual::new(
            "需要桌面端拖拽、触控板横滑与键盘翻页同时顺滑的横向浏览容器。",
            "Horizontal browsing where pointer drag, trackpad swipe, and keyboard arrows should all feel immediate.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "若用户需要逐一做二元筛选（保留/跳过），请使用 `Card stack`；若是两张图同位对比，请使用 `Image compare`。",
        "Use `Card stack` for binary one-by-one triage, or `Image compare` for spatial before/after comparison.",
    )],
    usage_intro: Bilingual::new(
        "通过链式 `.slide(label, builder)` 添加幻灯片，可选 `.interval_ms(...)` 开启播放/暂停与自动轮播进度胶囊。",
        "Append slides via `.slide(label, builder)` and optionally enable `.interval_ms(...)` for play/pause auto-rotation.",
    ),
    usage_code: r#"use arc_ui::Carousel;

Carousel::new("showcase", "Featured releases")
    .slide_width(340.0)
    .slide_height(210.0)
    .interval_ms(5000)
    .slide("v2.4 Motion Engine", |active, _, _| card_a(active))
    .slide("v2.5 Chart Primitives", |active, _, _| card_b(active))"#,
    api_props: &[
        ApiPropDoc {
            name: "slide(label, builder)",
            ty: "Fn(bool, &mut Window, &mut App) -> AnyElement",
            default: "required",
            description: Bilingual::new(
                "添加一页幻灯片及其无障碍名称，闭包首参指示当前页是否居中激活。",
                "Adds a slide with an accessible label; the boolean parameter indicates whether it is active.",
            ),
        },
        ApiPropDoc {
            name: "index / default_index / on_index_change",
            ty: "usize / Callback",
            default: "0 / None",
            description: Bilingual::new(
                "受控或非受控当前索引，以及切换页码时的回调。",
                "Controlled or uncontrolled active index and change callback.",
            ),
        },
        ApiPropDoc {
            name: "slide_width / slide_height / interval_ms / autoplay",
            ty: "f32 / f32 / Option<u64> / bool",
            default: "320.0 / 220.0 / None / false",
            description: Bilingual::new(
                "卡片尺寸与自动轮播周期；开启 `interval_ms` 时自动显示播放/暂停按钮与胶囊倒计时条。",
                "Slide dimensions and optional auto-rotation interval with play/pause and draining pill progress.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在聚焦视口后切换至上一页或下一页。",
                "Moves to the previous or next slide when the viewport is focused.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳转至第一页或最后一页。",
                "Jumps directly to the first or last slide.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "根容器暴露 `Role::Region`，页码控制暴露 `Role::TabList` / `Role::Tab`，每张幻灯片暴露 `Role::TabPanel`；在减少动态效果模式下禁用自动轮播并改为瞬时切换。",
        "Exposes `Role::Region`, `Role::TabList` / `Role::Tab`, and `Role::TabPanel`; reduced motion disables auto-rotation and snaps track position.",
    )],
    motion: &[
        Bilingual::new(
            "拖拽越过首尾边缘通过 `carousel_rubber(overshoot, width)` 施加渐近橡皮筋阻力，松手后通过动量预测 `carousel_project(v)` 落地到临界阻尼弹簧。",
            "Dragging past either edge applies asymptotic rubber-band resistance (`carousel_rubber`), settling on a critically damped spring via momentum projection.",
        ),
        Bilingual::new(
            "侧翼幻灯片缩放/透明度和底部圆点胶囊宽度都直接由连续轨道进度推导，保证拖动零滞后。",
            "Neighbour scale/opacity and indicator pill width derive directly from continuous track progress with zero lag.",
        ),
    ],
    responsive: &[Bilingual::new(
        "通过 `canvas` 实时测量视口宽度，当容器窄于 `slide_width` 时自动按视口 82% 收缩并保持左右窥视留白。",
        "Measures live viewport width via `canvas` and clamps slide width to 82% of narrow viewports while preserving peeking margins.",
    )],
    performance: &[Bilingual::new(
        "自动轮播仅在运行中且未悬停/未拖拽时请求帧驱动，静态停留零额外重绘。",
        "Auto-rotation requests animation frames only while actively playing and neither hovered nor dragged.",
    )],
    ai_notes: &[Bilingual::new(
        "不要将超过 10 个条目塞进 `Carousel`——分页圆点会变得过长，此时应改用网格或可排序表格。",
        "Avoid putting more than ~10 items into a `Carousel`; pagination dots become cramped—prefer a grid or table instead.",
    )],
};

pub struct CarouselStory {
    active_index: usize,
    autoplay_enabled: bool,
}

impl CarouselStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            active_index: 0,
            autoplay_enabled: false,
        }
    }
}

impl Render for CarouselStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let idx = self.active_index;
        let autoplay = self.autoplay_enabled;
        let e_idx = cx.entity().clone();
        let e_reset = cx.entity().clone();

        let slides_meta: [(&str, &str, &str, gpui_kit::Hsla); 4] = [
            (
                "01 / MOTION",
                "Spring-driven Layouts",
                "Critically damped physics tuned for desktop pointer latency.",
                colors.accent,
            ),
            (
                "02 / TOKENS",
                "OKLCH Color Surfaces",
                "Perceptually uniform contrast across Light and Dark modes.",
                colors.success,
            ),
            (
                "03 / DATA",
                "High-density Tables",
                "Tree hierarchies, tri-state selection, and instant sorting.",
                colors.warning,
            ),
            (
                "04 / FLOW",
                "Canvas & Visualizers",
                "Hardware-accelerated GPUI paths with 120Hz responsiveness.",
                colors.danger,
            ),
        ];

        let mut carousel = Carousel::new("story-carousel-demo", "Arc platform highlights")
            .index(idx)
            .slide_width(340.0)
            .slide_height(196.0)
            .interval_ms(4000)
            .autoplay(autoplay)
            .on_index_change(move |next, _, cx| {
                e_idx.update(cx, |this, cx| {
                    this.active_index = next;
                    cx.notify();
                });
            });

        for (tag, title, desc, tint) in slides_meta {
            let bg_tint = oklab_mix(colors.surface_raised, tint, 0.12);
            let border_tint = oklab_mix(colors.border, tint, 0.28);
            carousel = carousel.slide(title, move |is_active, _, _| {
                div()
                    .size_full()
                    .p(Spacing::S5)
                    .rounded(Radii::SURFACE)
                    .border_1()
                    .border_color(if is_active { border_tint } else { colors.border })
                    .bg(bg_tint)
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(tint)
                                    .child(tag),
                            )
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(10.0))
                                    .rounded(Radii::PILL)
                                    .bg(tint),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S1)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_LG)
                                    .text_color(colors.foreground)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .text_color(colors.text_secondary)
                                    .child(desc),
                            ),
                    )
                    .into_any_element()
            });
        }

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap(Spacing::S2)
                    .child(
                        Badge::new(
                            "story-carousel-active-badge",
                            format!(
                                "{}: {} / 4",
                                if locale == Locale::ZhCn {
                                    "当前幻灯片"
                                } else {
                                    "Active slide"
                                },
                                idx + 1
                            ),
                        )
                        .tone(BadgeTone::Info),
                    )
                    .child(
                        Button::new("story-carousel-reset")
                            .label(if locale == Locale::ZhCn {
                                "回到第 1 页"
                            } else {
                                "Reset to slide 1"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_reset.update(cx, |this, cx| {
                                    this.active_index = 0;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(carousel);

        ComponentDocPage::new(&CAROUSEL_DOC, preview).into_any_element()
    }
}
