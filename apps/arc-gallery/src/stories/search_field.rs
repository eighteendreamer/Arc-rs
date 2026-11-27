//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `search-field`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{InputState, SearchField};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SEARCH_FIELD_DOC: ComponentDoc = ComponentDoc {
    id: "search-field",
    stage: "P2",
    registry_id: "search-field",
    name: Bilingual::new("搜索框 Search field", "Search field"),
    description: Bilingual::new(
        "前置放大镜随输入或聚焦自动唤醒高对比度，右侧预留 `24×24px` 清空槽位，清空按钮沿 `snappy` 弹簧入场并在清空后自动将焦点归还输入框。",
        "Search input where the leading magnifier wakes up on focus or input, and a reserved 24×24px slot animates the clear button without layout jitter.",
    ),
    preview_code: r#"let query = cx.new(|cx| {
    InputState::new(window, cx).placeholder("搜索组件或令牌...")
});

SearchField::new("docs-search", "搜索组件", &query)
    .clear_label("清空搜索")
    .on_clear(|_, _, _| { /* reset filter */ })"#,
    when_to_use: &[Bilingual::new(
        "列表筛选、文档检索、命令面板或侧边栏快速搜索等需要一键清空的场景。",
        "Filtering lists, searching docs, or quick-find inputs that benefit from a one-click clear button.",
    )],
    when_not_to_use: &[Bilingual::new(
        "表单提交类普通文本或需要错误校验提示行的字段——应使用 Input。",
        "Form fields requiring inline validation errors — use Input.",
    )],
    usage_intro: Bilingual::new(
        "持有 `Entity<InputState>` 传入 `SearchField::new(id, label, &state)`，通过读取 `state.read(cx).value()` 实时过滤列表。",
        "Pass an `Entity<InputState>` to `SearchField::new` and read `state.read(cx).value()` to filter your items live.",
    ),
    usage_code: r#"use arc_ui::{InputState, SearchField};

let query = cx.new(|cx| InputState::new(window, cx).placeholder("Search..."));
SearchField::new("search", "搜索", &query)"#,
    api_props: &[
        ApiPropDoc {
            name: "SearchField::new(id, label, &state)",
            ty: "ElementId, SharedString, &Entity<InputState>",
            default: "必填",
            description: Bilingual::new(
                "元素 ID、标签与 `InputState` 状态实体。",
                "Element ID, visible label, and underlying `InputState`.",
            ),
        },
        ApiPropDoc {
            name: ".clear_label(text)",
            ty: "SharedString",
            default: "\"Clear search\"",
            description: Bilingual::new(
                "清空按钮的无障碍标签。",
                "Accessible label for the clear button.",
            ),
        },
        ApiPropDoc {
            name: ".on_clear(fn)",
            ty: "Fn(&(), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击清空按钮清空内容后的额外回调。",
                "Optional callback fired after clearing the input.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab -> Enter / Space",
        action: Bilingual::new(
            "激活清空按钮后立即清空文本并将键盘焦点交回输入框。",
            "Clears the query and returns keyboard focus to the text input.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "清空按钮采用 `gpui_kit::base::Button` 并暴露可本地化的 `clear_label`，清空后主动归还焦点避免焦点丢失。",
        "Clear button uses `gpui_kit::base::Button` with localized label and restores focus to the input on clear.",
    )],
    motion: &[Bilingual::new(
        "清空按钮在固定 `24×24px` 槽位内以 `scale 0.8 <-> 1.0`（`motion.spring.snappy`）与 `BlurFallback::subtle` 进出，绝不引起输入框宽度抖动。",
        "Clear button animates `scale 0.8 <-> 1.0` (`snappy`) inside a reserved `24×24px` slot so input width never shifts.",
    )],
    responsive: &[Bilingual::new(
        "自适应父容器全宽，左侧图标与右侧清空槽固定尺寸不随文本挤压。",
        "Full-width shell with fixed leading icon and trailing clear slot.",
    )],
    performance: &[Bilingual::new(
        "仅在输入从空切非空（或反向）时触发弹簧帧，持续打字期间零动画开销。",
        "Only animates on empty <-> non-empty transitions; zero animation frames while typing.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/search-field/search-field.tsx`；已通过点击清空与回调单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/search-field/search-field.tsx`; unit-tested for clear + callback.",
    )],
};

const SAMPLE_ITEMS: &[(&str, &str)] = &[
    ("Switch", "开关"),
    ("Tabs", "标签页"),
    ("Elastic slider", "弹性滑块"),
    ("Toast stack", "通知堆叠"),
    ("Radio cards", "单选卡片"),
    ("Password field", "密码输入框"),
    ("Search field", "搜索框"),
];

pub struct SearchFieldStory {
    query: Entity<InputState>,
}

impl SearchFieldStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入关键词筛选组件（如 slider / 开关）...")
                .default_value("field")
        });
        Self { query }
    }
}

impl Render for SearchFieldStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let q = self.query.read(cx).value().to_lowercase();
        let matched: Vec<_> = SAMPLE_ITEMS
            .iter()
            .filter(|(en, zh)| q.is_empty() || en.to_lowercase().contains(&q) || zh.contains(&q))
            .collect();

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
                div()
                    .max_w(px(380.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        SearchField::new(
                            "story-search-field",
                            locale.text("搜索组件", "Search components"),
                            &self.query,
                        )
                        .clear_label(locale.text("清空搜索", "Clear search")),
                    )
                    .child(div().flex().flex_wrap().gap(Spacing::S2).children(
                        matched.into_iter().map(|(en, zh)| {
                            div()
                                .px(Spacing::S3)
                                .py(Spacing::S1)
                                .rounded(Radii::PILL)
                                .bg(colors.surface_muted)
                                .border_1()
                                .border_color(colors.border)
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_secondary)
                                .child(locale.text(zh, en))
                        }),
                    )),
            );

        ComponentDocPage::new(&SEARCH_FIELD_DOC, preview)
    }
}
