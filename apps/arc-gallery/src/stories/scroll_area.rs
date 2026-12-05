//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `scroll-area`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, ScrollArea, ScrollAreaOrientation, ScrollbarsVisibility,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SCROLL_AREA_DOC: ComponentDoc = ComponentDoc {
    id: "scroll-area",
    stage: "P3",
    registry_id: "scroll-area",
    name: Bilingual::new("边缘渐隐滚动区 Scroll area", "Scroll area"),
    description: Bilingual::new(
        "配备纤细悬浮滚动条与比例边缘渐隐（Edge Fade）的滚动容器：每条边缘的渐隐长度严格等于越过该边缘的内容距离（上限 `fade = 28px`），从滚动的第一像素平滑长出并在触顶/触底时完全消失；悬浮滚动条（`5px` 胶囊滑块，悬停或拖拽时加粗至 `7px`）在滚动停止后停留 `900ms` 再淡出，并支持横向滚轮自动转换。",
        "Scroll container with thin overlay scrollbars and proportional edge fades: each edge fade equals the content hidden past that boundary (capped at `fade = 28px`), growing in from the first pixel of scroll and vanishing at the ends; overlay pill thumbs (`5px` resting, thickening to `7px` on hover/drag) linger for `900ms` after scrolling stops and support vertical-wheel-to-horizontal translation.",
    ),
    preview_code: r#"ScrollArea::new("changelog-scroll", rows_view)
    .orientation(ScrollAreaOrientation::Vertical)
    .max_height(240.0)
    .fade(28.0)
    .scrollbars(ScrollbarsVisibility::Auto)"#,
    when_to_use: &[Bilingual::new(
        "侧栏清单、日志列表、横向标签轨道或弹出面板内部的有界滚动区域——需要克制的悬浮滚动条与柔和溢出提示。",
        "Bounded scroll panes inside cards, sidebars, logs, or horizontal strips that benefit from quiet overlay scrollbars and proportional edge fades.",
    )],
    when_not_to_use: &[Bilingual::new(
        "整页主视图滚动——应交由窗口根容器处理。",
        "Full-window document scrolling — leave that to the root viewport.",
    )],
    usage_intro: Bilingual::new(
        "使用 `ScrollArea::new(id, content)` 创建滚动区，通过 `.orientation(Vertical | Horizontal | Both)` 选择滚动轴，`.fade(28.0)` 配置边缘渐隐长度（`0.0` 关闭），`.scrollbars(Auto | Always)` 控制悬浮滚动条显隐策略。",
        "Create with `ScrollArea::new(id, content)`, select axes via `.orientation(Vertical | Horizontal | Both)`, set `.fade(28.0)` (`0.0` disables fades), and pick `.scrollbars(Auto | Always)`.",
    ),
    usage_code: r#"use arc_ui::{ScrollArea, ScrollAreaOrientation, ScrollbarsVisibility};

ScrollArea::new("events-scroll", event_list)
    .orientation(ScrollAreaOrientation::Vertical)
    .max_height(240.0)
    .fade(28.0)
    .scrollbars(ScrollbarsVisibility::Auto)
    .hide_delay_ms(900)
    .label("Recent deployment events")"#,
    api_props: &[
        ApiPropDoc {
            name: ".orientation(ScrollAreaOrientation)",
            ty: "Vertical | Horizontal | Both",
            default: "Vertical",
            description: Bilingual::new("启用的滚动轴方向。", "Enabled scroll axes."),
        },
        ApiPropDoc {
            name: ".fade(f32)",
            ty: "f32",
            default: "28.0",
            description: Bilingual::new(
                "边缘渐隐最大长度（px），设为 `0.0` 可关闭边缘渐隐。",
                "Maximum edge fade length in `px` (`0.0` disables edge fades).",
            ),
        },
        ApiPropDoc {
            name: ".scrollbars(ScrollbarsVisibility)",
            ty: "Auto | Always",
            default: "Auto",
            description: Bilingual::new(
                "`Auto` 在滚动、悬停或拖拽时显现并停留 `hide_delay_ms`；`Always` 在内容溢出时常驻显示。",
                "`Auto` shows bars on scroll/hover/drag and lingers; `Always` keeps bars visible when overflowing.",
            ),
        },
        ApiPropDoc {
            name: ".wheel_to_horizontal(bool)",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "在横向滚动区上将垂直鼠标滚轮增量自动映射为水平滚动。",
                "Translates vertical mouse wheel deltas into horizontal scrolling on horizontal strips.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown / ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "沿启用轴步进滚动 36px。",
                "Scrolls 36px along enabled axes.",
            ),
        },
        KeyBindingDoc {
            key: "PageUp / PageDown",
            action: Bilingual::new(
                "按视口高度的 90% 翻页滚动。",
                "Pages by 90% of the viewport extent.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳至滚动起点或终点。",
                "Jumps to the start or end boundary.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "传入 `.label(...)` 时容器标记为可聚焦的 `Role::Region` 与 `aria_label`，支持完整键盘翻页与方向键滚动。",
        "Setting `.label(...)` marks the viewport as a focusable `Role::Region` with full arrow and page key scrolling.",
    )],
    motion: &[Bilingual::new(
        "边缘渐隐长度 `min(fade, scroll)` 与滚动位置 1:1 连续耦合；滚动条透明度沿 `spring.snappy` 显现与淡出，悬停轨道或拖拽滑块时胶囊从 `5px / 30%` 增厚至 `7px / 46%`。",
        "Edge fade lengths `min(fade, scroll)` track scroll offset 1:1; scrollbar opacity transitions on `spring.snappy` while the pill thumb thickens from `5px / 30%` to `7px / 46%` on hover or drag.",
    )],
    responsive: &[Bilingual::new(
        "滑块长度按 `client / content` 比例动态计算，并严格保证最小可抓取长度 `MIN_THUMB = 28px`。",
        "Thumb length scales with `client / content` and clamps to `MIN_THUMB = 28px`.",
    )],
    performance: &[Bilingual::new(
        "静止且停留计时结束后零动画帧开销。",
        "Zero animation frame ticks once scrolling settles and the linger window expires.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/scroll-area/scroll-area.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/scroll-area/scroll-area.tsx` & `.module.css`.",
    )],
};

