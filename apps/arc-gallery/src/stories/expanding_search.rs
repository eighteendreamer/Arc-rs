//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `expanding-search`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{ExpandingSearch, ExpandingSearchItem};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SEARCH_DOC: ComponentDoc = ComponentDoc {
    id: "expanding-search",
    stage: "P4",
    registry_id: "expanding-search",
    name: Bilingual::new("展开式搜索 Expanding search", "Expanding search"),
    description: Bilingual::new(
        "平时收成图标按钮的搜索：点击后按钮沿 `spring.morph` 变形为 `360px` 搜索框（展开带一点过冲、收起无过冲落位，圆形永不缩破自身），圆角随宽度同步从圆形过渡到控件圆角；结果按「标题前缀 > 词边界 > 子串 > 关键词/元数据」排序并按首次出现顺序分组，`max_results` 封顶；空查询显示建议列表，无匹配显示空态；面板沿 `spring.smooth` 从字段下方展开；Escape、选择结果或清空查询都会折回图标。",
        "A search that waits as an icon button until needed: clicking morphs the button into a `360px` field on `spring.morph` (a hint of overshoot opening, a settle without one closing, so the circle never dips below itself), with the corner radius riding the same spring from circle to control radius; results rank title-prefix > word-boundary > substring > keyword/meta, grouped in first-appearance order and capped at `max_results`; an empty query shows the suggestions list and no matches reveal the empty state; the panel unfolds beneath the field on `spring.smooth`; Escape, choosing a result, or clearing the query folds back into the icon.",
    ),
    preview_code: r#"ExpandingSearch::new("header-search", "Search projects and docs")
    .items(items.iter().cloned())
    .suggestions(recent.iter().cloned())
    .suggestions_label("Recent")
    .max_results(6)
    .expanded_width(360.0)
    .on_select(cx.listener(|this, item: &ExpandingSearchItem, _, cx| {
        this.selected = Some(item.id.clone());
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "页头、工具栏等空间紧张的位置——完整搜索框会挤压布局时。",
            "Headers and toolbars where a full field would crowd the layout.",
        ),
        Bilingual::new(
            "结果可分组展示且需要键盘遍历时。",
            "When results group nicely and keyboard traversal matters.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "搜索是页面的主要任务时——用常驻的完整搜索框。",
        "When search is the page's primary task — use a persistent full field.",
    )],
    usage_intro: Bilingual::new(
        "通过 `ExpandingSearch::new(id, label)` 创建；`.items([...])` 提供候选，`.on_select` 回传被选中的 `&ExpandingSearchItem`。",
        "Build with `ExpandingSearch::new(id, label)`; `.items([...])` feeds the candidates and `.on_select` emits the chosen `&ExpandingSearchItem`.",
    ),
    usage_code: r#"use arc_ui::{ExpandingSearch, ExpandingSearchItem};

ExpandingSearch::new("cmd-search", "Search commands")
    .items(commands.iter().cloned())
    .max_results(8)
    .placeholder("Type a command…")
    .empty_hint("No command matches")"#,
    api_props: &[
        ApiPropDoc {
            name: "items",
            ty: "Vec<ExpandingSearchItem>",
            default: "[]",
            description: Bilingual::new(
                "候选条目（title / meta / group / keywords）。",
                "The candidate entries (title / meta / group / keywords).",
            ),
        },
        ApiPropDoc {
            name: "suggestions / suggestions_label",
            ty: "Vec<ExpandingSearchItem> / SharedString",
            default: "[] / \"Recent\"",
            description: Bilingual::new(
                "空查询时显示的建议列表与分组标题。",
                "The suggestions shown before typing and their group heading.",
            ),
        },
        ApiPropDoc {
            name: "expanded_width / max_results",
            ty: "Pixels / usize",
            default: "360px / 6",
            description: Bilingual::new(
                "字段展开的最大宽度（不超过容器）与结果数量上限。",
                "The widest the field grows (never past its container) and the result cap.",
            ),
        },
        ApiPropDoc {
            name: "placeholder / empty_hint",
            ty: "Option<SharedString> / SharedString",
            default: "label / \"Try a shorter word…\"",
            description: Bilingual::new(
                "查询占位与空态提示语。",
                "The query placeholder and the empty-state hint.",
            ),
        },
        ApiPropDoc {
            name: "on_select / on_expanded_change",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "选择结果与展开状态变化回调。",
                "Result-selection and expanded-state-change callbacks.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new("循环移动结果高亮。", "Wraps the result highlight."),
        },
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new("选择高亮结果。", "Chooses the highlighted result."),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "清空查询并折回图标。",
                "Clears the query and folds back into the icon.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "外壳声明 `Role::Search`，面板声明 `Role::ListBox`，每个结果声明 `Role::ListBoxOption` 与 `aria_selected`。",
            "The shell exposes `Role::Search`, the panel `Role::ListBox`, and each result `Role::ListBoxOption` with `aria_selected`.",
        ),
        Bilingual::new(
            "减弱动画模式下变形与展开高度瞬移，仅保留透明度过渡。",
            "Under reduced motion, the morph and unfold height jump and keep opacity transitions only.",
        ),
    ],
    motion: &[Bilingual::new(
        "外壳沿 `spring.morph`（visual 0.42s）在 `44px` 圆形与展开宽度之间变形，圆角随宽度比例插值；面板高度沿 `spring.smooth` 展开到内容高度。",
        "The shell morphs between the `44px` circle and the expanded width on `spring.morph` (visual 0.42s) with the radius interpolated by width; the panel height unfolds to its content on `spring.smooth`.",
    )],
    responsive: &[Bilingual::new(
        "字段展开宽度取 `expanded_width` 与容器宽度的较小值；面板宽度跟随外壳。",
        "The field grows to `expanded_width` or its container, whichever is smaller; the panel width follows the shell.",
    )],
    performance: &[Bilingual::new(
        "排序为 O(n) 评分 + 稳定排序；面板走 deferred 浮层（priority 25），关闭即卸载。",
        "Ranking is an O(n) scoring pass + stable sort; the panel renders through a deferred overlay (priority 25) and unloads when closed.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/expanding-search/expanding-search.tsx`；已知差异见 `crates/arc-ui/src/inputs/expanding_search.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/expanding-search/expanding-search.tsx`; known deviations in the `crates/arc-ui/src/inputs/expanding_search.rs` header.",
    )],
};

