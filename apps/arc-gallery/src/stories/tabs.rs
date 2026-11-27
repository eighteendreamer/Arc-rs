//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for P1 `tabs` with bilingual zh-CN / en-US copy.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{TabItem, Tabs};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, px,
};

pub struct TabsStory {
    active_primary: SharedString,
    active_overflow: SharedString,
}

impl TabsStory {
    pub fn new() -> Self {
        Self {
            active_primary: "overview".into(),
            active_overflow: "mon".into(),
        }
    }
}

impl Render for TabsStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        div()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XL)
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(locale.text("标签页 Tabs", "Tabs")),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "作用域 FLIP 共享布局高亮（spring.morph）、方向性面板滑入、高度平滑变形与溢出边缘渐隐。",
                                "Scoped FLIP shared-layout highlight (motion.spring.morph), directional panel slide, height morphing, and overflow scroll fades.",
                            )),
                    ),
            )
            .child(
                div()
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        Tabs::new("story-tabs-primary")
                            .value(self.active_primary.clone())
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.active_primary = next.clone();
                                cx.notify();
                            }))
                            .tab(
                                TabItem::new("overview", locale.text("概览", "Overview")).content(
                                    move |_, _| {
                                        div().child(locale.text(
                                            "概览面板：展示高亮胶囊在标签间顺滑 FLIP 过渡与方向性内容入场。",
                                            "Overview panel: concise summary demonstrating smooth shared-layout pill gliding and directional panel motion.",
                                        ))
                                    },
                                ),
                            )
                            .tab(
                                TabItem::new("activity", locale.text("动态与日志", "Activity & Logs"))
                                    .content(move |_, _| {
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(Spacing::S2)
                                            .child(locale.text(
                                                "动态 1 — 生产环境部署完成，耗时 4.2s。",
                                                "Activity line 1 — Deployment succeeded in 4.2s.",
                                            ))
                                            .child(locale.text(
                                                "动态 2 — Arc 动效令牌已同步至 GPUI Kit 主题。",
                                                "Activity line 2 — Theme tokens synced to GPUI Kit.",
                                            ))
                                            .child(locale.text(
                                                "动态 3 — 更高面板用于观察容器高度弹簧变形。",
                                                "Activity line 3 — Taller panel tests smooth height morphing.",
                                            ))
                                    }),
                            )
                            .tab(
                                TabItem::new("settings", locale.text("设置", "Settings")).content(
                                    move |_, _| {
                                        div().child(locale.text(
                                            "设置面板：支持键盘 Left / Right / Home / End 移动焦点，Enter / Space 激活。",
                                            "Settings panel: keyboard Left/Right/Home/End + Enter/Space.",
                                        ))
                                    },
                                ),
                            )
                            .tab(
                                TabItem::new("archived", locale.text("已归档", "Archived"))
                                    .disabled(true)
                                    .content(move |_, _| {
                                        div().child(locale.text("禁用标签", "Disabled tab"))
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "限制宽度 320px：触发左右滚动按钮与 35px 渐变边缘渐隐遮罩",
                                "Constrained width (320px) with overflow scroll controls & 35px edge-fade mask",
                            )),
                    )
                    .child(
                        Tabs::new("story-tabs-overflow")
                            .max_width(px(320.0))
                            .value(self.active_overflow.clone())
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.active_overflow = next.clone();
                                cx.notify();
                            }))
                            .tabs([
                                TabItem::new("mon", locale.text("周一", "Monday"))
                                    .content(move |_, _| div().child(locale.text("周一排期", "Monday schedule"))),
                                TabItem::new("tue", locale.text("周二", "Tuesday"))
                                    .content(move |_, _| div().child(locale.text("周二排期", "Tuesday schedule"))),
                                TabItem::new("wed", locale.text("周三", "Wednesday"))
                                    .content(move |_, _| div().child(locale.text("周三排期", "Wednesday schedule"))),
                                TabItem::new("thu", locale.text("周四", "Thursday"))
                                    .content(move |_, _| div().child(locale.text("周四排期", "Thursday schedule"))),
                                TabItem::new("fri", locale.text("周五", "Friday"))
                                    .content(move |_, _| div().child(locale.text("周五排期", "Friday schedule"))),
                                TabItem::new("sat", locale.text("周六", "Saturday"))
                                    .content(move |_, _| div().child(locale.text("周六排期", "Saturday schedule"))),
                            ]),
                    ),
            )
    }
}