pub struct ScrollAreaStory {
    always_show: bool,
    fade_px: f32,
}

impl ScrollAreaStory {
    pub fn new() -> Self {
        Self {
            always_show: false,
            fade_px: 28.0,
        }
    }
}

impl Render for ScrollAreaStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let always_show = self.always_show;
        let fade_px = self.fade_px;

        let view_vis = cx.entity().downgrade();
        let view_fade = cx.entity().downgrade();

        let vertical_items: Vec<_> = (1..=14)
            .map(|i| {
                (
                    format!(
                        "{} #{:02}",
                        locale.text("内核遥测快照", "Kernel Telemetry Snapshot"),
                        i
                    ),
                    format!(
                        "{} · {} ms",
                        locale.text("帧预算裕度", "Frame budget"),
                        2 + (i % 7)
                    ),
                )
            })
            .collect();

        let vertical_list = div()
            .w_full()
            .p(Spacing::S4)
            .flex()
            .flex_col()
            .gap(Spacing::S2)
            .children(vertical_items.into_iter().map(|(title, meta)| {
                div()
                    .w_full()
                    .px(Spacing::S3)
                    .py(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .bg(colors.surface_muted)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(meta),
                    )
            }));

        let horizontal_cards = div()
            .w(px(960.0))
            .flex_none()
            .pt(Spacing::S4)
            .px(Spacing::S4)
            .pb(Spacing::S5)
            .flex()
            .items_center()
            .gap(Spacing::S3)
            .children((1..=8).map(|i| {
                div()
                    .w(px(104.0))
                    .flex_none()
                    .p(Spacing::S3)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(format!("Stage {:02}", i)),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!("{}%", 82 + i * 2)),
                    )
            }));

        let vis_mode = if always_show {
            ScrollbarsVisibility::Always
        } else {
            ScrollbarsVisibility::Auto
        };

        let controls = div()
            .w_full()
            .max_w(px(560.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("scroll-area-toggle-vis")
                            .size(ButtonSize::Sm)
                            .variant(if always_show {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(if always_show {
                                locale.text("滚动条：常驻 Always", "Scrollbars: Always")
                            } else {
                                locale.text(
                                    "滚动条：自动隐藏 Auto (900ms)",
                                    "Scrollbars: Auto (900ms)",
                                )
                            })
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_vis.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.always_show = !this.always_show;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("scroll-area-toggle-fade")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .label(if fade_px > 0.0 {
                                locale.text("边缘渐隐：28px 开", "Edge fade: 28px ON")
                            } else {
                                locale.text("边缘渐隐：0px 关", "Edge fade: 0px OFF")
                            })
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_fade.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.fade_px = if this.fade_px > 0.0 { 0.0 } else { 28.0 };
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );
        let preview = div()
            .w_full()
            .max_w(px(560.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .w_full()
                    .rounded(Radii::SURFACE)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .overflow_hidden()
                    .child(
                        ScrollArea::new("demo-scroll-vertical", vertical_list)
                            .orientation(ScrollAreaOrientation::Vertical)
                            .corner_radius(Radii::SURFACE)
                            .max_height(220.0)
                            .content_size(None, Some(620.0))
                            .fade(fade_px)
                            .scrollbars(vis_mode)
                            .surface_color(colors.surface)
                            .label("Telemetry log scroll area"),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .rounded(Radii::SURFACE)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .overflow_hidden()
                    .child(
                        ScrollArea::new("demo-scroll-horizontal", horizontal_cards)
                            .orientation(ScrollAreaOrientation::Horizontal)
                            .corner_radius(Radii::SURFACE)
                            .wheel_to_horizontal(true)
                            .max_height(100.0)
                            .content_size(Some(960.0), Some(100.0))
                            .fade(fade_px)
                            .scrollbars(vis_mode)
                            .surface_color(colors.surface)
                            .label("Horizontal pipeline strip"),
                    ),
            );

        ComponentDocPage::new(&SCROLL_AREA_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
