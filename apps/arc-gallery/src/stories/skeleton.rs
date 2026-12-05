//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `skeleton`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, Skeleton};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, Styled, TestSupportExt,
    Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const SKELETON_DOC: ComponentDoc = ComponentDoc {
    id: "skeleton",
    stage: "P2",
    registry_id: "skeleton",
    name: Bilingual::new("骨架屏 Skeleton", "Skeleton"),
    description: Bilingual::new(
        "平静且有限的加载占位：每个色块比上一块晚 90ms 呼吸一次（约 20 秒后静止），可选头像与 1–6 行文本，加载完成后淡入并上浮 4px 切换为真实内容。",
        "Calm, finite loading placeholder: blocks pulse a beat apart (resting after ~20s) with optional avatar and 1–6 lines, crossfading to real content with a 4px rise.",
    ),
    preview_code: r#"Skeleton::new("profile")
    .avatar(true)
    .lines(3)
    .loading(self.loading)
    .content(profile_card)"#,
    when_to_use: &[Bilingual::new(
        "内容形状可预知的异步加载（卡片、列表行、个人资料）。",
        "Async loads with a predictable shape: cards, list rows, profiles.",
    )],
    when_not_to_use: &[Bilingual::new(
        "进度可量化——应使用 Progress。",
        "Quantifiable progress — use Progress.",
    )],
    usage_intro: Bilingual::new(
        "单独使用即为占位；同时提供 `.content(...)` 与 `.loading(bool)` 时，在加载结束时自动淡入内容。",
        "Use alone as a placeholder, or pair `.content(...)` with `.loading(bool)` to crossfade when loading ends.",
    ),
    usage_code: r#"use arc_ui::Skeleton;

Skeleton::new("feed").lines(4)"#,
    api_props: &[
        ApiPropDoc {
            name: ".lines(usize)",
            ty: "usize",
            default: "3",
            description: Bilingual::new(
                "文本行数，夹取到 1–6。",
                "Text line count, clamped to 1–6.",
            ),
        },
        ApiPropDoc {
            name: ".avatar(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "左侧圆形头像占位。",
                "Leading circular avatar placeholder.",
            ),
        },
        ApiPropDoc {
            name: ".content(el) / .loading(bool)",
            ty: "impl IntoElement / bool",
            default: "None / true",
            description: Bilingual::new(
                "加载结束后展示的真实内容及加载状态开关。",
                "Real content and the loading flag controlling the swap.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "占位块为纯装饰；`label` 描述加载状态以便辅助技术读出，减弱动画下不再呼吸。",
        "Blocks are decorative; `label` describes the loading state, and the pulse stops under reduced motion.",
    )],
    motion: &[Bilingual::new(
        "呼吸 `1.8s`、透明度 `1.0 -> 0.52 -> 1.0`（`ease.in_out`），逐块错开 90ms，共 11 轮后静止；内容以 `duration.standard` 淡入并上浮 4px。",
        "1.8s pulse `1.0 -> 0.52 -> 1.0` (`ease.in_out`), staggered 90ms per block for 11 cycles; content fades in over `duration.standard` with a 4px rise.",
    )],
    responsive: &[Bilingual::new(
        "全宽布局，首行 48%、末行 72%、其余 100% 宽度。",
        "Full-width layout: first line 48%, last 72%, others 100%.",
    )],
    performance: &[Bilingual::new(
        "仅在前 ~20 秒请求动画帧，之后零开销。",
        "Requests animation frames for only the first ~20s, then zero cost.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/skeleton/skeleton.tsx`；本地设计：占位与内容之间的高度弹簧过渡（HeightFrame）简化为淡入切换。",
        "Upstream: `Arc源码/arc-library/registry/components/skeleton/skeleton.tsx`; local design: the HeightFrame spring between placeholder and content is simplified to a crossfade.",
    )],
};

pub struct SkeletonStory {
    loading: bool,
}

impl SkeletonStory {
    pub fn new() -> Self {
        Self { loading: true }
    }
}

impl Render for SkeletonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let card = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.foreground)
                    .child(locale.text("Elia Kuratli", "Elia Kuratli")),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_secondary)
                    .child(locale.text(
                        "Arc 设计系统作者，专注动效与细节。",
                        "Author of the Arc design system, focused on motion and detail.",
                    )),
            );

        // max_w 只限制上限，不能在居中父布局中提供实际宽度；
        // 必须接通百分比宽度链，避免按头像最小内容收缩成细条。
        let preview = div()
            .w_full()
            .min_w_0()
            .max_w(px(420.0))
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
                    .id("story-skeleton-card-frame")
                    .test_support()
                    .w_full()
                    .min_w_0()
                    .child(
                        Skeleton::new("story-skeleton-card")
                            .label(locale.text("正在加载资料", "Loading profile"))
                            .avatar(true)
                            .lines(3)
                            .loading(self.loading)
                            .content(card),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .child(Skeleton::new("story-skeleton-plain").lines(4)),
            );
        let controls = div().child(
            div().child(
                Button::new("story-skeleton-toggle")
                    .label(if self.loading {
                        locale.text("完成加载", "Finish loading")
                    } else {
                        locale.text("重新加载", "Reload")
                    })
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loading = !this.loading;
                        cx.notify();
                    })),
            ),
        );

        ComponentDocPage::new(&SKELETON_DOC, preview).preview_controls(controls)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{TestAppContext, size, test::TestWindowExt as _};

    #[gpui_kit::test]
    fn skeleton_preview_keeps_readable_width_across_loading_and_resize(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| SkeletonStory::new());
        for width in [900.0, 600.0] {
            cx.simulate_resize(size(px(width), px(900.0)));
            cx.update(|window, cx| {
                for mode in [ThemeMode::Light, ThemeMode::Dark] {
                    install_arc_theme(mode, Accent::Neutral, cx);
                    for loading in [true, false, true] {
                        view.update(cx, |story, cx| {
                            story.loading = loading;
                            cx.notify();
                        });
                        window.render_frame(cx);
                        window.render_frame(cx);
                        let frame = window.find("doc-preview-frame-skeleton").bounds();
                        let card = window.find("story-skeleton-card-frame").bounds();
                        assert!(card.size.width >= px(300.0), "preview collapsed: {card:?}");
                        assert!(card.size.width <= px(420.0));
                        assert!(card.left() >= frame.left() && card.right() <= frame.right());
                    }
                }
                window.click("story-skeleton-toggle", cx);
                assert!(!view.read(cx).loading);
                window.click("story-skeleton-toggle", cx);
                assert!(view.read(cx).loading);
            });
        }
    }
}
