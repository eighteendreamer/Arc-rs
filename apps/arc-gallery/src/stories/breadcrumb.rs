//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `breadcrumb`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Breadcrumb, BreadcrumbItem, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const BREADCRUMB_DOC: ComponentDoc = ComponentDoc {
    id: "breadcrumb",
    stage: "P2",
    registry_id: "breadcrumb",
    name: Bilingual::new("面包屑 Breadcrumb", "Breadcrumb"),
    description: Bilingual::new(
        "层级路径导航：当前页以强调色加粗标出，之前的路径可点击返回；后续新增的层级会从左侧滑入，首次渲染的层级保持静止。",
        "Hierarchical location path: the current page is accent-weighted, earlier crumbs navigate back, and crumbs added later slide in from the left while initial ones stay still.",
    ),
    preview_code: r#"Breadcrumb::new("path")
    .items(self.path.iter().map(|l| BreadcrumbItem::new(l.clone())))
    .on_navigate(cx.listener(|this, _, _, cx| {
        // 通过 on_navigate 的索引截断路径
    }))"#,
    when_to_use: &[Bilingual::new(
        "深层级页面中帮助用户理解当前位置并快速回到上层。",
        "Deep hierarchies where users need orientation and quick return to ancestors.",
    )],
    when_not_to_use: &[Bilingual::new(
        "同级内容切换——应使用 Tabs 或 Segmented control。",
        "Switching between siblings — use Tabs or Segmented control.",
    )],
    usage_intro: Bilingual::new(
        "按顺序传入 `BreadcrumbItem`，最后一项即当前页；用 `.on_navigate(fn)` 接收被点击层级的索引。",
        "Pass `BreadcrumbItem`s in order — the last is the current page; `.on_navigate(fn)` receives the clicked crumb index.",
    ),
    usage_code: r#"use arc_ui::{Breadcrumb, BreadcrumbItem};

Breadcrumb::new("crumbs")
    .items([BreadcrumbItem::new("首页"), BreadcrumbItem::new("项目")])
    .on_navigate(|index, _, _| println!("go {index}"))"#,
    api_props: &[
        ApiPropDoc {
            name: ".items(iter)",
            ty: "Vec<BreadcrumbItem>",
            default: "[]",
            description: Bilingual::new(
                "路径层级，最后一项为当前页。",
                "Path crumbs; the last is the current page.",
            ),
        },
        ApiPropDoc {
            name: ".on_navigate(fn)",
            ty: "Fn(usize, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击非当前层级时回调，参数为层级索引。",
                "Called with the crumb index when a non-current crumb is chosen.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab -> Enter / Space",
        action: Bilingual::new(
            "聚焦某个层级按钮后按 Enter/Space 跳转。",
            "Focus a crumb button and press Enter/Space to navigate.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "可点击层级是 `Role::Button` 并以文字命名，当前页为非交互文本；分隔符为纯装饰。",
        "Navigable crumbs are text-named `Role::Button`s; the current page is non-interactive text; separators are decorative.",
    )],
    motion: &[Bilingual::new(
        "新增层级以 `duration.standard` / `ease.enter` 从 `-8px` 滑入并淡入；首次渲染与减弱动画模式下无动效。",
        "Added crumbs slide in from `-8px` and fade over `duration.standard` / `ease.enter`; none on first render or under reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "自动换行（`flex_wrap`），行间距 2px，层级间距 6px。",
        "Wraps automatically with a 2px row gap and 6px crumb gap.",
    )],
    performance: &[Bilingual::new(
        "仅为新加入的层级请求动画帧。",
        "Animation frames are requested only for newly added crumbs.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/breadcrumb/breadcrumb.tsx`；本地设计：省略层级退出动画与剩余层级的 `layout=position` 弹簧重排，已在组件头部注明。",
        "Upstream: `Arc源码/arc-library/registry/components/breadcrumb/breadcrumb.tsx`; local design: crumb exit and `layout=position` spring reflow are omitted (noted in source).",
    )],
};

const FULL_PATH: &[(&str, &str)] = &[
    ("首页", "Home"),
    ("项目", "Projects"),
    ("Arc-rs", "Arc-rs"),
    ("组件", "Components"),
    ("面包屑", "Breadcrumb"),
];

pub struct BreadcrumbStory {
    depth: usize,
}

impl BreadcrumbStory {
    pub fn new() -> Self {
        Self { depth: 3 }
    }
}

impl Render for BreadcrumbStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let items: Vec<BreadcrumbItem> = FULL_PATH
            .iter()
            .take(self.depth)
            .map(|(zh, en)| BreadcrumbItem::new(locale.text(zh, en)))
            .collect();
        let entity = cx.entity();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                Breadcrumb::new("story-breadcrumb")
                    .items(items)
                    .on_navigate(move |index, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.depth = index + 1;
                            cx.notify();
                        });
                    }),
            )
            .child(
                div().flex().gap(Spacing::S2).child(
                    Button::new("story-breadcrumb-deeper")
                        .label(locale.text("进入下一层", "Go deeper"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .disabled(self.depth >= FULL_PATH.len())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.depth = (this.depth + 1).min(FULL_PATH.len());
                            cx.notify();
                        })),
                ),
            );

        ComponentDocPage::new(&BREADCRUMB_DOC, preview)
    }
}
