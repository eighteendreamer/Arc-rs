//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `tooltip`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ArcTooltip, Button, ButtonSize, ButtonVariant, TooltipSide};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, assets::IconName, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TOOLTIP_DOC: ComponentDoc = ComponentDoc {
    id: "tooltip",
    stage: "P3",
    registry_id: "tooltip",
    name: Bilingual::new("工具提示 Tooltip", "Tooltip"),
    description: Bilingual::new(
        "悬停 250ms 后在触发器一侧升起一条说明气泡；相邻触发器之间共享 300ms 的「预热窗口」，窗口内直接出现、不再等待也不再上浮。",
        "Hovering for 250ms lifts a short bubble beside the trigger; neighbouring triggers share a 300ms warm window where the next bubble appears instantly, without the wait or the rise.",
    ),
    preview_code: r#"ArcTooltip::new("save", "保存更改")
    .side(TooltipSide::Top)
    .child(Button::new("save-btn").label("保存"))"#,
    when_to_use: &[Bilingual::new(
        "图标按钮或缩写需要补充一句解释，且不适合常驻文字。",
        "Icon-only buttons or abbreviations that need one short line of context.",
    )],
    when_not_to_use: &[Bilingual::new(
        "需要点击、输入或长内容的浮层——使用 Popover。",
        "Floats that must be clicked, typed into, or hold long content — use Popover.",
    )],
    usage_intro: Bilingual::new(
        "把触发器 `.child(...)` 交给 `ArcTooltip`，`.side(...)` 指定偏好方向（空间不足时自动翻转到另一侧）；浮层由窗口级 `ArcOverlay` 统一绘制，应用启动时调用一次 `install_overlay_layer`。",
        "Hand the trigger to `.child(...)` and pick a preferred `.side(...)` (it flips when space runs out). Floats are drawn by the window-level `ArcOverlay`, installed once at startup with `install_overlay_layer`.",
    ),
    usage_code: r#"use arc_ui::{ArcTooltip, TooltipSide, install_overlay_layer};

install_overlay_layer(cx); // once, before opening windows

ArcTooltip::new("copy", "复制链接")
    .side(TooltipSide::Right)
    .child(Button::new("copy-btn").label("复制"))"#,
    api_props: &[
        ApiPropDoc {
            name: "ArcTooltip::new(id, text)",
            ty: "&str | String",
            default: "—",
            description: Bilingual::new(
                "工具提示的唯一 id 与文案。",
                "Unique tooltip id and copy.",
            ),
        },
        ApiPropDoc {
            name: ".side(TooltipSide)",
            ty: "Top | Bottom | Left | Right",
            default: "Top",
            description: Bilingual::new(
                "偏好的方向；空间不足时自动翻转并夹在窗口内。",
                "Preferred side; flips and clamps to stay inside the window.",
            ),
        },
        ApiPropDoc {
            name: ".child(element)",
            ty: "impl IntoElement",
            default: "空",
            description: Bilingual::new(
                "悬停触发器，整块区域都可触发。",
                "Hover trigger; the whole area is interactive.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "—",
        action: Bilingual::new(
            "Arc 版的工具提示只响应指针悬停，键盘聚焦不弹出（见可达性）。",
            "Arc's tooltip reacts to pointer hover only; keyboard focus does not open it (see Accessibility).",
        ),
    }],
    accessibility: &[Bilingual::new(
        "气泡自身是 `Role::Tooltip` 并以文案命名；GPUI 暂无 `aria-describedby`，因此触发器请把同样的信息写进 `aria_label` 或可见文案。",
        "The bubble is a named `Role::Tooltip`; GPUI has no `aria-describedby` yet, so keep the same information in the trigger's `aria_label` or visible copy.",
    )],
    motion: &[Bilingual::new(
        "首次出现等 `250ms`，随后 `160ms` / `ease.enter` 淡入并从触发器方向浮起 `3px`；离开后 `120ms` / `ease.standard` 淡出。预热窗口内跳过等待与上浮。减弱动画下直接显示。",
        "First show waits `250ms`, then fades in over `160ms` / `ease.enter` with a `3px` rise from the trigger; leaving fades out over `120ms` / `ease.standard`. Inside the warm window the wait and rise are skipped. Reduced motion shows instantly.",
    )],
    responsive: &[Bilingual::new(
        "气泡最宽 15rem，超出自动换行；靠近窗口边缘时按偏好方向翻转并保留 4px 边距。",
        "Bubbles cap at 15rem and wrap; near a window edge they flip and keep a 4px margin.",
    )],
    performance: &[Bilingual::new(
        "只有一个共享浮层，静止时不请求帧；等待与淡入淡出期间最多连续渲染 250 + 160ms。",
        "A single shared layer draws every tooltip; no frames at rest, and at most 250ms + 160ms of rendering per hover.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/tooltip/tooltip.tsx`；本地设计：省略进入的 `scale(.97→1)` 与文字换行时的宽度弹簧（GPUI 无元素变换/宽度测量），延迟走 `MotionClock`，因此画廊 0.25x 慢放时等待也一起变慢。",
        "Upstream: `Arc源码/arc-library/registry/components/tooltip/tooltip.tsx`; local design: the `scale(.97→1)` enter and the text-swap width spring are omitted (no element transforms or width measurement), and the delay runs on `MotionClock`, so the gallery's 0.25x slow-mo slows the wait too.",
    )],
};

