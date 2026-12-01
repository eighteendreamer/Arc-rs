//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `filter-toolbar`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, FilterChip, FilterField, FilterOption,
    FilterToolbar, upsert_filter_chip,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const FILTER_TOOLBAR_DOC: ComponentDoc = ComponentDoc {
    id: "filter-toolbar",
    stage: "P6",
    registry_id: "filter-toolbar",
    name: Bilingual::new("筛选工具栏 Filter toolbar", "Filter toolbar"),
    description: Bilingual::new(
        "面向表格、工单列表与资产库的活动筛选条件条。左侧展示已生效的圆角筛选胶囊（含单个删除 `×`），紧邻 `Add filter` 两步级联菜单（先选字段 `Field`，再选值 `Value`，已激活值显示对勾并按字段 ID 原地替换旧条件），以及一键 `Clear all` 与右侧可插拔的统计/视图槽位（`trailing`）。",
        "An active-filter chip bar paired with a two-step floating `Add filter` menu (`Field -> Value`). Existing field filters are replaced in place via `upsert_filter_chip`, active options display checkmarks, and a trailing slot hosts live result counts or view toggles.",
    ),
    preview_code: r#"FilterToolbar::new("issues-filters", filters)
    .fields(fields)
    .on_add(move |chip, _, _, cx| { /* upsert_filter_chip */ })
    .on_remove(move |id, _, cx| { /* remove chip */ })
    .on_clear_all(move |_, cx| { /* clear all */ })"#,
    when_to_use: &[
        Bilingual::new(
            "多维度结构化筛选（如状态、优先级、负责人、环境），需要清晰展示当前生效条件并随时逐项删改。",
            "Multi-facet structured filtering (status, priority, assignee, environment) where active conditions must remain visible and removable.",
        ),
        Bilingual::new(
            "希望减少常驻表单控件占用，将多个下拉筛选收拢为一个渐进式 `Add filter` 两步菜单。",
            "Replacing rows of permanent dropdowns with a compact progressive `Add filter` two-step menu.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "仅有单一维度的 2–4 个固定选项时，请直接使用 `ChipGroup` 或 `SegmentedControl`。",
        "Use `ChipGroup` or `SegmentedControl` when filtering along a single fixed dimension with 2–4 choices.",
    )],
    usage_intro: Bilingual::new(
        "维护 `Vec<FilterChip>` 状态，并在 `on_add` 回调中调用 `upsert_filter_chip(&filters, chip)` 实现同字段条件的原地替换；在 `trailing` 中可插入实时命中条数或排序按钮。",
        "Hold a `Vec<FilterChip>` in state, call `upsert_filter_chip` in `on_add` to replace matching field chips in place, and optionally populate `.trailing(...)` with live counts.",
    ),
    usage_code: r#"use arc_ui::{FilterChip, FilterField, FilterOption, FilterToolbar, upsert_filter_chip};

let fields = vec![
    FilterField::new("status", "Status", [
        FilterOption::new("open").label("Open").hint("14"),
        FilterOption::new("review").label("In review").hint("5"),
    ]),
    FilterField::new("priority", "Priority", ["High", "Medium", "Low"]),
];

FilterToolbar::new("issue-bar", active_filters)
    .fields(fields)
    .on_add(|chip, _field, _, cx| {
        let next = upsert_filter_chip(&current, chip.clone());
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "filters",
            ty: "Vec<FilterChip>",
            default: "required",
            description: Bilingual::new(
                "当前生效的筛选胶囊列表，每项包含 `id`、`label` 与可选 `value`。",
                "Currently applied filter chips with `id`, `label`, and optional `value`.",
            ),
        },
        ApiPropDoc {
            name: "fields",
            ty: "Vec<FilterField>",
            default: "[]",
            description: Bilingual::new(
                "两步浮层菜单可添加的筛选字段及其候选值（`FilterOption` 支持 `.label()` 与 `.hint()` 计数）。",
                "Filterable fields and options exposed in the two-step floating menu.",
            ),
        },
        ApiPropDoc {
            name: "on_add / on_remove / on_clear_all",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "分别在选中某字段值、点击胶囊关闭按钮、以及点击 `Clear all` 时触发。",
                "Fired when choosing a field value, removing one chip, or clearing all filters.",
            ),
        },
        ApiPropDoc {
            name: "trailing / add_label / clear_label",
            ty: "Builder / SharedString",
            default: "None / \"Add filter\" / \"Clear all\"",
            description: Bilingual::new(
                "右侧扩展内容构建器与按钮文案自定义，便于中英双语适配。",
                "Trailing slot builder and customizable button labels.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在两步浮层菜单的字段列表或值列表中循环移动高亮项。",
                "Moves the active highlight through fields or option values.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / ArrowRight",
            action: Bilingual::new(
                "在第一步进入该字段的值列表；在第二步应用当前高亮选项并关闭菜单。",
                "Advances from a field to its values, or applies the highlighted value.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowLeft / Escape",
            action: Bilingual::new(
                "在第二步按 `ArrowLeft`/`Backspace` 返回字段选择；按 `Escape` 返回或关闭浮层。",
                "`ArrowLeft`/`Backspace` steps back to fields; `Escape` steps back or dismisses the menu.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "外层使用 `Role::Toolbar`，浮层使用 `deferred` 顶层渲染并支持完整键盘闭环。",
            "Uses `Role::Toolbar` and renders the floating two-step menu in a `deferred` layer with complete keyboard operation.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 后直接切换浮层显隐与步骤页面。",
            "Honors `prefers-reduced-motion` for menu entrance and step transitions.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "浮层通过 `ArcPresence`（入场 `180ms` / 退场 `140ms`）沿 `CubicBezier::OUT_QUART` 轻柔浮起并淡入。",
            "The floating menu enters over `180ms` and exits over `140ms` via `ArcPresence` with a subtle vertical lift.",
        ),
        Bilingual::new(
            "在 `Field` 与 `Value` 两步之间切换时，面板内容做 `8px` 水平轻滑切换。",
            "Switching between `Field` and `Value` steps glides content horizontally by `8px`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "胶囊区支持自动折行（`flex_wrap`），窄宽度下 `Add filter` 与 `Clear all` 自然折行且不挤压右侧统计槽。",
        "The chip strip wraps gracefully across narrow widths without clipping controls or the trailing summary.",
    )],
    performance: &[Bilingual::new(
        "浮层仅在打开或退场动画期间挂载（`presence.should_render()`），关闭态零额外节点开销。",
        "The floating menu mounts only while open or exiting (`presence.should_render()`), keeping closed overhead zero.",
    )],
    ai_notes: &[Bilingual::new(
        "推荐直接复用导出的 `upsert_filter_chip` 纯函数维护筛选列表，确保同字段重选时稳定覆盖而不重复堆叠胶囊。",
        "Use the exported `upsert_filter_chip` helper so re-selecting a field updates its chip in place instead of duplicating.",
    )],
};

struct SampleIssue {
    id: &'static str,
    title_zh: &'static str,
    title_en: &'static str,
    status: &'static str,
    priority: &'static str,
    owner: &'static str,
}

const SAMPLE_ISSUES: &[SampleIssue] = &[
    SampleIssue {
        id: "ARC-401",
        title_zh: "完善 TreeTable 三态勾选键盘交互",
        title_en: "Polish TreeTable tri-state keyboard flow",
        status: "Open",
        priority: "High",
        owner: "Lin",
    },
    SampleIssue {
        id: "ARC-402",
        title_zh: "补充 SortableDataTable 空值沉底回归测试",
        title_en: "Add SortableDataTable empty-last regression test",
        status: "In review",
        priority: "Medium",
        owner: "Maya",
    },
    SampleIssue {
        id: "ARC-403",
        title_zh: "优化 FilterToolbar 两步浮层暗色对比度",
        title_en: "Tune FilterToolbar dark-mode menu contrast",
        status: "Open",
        priority: "Low",
        owner: "Ken",
    },
    SampleIssue {
        id: "ARC-404",
        title_zh: "为 ReorderableList 增加跨行拖拽自动滚屏",
        title_en: "Add edge auto-scroll for ReorderableList drag",
        status: "Done",
        priority: "High",
        owner: "Lin",
    },
    SampleIssue {
        id: "ARC-405",
        title_zh: "统一 P6 图表色板与 Oklab 混色比例",
        title_en: "Unify P6 chart palette and Oklab mix ratios",
        status: "In review",
        priority: "High",
        owner: "Maya",
    },
];

pub struct FilterToolbarStory {
    filters: Vec<FilterChip>,
}

impl FilterToolbarStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            filters: vec![
                FilterChip::new("status", "Status").value("Open"),
                FilterChip::new("priority", "Priority").value("High"),
            ],
        }
    }

    fn matches(&self, issue: &SampleIssue) -> bool {
        self.filters.iter().all(|chip| {
            let Some(val) = chip.value.as_ref() else {
                return true;
            };
            match chip.id.as_ref() {
                "status" => issue.status == val.as_ref(),
                "priority" => issue.priority == val.as_ref(),
                "owner" => issue.owner == val.as_ref(),
                _ => true,
            }
        })
    }
}

