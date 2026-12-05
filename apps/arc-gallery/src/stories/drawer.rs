//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `drawer`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, Drawer, DrawerSide};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DRAWER_DOC: ComponentDoc = ComponentDoc {
    id: "drawer",
    stage: "P3",
    registry_id: "drawer",
    name: Bilingual::new("抽屉面板 Drawer", "Drawer"),
    description: Bilingual::new(
        "从视口或容器四边（Right / Left / Top / Bottom）滑出的抽屉面板：沿 `spring.smooth` 临界阻尼滑入；头部兼具拖拽手柄，向边缘跟手滑行、反向以 `-sqrt(-d)` 橡胶阻尼拉伸，划过 1/3 或速度 > 500px/s 抛掷关闭；退场前 65% 保持不透明，最后 35% 渐隐阴影。",
        "Edge-anchored sliding sheet (`Right | Left | Top | Bottom`): enters on `spring.smooth`; the header doubles as a drag handle that follows toward the edge, rubber-bands via `-sqrt(-d)` the other way, and flings closed past 1/3 or 500px/s; exit holds opacity for 65% before fading the shadow.",
    ),
    preview_code: r#"Drawer::new("inspect-drawer", "节点检查器")
    .description("可拖拽头部向边缘滑动关闭，或切换标题体验 SwapText。")
    .side(DrawerSide::Right)
    .trigger(Button::new("open-drawer").label("打开抽屉"))
    .content(drawer_body)"#,
    when_to_use: &[Bilingual::new(
        "详情检查器、长设置表单、筛选侧栏或跨步骤任务——需要比居中 Dialog 更大的垂直高度。",
        "Detail inspectors, filter panels, or settings sheets that need more vertical room than a centered Dialog.",
    )],
    when_not_to_use: &[Bilingual::new(
        "简短的两按钮确认框——请改用 `ArcDialog`。",
        "Short two-button confirmations — use `ArcDialog` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Drawer::new(id, title)` 创建抽屉，调用 `.side(DrawerSide::Right | Left | Top | Bottom)` 选择锚定边；调用 `.contained(true)` 可将抽屉限制在带 `relative + overflow_hidden` 的父容器内部。",
        "Create with `Drawer::new(id, title)`, choose an edge via `.side(DrawerSide::Right | Left | Top | Bottom)`, and optionally scope it inside a parent container with `.contained(true)`.",
    ),
    usage_code: r#"use arc_ui::{Button, Drawer, DrawerSide};

Drawer::new("settings-drawer", title)
    .description(description)
    .side(DrawerSide::Right)
    .open(is_open)
    .on_open_change(|next, _, cx| { /* sync open state */ })
    .trigger(Button::new("open-btn").label("打开右侧抽屉"))
    .content(panel_body)"#,
    api_props: &[
        ApiPropDoc {
            name: "Drawer::new(id, title)",
            ty: "(impl Into<ElementId>, impl Into<SharedString>)",
            default: "—",
            description: Bilingual::new(
                "创建抽屉并设置标题（打开时更新标题触发 `SwapText`）。",
                "Creates a drawer with a title (live changes animate via `SwapText`).",
            ),
        },
        ApiPropDoc {
            name: ".side(DrawerSide)",
            ty: "Right | Left | Top | Bottom",
            default: "Right",
            description: Bilingual::new(
                "滑出方向与锚定边缘；`Bottom` 模式下顶部自动绘制 36×4px 胶囊抓手条。",
                "Anchored edge; `Bottom` automatically renders the 36×4px top pill grab bar.",
            ),
        },
        ApiPropDoc {
            name: ".contained(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "为 `true` 时挂载在当前相对定位容器内（352px 宽、16% 遮罩、无外阴影），而非全窗口。",
                "Anchors inside the parent container (`352px` wide, 16% dim, no outer shadow) instead of the viewport.",
            ),
        },
        ApiPropDoc {
            name: ".trigger(IntoElement) / .content(IntoElement)",
            ty: "impl IntoElement",
            default: "None",
            description: Bilingual::new(
                "触发器与 `.body` 滚动区内容。",
                "Trigger element and scrollable `.body` content.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Esc",
        action: Bilingual::new("关闭抽屉面板。", "Closes the drawer panel."),
    }],
    accessibility: &[Bilingual::new(
        "面板标记 `Role::Dialog` 与 `aria_label(title)`，关闭按钮标记 `aria_label(\"Close drawer\")`。",
        "Panel carries `Role::Dialog` and `aria_label(title)`; close button carries `aria_label(\"Close drawer\")`.",
    )],
    motion: &[Bilingual::new(
        "面板沿 `spring.smooth (0.35s, bounce 0)` 从边缘滑入；头部拖拽向边缘 1:1 跟随，反向以 `-sqrt(-d)` 橡胶阻尼拉伸，超过 1/3 尺寸或速度 > 500px/s 时抛掷关闭，否则沿 `spring.snappy` 回弹；退场前 65% 保持不透明，后 35% 线性淡出阴影。",
        "Slides from its edge on `spring.smooth`; header drag follows 1:1 toward the edge, rubber-bands via `-sqrt(-d)` away, flings closed past 1/3 extent or 500px/s, or snaps back on `spring.snappy`; exit holds opacity for 65% before fading.",
    )],
    responsive: &[Bilingual::new(
        "左右抽屉最大宽 480px（容器内 352px），上下抽屉最大高 512px，内侧圆角 22px。",
        "Left/Right drawers max out at 480px (352px contained); Top/Bottom max out at 512px with 22px inner corners.",
    )],
    performance: &[Bilingual::new(
        "关闭后完全卸载；拖拽与弹簧收敛后零重绘。",
        "Unmounts when closed; zero redraws once springs settle.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/drawer/drawer.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/drawer/drawer.tsx` & `.module.css`.",
    )],
};