pub struct TooltipStory;

impl TooltipStory {
    pub fn new() -> Self {
        Self
    }
}

impl Render for TooltipStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let sides = [
            (
                TooltipSide::Top,
                locale.text("上方", "Top"),
                locale.text("从下方浮起 3px", "Rises 3px from below"),
            ),
            (
                TooltipSide::Bottom,
                locale.text("下方", "Bottom"),
                locale.text("向下浮出", "Drops below"),
            ),
            (
                TooltipSide::Left,
                locale.text("左侧", "Left"),
                locale.text("向左侧展开", "Opens to the left"),
            ),
            (
                TooltipSide::Right,
                locale.text("右侧", "Right"),
                locale.text("向右侧展开", "Opens to the right"),
            ),
        ];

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
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "四个方向：悬停 250ms 后出现",
                                "Four sides: appears after a 250ms hover",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .children(sides.into_iter().enumerate().map(
                                |(index, (side, label, hint))| {
                                    ArcTooltip::new(
                                        format!("story-tooltip-side-{index}"),
                                        hint,
                                    )
                                    .side(side)
                                    .child(
                                        Button::new(format!("story-tooltip-trigger-{index}"))
                                            .label(label)
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm),
                                    )
                                },
                            )),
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
                            .child(locale.text(
                                "预热窗口：先把指针移到第一个图标，再横向移到第二个——第二个不再等待",
                                "Warm window: hover the first icon, then slide to the second — no second wait",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .children(
                                [
                                    (IconName::Bold, "粗体", "Bold"),
                                    (IconName::Italic, "斜体", "Italic"),
                                    (IconName::Underline, "下划线", "Underline"),
                                    (IconName::Link, "链接", "Link"),
                                ]
                                .into_iter()
                                .enumerate()
                                .map(|(index, (icon, zh, en))| {
                                    let text = locale.text(zh, en);
                                    ArcTooltip::new(
                                        format!("story-tooltip-warm-{index}"),
                                        text.to_string(),
                                    )
                                    .side(TooltipSide::Top)
                                    .child(
                                        Button::new(format!("story-tooltip-warm-btn-{index}"))
                                            .icon(icon)
                                            .accessibility_label(text)
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm),
                                    )
                                }),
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
                            .child(locale.text("长文案自动换行", "Long copy wraps")),
                    )
                    .child(ArcTooltip::new(
                        "story-tooltip-long",
                        locale.text(
                            "工具提示只承载一句短说明；如果这段文字超过两行，说明它应该改用 Popover 或常驻说明文字。",
                            "Tooltips hold one short line; if this runs past two lines it should be a Popover or persistent helper text.",
                        ),
                    )
                    .child(
                        Button::new("story-tooltip-long-btn")
                            .label(locale.text("长文案示例", "Long copy"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm),
                    )),
            )
            .child(div().h(px(1.0)).w_full().bg(colors.border));

        ComponentDocPage::new(&TOOLTIP_DOC, preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{
        Role, TestAppContext,
        test::{TestQueryExt as _, TestWindowExt as _},
    };

    #[gpui_kit::test]
    fn tooltip_toolbar_icons_keep_semantic_names_and_equal_targets(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (_view, cx) = cx.add_window_view(|_, _| TooltipStory::new());
        cx.update(|window, cx| {
            for mode in [ThemeMode::Light, ThemeMode::Dark] {
                install_arc_theme(mode, Accent::Neutral, cx);
                for locale in [Locale::ZhCn, Locale::EnUs] {
                    set_locale(locale, cx);
                    window.render_frame(cx);
                    window.render_frame(cx);
                    let mut previous = None;
                    for (zh, en) in [
                        ("粗体", "Bold"),
                        ("斜体", "Italic"),
                        ("下划线", "Underline"),
                        ("链接", "Link"),
                    ] {
                        let button = window.find_by_label(locale.text(zh, en));
                        assert_eq!(button.role(), Some(Role::Button));
                        let bounds = button.bounds();
                        assert!(bounds.size.width >= ButtonSize::Sm.min_height());
                        assert_eq!(bounds.size.width, bounds.size.height);
                        if let Some(previous) = previous {
                            assert_eq!(bounds.size, previous);
                        }
                        previous = Some(bounds.size);
                    }
                }
            }
        });
    }
}