impl Render for FilterToolbarStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let fields = vec![
            FilterField::new(
                "status",
                if is_zh { "状态" } else { "Status" },
                [
                    FilterOption::new("Open").hint("2"),
                    FilterOption::new("In review").hint("2"),
                    FilterOption::new("Done").hint("1"),
                ],
            ),
            FilterField::new(
                "priority",
                if is_zh { "优先级" } else { "Priority" },
                [
                    FilterOption::new("High").hint("3"),
                    FilterOption::new("Medium").hint("1"),
                    FilterOption::new("Low").hint("1"),
                ],
            ),
            FilterField::new(
                "owner",
                if is_zh { "负责人" } else { "Owner" },
                [
                    FilterOption::new("Lin").hint("2"),
                    FilterOption::new("Maya").hint("2"),
                    FilterOption::new("Ken").hint("1"),
                ],
            ),
        ];

        let matched: Vec<&SampleIssue> = SAMPLE_ISSUES
            .iter()
            .filter(|issue| self.matches(issue))
            .collect();
        let matched_count = matched.len();

        let e_add = cx.entity().clone();
        let e_rm = cx.entity().clone();
        let e_clear = cx.entity().clone();
        let e_reset = cx.entity().clone();

        let toolbar = FilterToolbar::new("filter-toolbar-preview", self.filters.clone())
            .label(if is_zh {
                "工单筛选"
            } else {
                "Issue filters"
            })
            .fields(fields)
            .add_label(if is_zh { "添加筛选" } else { "Add filter" })
            .clear_label(if is_zh { "清空全部" } else { "Clear all" })
            .trailing(move |_, _| {
                Badge::new(
                    "ft-matched-badge",
                    if is_zh {
                        format!("命中 {matched_count} / {} 条", SAMPLE_ISSUES.len())
                    } else {
                        format!("{matched_count} of {} issues", SAMPLE_ISSUES.len())
                    },
                )
                .tone(BadgeTone::Info)
                .into_any_element()
            })
            .on_add(move |chip, _, _, cx| {
                let next_chip = chip.clone();
                e_add.update(cx, |this, cx| {
                    this.filters = upsert_filter_chip(&this.filters, next_chip);
                    cx.notify();
                });
            })
            .on_remove(move |id, _, cx| {
                let target = id.clone();
                e_rm.update(cx, |this, cx| {
                    this.filters.retain(|c| c.id != target);
                    cx.notify();
                });
            })
            .on_clear_all(move |_, cx| {
                e_clear.update(cx, |this, cx| {
                    this.filters.clear();
                    cx.notify();
                });
            });

        let mut list = div()
            .w_full()
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .flex()
            .flex_col();

        if matched.is_empty() {
            list = list.child(
                div()
                    .px(Spacing::S4)
                    .py(Spacing::S6)
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_muted)
                    .child(if is_zh {
                        "当前筛选条件组合下没有匹配项，可点击上方「清空全部」或修改条件。"
                    } else {
                        "No issues match this combination. Clear or edit filters above."
                    }),
            );
        } else {
            for (idx, issue) in matched.iter().enumerate() {
                let mut row = div()
                    .px(Spacing::S4)
                    .py(Spacing::S3)
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S3);
                if idx > 0 {
                    row = row.border_t_1().border_color(colors.border);
                }
                row = row
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(issue.id),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_medium()
                                    .text_color(colors.foreground)
                                    .child(if is_zh {
                                        issue.title_zh
                                    } else {
                                        issue.title_en
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new(
                                    SharedString::from(format!("ft-st-{}", issue.id)),
                                    issue.status,
                                )
                                .tone(BadgeTone::Neutral),
                            )
                            .child(
                                Badge::new(
                                    SharedString::from(format!("ft-pr-{}", issue.id)),
                                    issue.priority,
                                )
                                .tone(
                                    if issue.priority == "High" {
                                        BadgeTone::Warning
                                    } else {
                                        BadgeTone::Info
                                    },
                                ),
                            ),
                    );
                list = list.child(row);
            }
        }

        let preview = div()
            .w_full()
            .max_w(px(720.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().flex_row().items_center().justify_end().child(
                    Button::new("ft-reset-presets")
                        .label(if is_zh {
                            "恢复默认筛选"
                        } else {
                            "Reset defaults"
                        })
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_reset.update(cx, |this, cx| {
                                this.filters = vec![
                                    FilterChip::new("status", "Status").value("Open"),
                                    FilterChip::new("priority", "Priority").value("High"),
                                ];
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(toolbar)
            .child(list);

        ComponentDocPage::new(&FILTER_TOOLBAR_DOC, preview)
    }
}