pub struct ExpandingSearchStory {
    selected: Option<SharedString>,
}

impl ExpandingSearchStory {
    pub fn new() -> Self {
        Self { selected: None }
    }
}

impl Render for ExpandingSearchStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let selected = self.selected.clone();

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).child(
            div().w(px(480.0)).child(
                ExpandingSearch::new(
                    "story-expanding-search",
                    locale.text("搜索项目与文档", "Search projects and docs"),
                )
                .items([
                    ExpandingSearchItem::new("proj", "Projects")
                        .meta(locale.text("工作区", "Workspace"))
                        .group(locale.text("工作区", "Workspace")),
                    ExpandingSearchItem::new("docs", "Documentation")
                        .meta(locale.text("维基", "Wiki"))
                        .group(locale.text("工作区", "Workspace")),
                    ExpandingSearchItem::new("settings", "Settings")
                        .meta(locale.text("应用", "App"))
                        .group(locale.text("应用", "App")),
                ])
                .suggestions([ExpandingSearchItem::new(
                    "recent",
                    locale.text("最近：部署流水线", "Recent: Deploy pipeline"),
                )])
                .suggestions_label(locale.text("最近", "Recent"))
                .max_results(6)
                .on_select(cx.listener(
                    |this, item: &ExpandingSearchItem, _, cx| {
                        this.selected = Some(item.id.clone());
                        cx.notify();
                    },
                )),
            ),
        );

        let _ = selected;
        ComponentDocPage::new(&SEARCH_DOC, preview).into_any_element()
    }
}
