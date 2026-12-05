//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `pagination`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, Pagination};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const PAGINATION_DOC: ComponentDoc = ComponentDoc {
    id: "pagination",
    stage: "P2",
    registry_id: "pagination",
    name: Bilingual::new("分页 Pagination", "Pagination"),
    description: Bilingual::new(
        "上一页/下一页箭头包裹最多 5 个页码按钮；当前位置的标记以 `spring.morph` 在页码之间滑行，五页窗口随当前页移动。",
        "Previous / next steppers around a window of up to five page buttons; one mark glides between pages on `spring.morph` while the window follows the current page.",
    ),
    preview_code: r#"Pagination::new("pager", self.page, 10)
    .on_page_change(cx.listener(|this, page, _, cx| {
        this.page = *page;
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "长列表或结果集需要分段浏览、且用户需要明确知道总页数时。",
        "Long lists or result sets split into pages where the total page count matters.",
    )],
    when_not_to_use: &[Bilingual::new(
        "内容可以无限滚动或只是同级切换——使用滚动列表或 Tabs。",
        "Infinite scroll content, or sibling switching — use a scroll list or Tabs.",
    )],
    usage_intro: Bilingual::new(
        "传入当前页（从 1 开始）与总页数，用 `.on_page_change(fn)` 接收目标页；`.label(...)` 为该组翻页控件提供无障碍名称。",
        "Pass the 1-based current page and the page count, receive the target via `.on_page_change(fn)`; `.label(...)` names the navigation group.",
    ),
    usage_code: r#"use arc_ui::Pagination;

Pagination::new("results", page, 12).on_page_change(|next, _, _| go(*next))"#,
    api_props: &[
        ApiPropDoc {
            name: "Pagination::new(id, page, page_count)",
            ty: "usize, usize",
            default: "—",
            description: Bilingual::new(
                "当前页（1 基）与总页数；`page_count == 0` 时不渲染。",
                "1-based current page and total pages; renders nothing when `page_count == 0`.",
            ),
        },
        ApiPropDoc {
            name: ".on_page_change(fn)",
            ty: "Fn(&usize, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击页码或箭头时回调目标页，由调用方更新受控页码。",
                "Called with the target page on click; the caller owns the page state.",
            ),
        },
        ApiPropDoc {
            name: ".label(text)",
            ty: "SharedString",
            default: "\"Pagination\"",
            description: Bilingual::new(
                "翻页组的无障碍名称。",
                "Accessible name for the navigation group.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab -> Enter / Space",
        action: Bilingual::new(
            "逐个聚焦箭头与页码按钮，Enter/Space 触发翻页。",
            "Tab through steppers and page buttons; Enter/Space activates.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "外层为 `Role::Group` 并带组名；每个按钮都有 `Previous page` / `Page N` / `Next page` 名称，首末页箭头分别禁用。",
        "The container is a named `Role::Group`; buttons are labelled `Previous page` / `Page N` / `Next page`, with the first/last stepper disabled.",
    )],
    motion: &[Bilingual::new(
        "标记位置与尺寸走 `motion.spring.morph` 共享布局滑行；窗口换页时标记跟随新槽位移动。减弱动画下标记直接就位。",
        "The mark glides with `motion.spring.morph` shared layout and follows the new slot when the window shifts; it snaps under reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "`flex_wrap` 允许窄容器换行，页码按钮固定 28px（`control-height-sm`）。",
        "`flex_wrap` lets the row wrap in narrow containers; page buttons stay 28px (`control-height-sm`).",
    )],
    performance: &[Bilingual::new(
        "仅在标记未测量或滑行未收敛时请求动画帧；静止后不产生额外绘制。",
        "Frames are requested only until the mark is measured and settles; no extra painting at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/pagination/pagination.tsx`；本地设计：省略窗口换页时页码的皮带式滑入滑出（仅标记滑行），箭头 0.96 按压缩放改为标准悬停/按压表面反馈。",
        "Upstream: `Arc源码/arc-library/registry/components/pagination/pagination.tsx`; local design: the belt-style page-number slide is omitted (only the mark glides) and the 0.96 stepper press-scale becomes the standard surface response.",
    )],
};

pub struct PaginationStory {
    page: usize,
    page_count: usize,
}

impl PaginationStory {
    pub fn new() -> Self {
        Self {
            page: 4,
            page_count: 10,
        }
    }
}

impl Render for PaginationStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let page = self.page;
        let page_count = self.page_count;

        let preview = div()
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
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("10 页窗口跟随", "10 pages, window follows")),
                    )
                    .child(
                        Pagination::new("story-pagination", page, page_count).on_page_change(
                            cx.listener(|this, next: &usize, _, cx| {
                                this.page = *next;
                                cx.notify();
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
                            .child(locale.text("不足 5 页", "Fewer than five pages")),
                    )
                    .child(
                        Pagination::new("story-pagination-short", page.min(3), 3).on_page_change(
                            cx.listener(|this, next: &usize, _, cx| {
                                this.page = *next;
                                cx.notify();
                            }),
                        ),
                    ),
            );
        let controls = div()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(format!(
                                "{} {} / {}",
                                locale.text("当前页", "Page"),
                                page,
                                page_count
                            )),
                    )
                    .child(
                        Button::new("story-pagination-reset")
                            .label(locale.text("回到第 1 页", "Reset to page 1"))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("story-pagination-last")
                            .label(locale.text("跳到末页", "Jump to last"))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = this.page_count;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(220.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("空数据：不渲染", "Empty: renders nothing")),
                    )
                    .child(Pagination::new("story-pagination-empty", 1, 0)),
            );

        ComponentDocPage::new(&PAGINATION_DOC, preview).preview_controls(controls)
    }
}