pub struct DrawerStory {
    open: bool,
    side: DrawerSide,
    item_idx: usize,
}

impl DrawerStory {
    pub fn new() -> Self {
        Self {
            open: false,
            side: DrawerSide::Right,
            item_idx: 0,
        }
    }
}

impl Render for DrawerStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let open = self.open;
        let side = self.side;
        let item_idx = self.item_idx;

        let (title, desc) = if item_idx == 0 {
            (
                locale.text("部署流水线 #418", "Deployment pipeline #418"),
                locale.text(
                    "按住此头部向锚定边缘拖拽可关闭，向内拖拽可体验橡胶阻尼。",
                    "Drag this header toward the anchored edge to dismiss, or pull inward to feel the rubber-band.",
                ),
            )
        } else {
            (
                locale.text("运行时环境变量", "Runtime environment variables"),
                locale.text(
                    "标题与副标题在打开状态下通过 SwapText 平滑上浮切换。",
                    "Title and description crossfade vertically in place via SwapText.",
                ),
            )
        };

        let body_el = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .p(Spacing::S4)
                    .rounded(Radii::CONTROL)
                    .bg(colors.surface_muted)
                    .border_1()
                    .border_color(colors.border_subtle)
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_secondary)
                    .child(format!(
                        "{}: {}",
                        locale.text("当前锚定边", "Current side"),
                        side.label()
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("drawer-swap-item")
                            .label(locale.text("切换抽屉条目（SwapText）", "Swap drawer item"))
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Secondary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.item_idx = (this.item_idx + 1) % 2;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("drawer-done-btn")
                            .label(locale.text("关闭抽屉", "Close drawer"))
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Primary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            })),
                    ),
            );

        let side_buttons = DrawerSide::ALL.into_iter().enumerate().map(|(i, s)| {
            let active = s == side;
            Button::new(("drawer-side-btn", i))
                .label(format!("{} drawer", s.label()))
                .size(ButtonSize::Sm)
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.side = s;
                    this.open = true;
                    cx.notify();
                }))
        });

        let preview = div()
            .flex()
            .flex_col()
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .children(side_buttons),
            )
            .child(
                Drawer::new("story-arc-drawer", title)
                    .description(desc)
                    .side(side)
                    .open(open)
                    .on_open_change(cx.listener(|this, next: &bool, _, cx| {
                        this.open = *next;
                        cx.notify();
                    }))
                    .content(body_el),
            );

        ComponentDocPage::new(&DRAWER_DOC, preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_motion::{ReducedMotionChoice, set_reduced_motion};
    use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
    use gpui_kit::{
        App, ElementId, MouseButton, TestAppContext, point, px, size,
        test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _},
    };

    fn child(name: &'static str) -> ElementId {
        ElementId::NamedChild(ElementId::from("story-arc-drawer").into(), name.into())
    }

    fn settle(w: &mut Window, cx: &mut App) {
        cx.background_executor()
            .advance_clock(std::time::Duration::from_millis(400));
        for _ in 0..3 {
            w.render_frame(cx);
        }
    }

    /// 固定在预览容器中的抽屉仍以窗口层绘制：遮罩铺满窗口、Esc 关闭、容器尺寸不变。
    #[gpui_kit::test]
    fn fixed_preview_drawer_uses_window_layer_and_esc_closes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            set_reduced_motion(ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| DrawerStory::new());
        for width in [900.0, 420.0] {
            cx.simulate_resize(size(px(width), px(1000.0)));
            cx.update(|w, cx| {
                w.render_frame(cx);
                w.render_frame(cx);
                let frame = w.find("doc-preview-frame-drawer").bounds();
                let button = w.find_by_label("Right drawer").bounds();
                w.pointer_down(button.center(), MouseButton::Left, cx);
                w.pointer_up(button.center(), MouseButton::Left, cx);
                w.render_frame(cx);
                w.render_frame(cx);
                assert!(view.read(cx).open);
                let backdrop = w.find(child("backdrop")).bounds();
                assert_eq!(backdrop.origin, point(px(0.0), px(0.0)));
                assert_eq!(backdrop.size, size(px(width), px(1000.0)));

                w.press("escape", cx);
                w.render_frame(cx);
                assert!(!view.read(cx).open);
                settle(w, cx);
                assert_eq!(w.find("doc-preview-frame-drawer").bounds(), frame);
            });
        }
    }
}
