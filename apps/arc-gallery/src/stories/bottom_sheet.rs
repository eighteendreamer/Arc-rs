//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `bottom-sheet`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{BottomSheet, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const BOTTOM_SHEET_DOC: ComponentDoc = ComponentDoc {
    id: "bottom-sheet",
    stage: "P3",
    registry_id: "bottom-sheet",
    name: Bilingual::new("底部多挡面板 Bottom sheet", "Bottom sheet"),
    description: Bilingual::new(
        "锚定在视口底部的多挡位（detents）滑动面板：默认支持 `[0.45, 0.92]` 两档停留高度与底部 160px 延伸；遮罩浓度由面板当前垂直偏移连续派生（最高档 1.0、最低档 0.78、关闭位 0.0）；向上超越最高档采用 iOS 渐近橡胶拉伸（上限 120px），释放时以 0.20s 动量投影与 320px/s 轻拂阈值就近吸附或关闭。",
        "Multi-detent bottom sheet (`[0.45, 0.92]` by default) with a 160px bottom extension: backdrop dim is a continuous function of sheet offset (1.0 at the tallest stop, 0.78 at the lowest, 0.0 when closed); upward overdrag uses iOS asymptotic rubber-banding (120px cap) and release snaps via 0.20s velocity projection or a 320px/s flick.",
    ),
    preview_code: r#"BottomSheet::new("share-sheet", "分享与导出")
    .description("拖拽顶部抓手或点击胶囊条在 45% / 92% 挡位间切换。")
    .detents([0.45, 0.92])
    .trigger(Button::new("open-sheet").label("打开底部面板"))
    .content(sheet_body)"#,
    when_to_use: &[Bilingual::new(
        "需要在半屏摘要（如曲目控制、分享菜单、筛选器）与接近全屏详情之间流畅切换的底部浮层。",
        "Bottom-anchored flows that need both a half-height peek and a near-full-height expanded view.",
    )],
    when_not_to_use: &[Bilingual::new(
        "固定单一尺寸的侧边或底部面板——请改用 `Drawer`。",
        "Single-height edge panels — use `Drawer` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `BottomSheet::new(id, title)` 创建面板，使用 `.detents([0.45, 0.92])` 配置一或多个按高度比例排序的停留挡位；可受控绑定 `.open(bool)` 与 `.detent(usize)`。",
        "Create with `BottomSheet::new(id, title)`, configure resting height fractions via `.detents([0.45, 0.92])`, and optionally control `.open(bool)` and `.detent(usize)`.",
    ),
    usage_code: r#"use arc_ui::{BottomSheet, Button};

BottomSheet::new("inspector-sheet", "音频路由与混音")
    .description("支持三档高度（38% / 64% / 92%）与抓手键盘方向键切换。")
    .detents([0.38, 0.64, 0.92])
    .open(is_open)
    .detent(active_detent)
    .on_open_change(|next, _, cx| { /* sync open */ })
    .on_detent_change(|idx, _, cx| { /* sync detent */ })
    .trigger(Button::new("open-btn").label("打开多挡面板"))
    .content(sheet_body)"#,
    api_props: &[
        ApiPropDoc {
            name: "BottomSheet::new(id, title)",
            ty: "(impl Into<ElementId>, impl Into<SharedString>)",
            default: "—",
            description: Bilingual::new(
                "创建底部多挡面板并设置标题。",
                "Creates a bottom sheet with the given ID and title.",
            ),
        },
        ApiPropDoc {
            name: ".detents(IntoIterator<Item = f32>)",
            ty: "Vec<f32>",
            default: "[0.45, 0.92]",
            description: Bilingual::new(
                "按视口高度比例定义的停留挡位，内部自动过滤并升序排列。",
                "Resting heights as fractions of viewport height, automatically sorted ascending.",
            ),
        },
        ApiPropDoc {
            name: ".initial_detent(usize) / .detent(usize)",
            ty: "usize",
            default: "0",
            description: Bilingual::new(
                "打开时的初始挡位索引，或受控当前挡位索引。",
                "Initial detent index on open, or controlled active detent index.",
            ),
        },
        ApiPropDoc {
            name: ".on_detent_change(Fn(&usize, &mut Window, &mut App))",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "拖拽吸附、点击抓手或方向键切换挡位时触发。",
                "Fired when drag snap, grabber click, or arrow keys change the active detent.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "展开到更高一档 / 收起到更低一档。",
                "Steps to the next taller or shorter detent.",
            ),
        },
        KeyBindingDoc {
            key: "End / Home",
            action: Bilingual::new(
                "直接跳至最高挡位 / 最低挡位。",
                "Jumps directly to the tallest or shortest detent.",
            ),
        },
        KeyBindingDoc {
            key: "Esc",
            action: Bilingual::new("关闭底部面板。", "Dismisses the bottom sheet."),
        },
    ],
    accessibility: &[Bilingual::new(
        "面板标记 `Role::Dialog` 与 `aria_label(title)`；顶部抓手按钮根据当前是否处于最高挡位动态提供 `Expand sheet` / `Collapse sheet` 无障碍标签。",
        "Sheet carries `Role::Dialog` and `aria_label(title)`; the grabber button announces `Expand sheet` or `Collapse sheet` based on the active detent.",
    )],
    motion: &[Bilingual::new(
        "单一垂直坐标 `y` 由 `spring.smooth (0.35s, bounce 0)`（打开/换挡）与 `physical(0.30, 0)`（退场）驱动，并承接手势释放时的瞬时速度；向上越界采用渐近橡胶函数 `(1 - 1/(d*0.55/120 + 1)) * 120`；遮罩暗度由位置连续插值，无需独立定时器。",
        "A single vertical coordinate `y` is driven by `spring.smooth` (open/snap) and `physical(0.30, 0)` (close) seeded with release velocity; overdrag uses asymptotic rubber resistance approaching 120px; backdrop dim is derived directly from `y`.",
    )],
    responsive: &[Bilingual::new(
        "最大宽度 `36rem (576px)` 居中贴底，底部延伸 `160px` 隐藏裙边以防上拉露底。",
        "Centered bottom sheet capped at `36rem (576px)` wide with a `160px` bottom skirt extension.",
    )],
    performance: &[Bilingual::new(
        "关闭且弹簧落回 `full_height + 40px` 后完全卸载；静止时零帧循环。",
        "Unmounts once closed and settled past `full_height + 40px`; zero frame ticks when idle.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/bottom-sheet/bottom-sheet.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/bottom-sheet/bottom-sheet.tsx` & `.module.css`.",
    )],
};

pub struct BottomSheetStory {
    open: bool,
    detent: usize,
    three_stops: bool,
}

impl BottomSheetStory {
    pub fn new() -> Self {
        Self {
            open: false,
            detent: 0,
            three_stops: true,
        }
    }
}

impl Render for BottomSheetStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let open = self.open;
        let detent = self.detent;
        let three_stops = self.three_stops;
        let stops: Vec<f32> = if three_stops {
            vec![0.40, 0.66, 0.92]
        } else {
            vec![0.45, 0.92]
        };

        let view_open = cx.entity().downgrade();
        let view_detent = cx.entity().downgrade();
        let view_step_0 = cx.entity().downgrade();
        let view_step_1 = cx.entity().downgrade();
        let view_step_2 = cx.entity().downgrade();
        let view_close = cx.entity().downgrade();

        let tracks = [
            (
                locale.text(
                    "1. 弹簧物理与临界阻尼",
                    "1. Spring Physics & Critical Damping",
                ),
                locale.text(
                    "03:42 · 无过冲平滑落位",
                    "03:42 · Smooth zero-overshoot settle",
                ),
            ),
            (
                locale.text("2. 渐近橡胶越界拉伸", "2. Asymptotic Rubber-Band Overdrag"),
                locale.text(
                    "04:15 · 120px 渐近阻力上限",
                    "04:15 · 120px asymptotic stretch cap",
                ),
            ),
            (
                locale.text("3. 位置派生连续背景变暗", "3. Position-Driven Backdrop Dim"),
                locale.text(
                    "02:58 · 低档 78% → 最高档 100%",
                    "02:58 · 78% low stop -> 100% top stop",
                ),
            ),
            (
                locale.text(
                    "4. 0.20s 动量速度投影",
                    "4. 0.20s Momentum Velocity Projection",
                ),
                locale.text(
                    "05:10 · 320px/s 轻拂跨档推进",
                    "05:10 · 320px/s flick advances a stop",
                ),
            ),
        ];

        let sheet_body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("sheet-jump-0")
                            .size(ButtonSize::Sm)
                            .variant(if detent == 0 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("低档 (Peek)", "Low stop"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_step_0.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.detent = 0;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("sheet-jump-1")
                            .size(ButtonSize::Sm)
                            .variant(if detent == 1 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(if three_stops {
                                locale.text("中档 (66%)", "Mid stop (66%)")
                            } else {
                                locale.text("高档 (92%)", "Top stop (92%)")
                            })
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_step_1.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.detent = 1;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .children(three_stops.then(|| {
                        Button::new("sheet-jump-2")
                            .size(ButtonSize::Sm)
                            .variant(if detent == 2 {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("最高档 (92%)", "Top stop (92%)"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_step_2.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.detent = 2;
                                        cx.notify();
                                    });
                                }
                            })
                    }))
                    .child(
                        Button::new("sheet-close-action")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .label(locale.text("收起关闭", "Dismiss"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_close.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.open = false;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            )
            .children(tracks.into_iter().map(|(name, meta)| {
                div()
                    .w_full()
                    .p(Spacing::S3)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.foreground)
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(meta),
                    )
            }));

        let view_mode = cx.entity().downgrade();
        let controls = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("sheet-toggle-stops")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .label(if three_stops {
                                locale.text(
                                    "当前：三档 [40%, 66%, 92%]",
                                    "Mode: 3 detents [40%, 66%, 92%]",
                                )
                            } else {
                                locale.text("当前：两档 [45%, 92%]", "Mode: 2 detents [45%, 92%]")
                            })
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_mode.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.three_stops = !this.three_stops;
                                        this.detent = 0;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );
        let preview = div().child(
                BottomSheet::new(
                    "demo-bottom-sheet",
                    locale.text("交互声学与物理播放列表", "Interactive Physics Playlist"),
                )
                .description(locale.text(
                    "按住头部上下拖拽、点击顶部胶囊条或按 ↑/↓ 方向键在不同挡位间吸附切换。",
                    "Drag the header up/down, click the top grabber pill, or press ArrowUp/ArrowDown to step detents.",
                ))
                .detents(stops)
                .open(open)
                .detent(detent)
                .on_open_change(move |next, _, cx| {
                    if let Some(v) = view_open.upgrade() {
                        v.update(cx, |this, cx| {
                            this.open = *next;
                            cx.notify();
                        });
                    }
                })
                .on_detent_change(move |idx, _, cx| {
                    if let Some(v) = view_detent.upgrade() {
                        v.update(cx, |this, cx| {
                            this.detent = *idx;
                            cx.notify();
                        });
                    }
                })
                .trigger(
                    Button::new("open-bottom-sheet-btn")
                        .variant(ButtonVariant::Primary)
                        .label(locale.text("打开底部多挡面板", "Open Bottom Sheet")),
                )
                .content(sheet_body),
            );

        ComponentDocPage::new(&BOTTOM_SHEET_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{App, ElementId, TestAppContext, point, px, size, test::TestWindowExt as _};

    fn child(name: &'static str) -> ElementId {
        ElementId::NamedChild(ElementId::from("demo-bottom-sheet").into(), name.into())
    }

    fn settle(w: &mut Window, cx: &mut App) {
        cx.background_executor()
            .advance_clock(std::time::Duration::from_millis(400));
        for _ in 0..3 {
            w.render_frame(cx);
        }
    }

    /// 底部面板在固定预览内打开时仍铺满窗口底部，关闭后容器尺寸保持不变。
    #[gpui_kit::test]
    fn fixed_preview_bottom_sheet_uses_window_layer_and_closes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| BottomSheetStory::new());
        for width in [900.0, 420.0] {
            cx.simulate_resize(size(px(width), px(1000.0)));
            cx.update(|w, cx| {
                w.render_frame(cx);
                w.render_frame(cx);
                let frame = w.find("doc-preview-frame-bottom-sheet").bounds();
                w.click("open-bottom-sheet-btn", cx);
                w.render_frame(cx);
                w.render_frame(cx);
                assert!(view.read(cx).open);

                let backdrop = w.find(child("backdrop")).bounds();
                assert_eq!(backdrop.origin, point(px(0.0), px(0.0)));
                assert_eq!(backdrop.size, size(px(width), px(1000.0)));
                let sheet = w.find(child("content")).bounds();
                assert!(
                    sheet.bottom() >= px(1000.0) - px(1.0),
                    "面板应贴住窗口底部：{sheet:?}"
                );
                assert!(sheet.size.width <= px(width));

                w.click("sheet-close-action", cx);
                w.render_frame(cx);
                assert!(!view.read(cx).open);
                settle(w, cx);
                assert_eq!(w.find("doc-preview-frame-bottom-sheet").bounds(), frame);
            });
        }
    }
}
