//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `sortable-data-table`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, DataCellValue, DataColumn, DataTableRow,
    SortState, SortableDataTable,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SORTABLE_DATA_TABLE_DOC: ComponentDoc = ComponentDoc {
    id: "sortable-data-table",
    stage: "P6",
    registry_id: "sortable-data-table",
    name: Bilingual::new("可排序数据表 Sortable data table", "Sortable data table"),
    description: Bilingual::new(
        "面向运维指标、订单明细与接口监控的平铺可排序数据表。支持按数值与不区分大小写文本的稳定排序，空值（`DataCellValue::Empty`）无论升序还是降序始终固定沉底；排序激活列带有柔和强调底色与 `0° ↔ 180°` 弹簧旋转排序箭头；可选多选列支持表头全选/半选、按住 `Shift` 的范围连选、`Escape` 一键清空，以及底部计数的方向性升降替换。",
        "A flat sortable data table with stable numeric and case-insensitive sorting where empty values always stay pinned at the bottom in both ascending and descending orders. Features subtle sorted-column highlight tint, spring-rotating `0° ↔ 180°` sort arrows, tri-state header checkbox, `Shift`-click range selection, `Escape` clear, and animated footer count swaps.",
    ),
    preview_code: r#"SortableDataTable::new("services-table", columns, rows)
    .default_sort(SortState::desc("p95"))
    .selectable(true)
    .item_name("service", "services")"#,
    when_to_use: &[
        Bilingual::new(
            "展示同构记录列表，并需要按多个数值或文本列快速排序、批量勾选操作的管理台界面。",
            "Homogeneous tabular datasets requiring multi-column sorting and bulk row selection.",
        ),
        Bilingual::new(
            "数据存在缺失值（如未上线或待测指标），希望空值不干扰升/降序头部排行的分析表格。",
            "Datasets containing missing values that should remain tucked at the bottom rather than polluting top ranks.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "行之间存在父子层级关系时请使用 `TreeTable`；需要用户手动拖拽改变固定顺序时请使用 `ReorderableList`。",
        "Use `TreeTable` for nested parent-child hierarchies, or `ReorderableList` for manual drag ordering.",
    )],
    usage_intro: Bilingual::new(
        "使用 `DataColumn::new(key, label).numeric(true)` 定义列，使用 `DataTableRow::new(key).cell(...)` 填充行；`DataCellValue::FormattedNumber` 可同时指定排序数值与格式化显示字符串。",
        "Declare columns via `DataColumn::new` and rows via `DataTableRow::new`; use `DataCellValue::FormattedNumber` to sort by raw number while displaying formatted units.",
    ),
    usage_code: r#"use arc_ui::{DataCellValue, DataColumn, DataTableRow, SortState, SortableDataTable};

let columns = vec![
    DataColumn::new("name", "Endpoint"),
    DataColumn::new("p95", "P95 Latency").numeric(true).width(120.0),
    DataColumn::new("uptime", "Uptime").numeric(true).width(104.0),
];

let rows = vec![
    DataTableRow::new("auth")
        .cell("name", "/v1/auth/token")
        .cell("p95", DataCellValue::FormattedNumber { value: 42.0, display: "42 ms".into() })
        .cell("uptime", DataCellValue::FormattedNumber { value: 99.98, display: "99.98%".into() }),
    DataTableRow::new("billing")
        .cell("name", "/v1/billing/sync")
        .cell("p95", DataCellValue::Empty)
        .cell("uptime", DataCellValue::Empty),
];

SortableDataTable::new("api-table", columns, rows)
    .default_sort(SortState::asc("p95"))
    .selectable(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "columns / rows",
            ty: "Vec<DataColumn> / Vec<DataTableRow>",
            default: "required",
            description: Bilingual::new(
                "列配置与平铺行数据；支持 `Text`、`Number`、`FormattedNumber` 与 `Empty` 四种单元格值。",
                "Column definitions and rows supporting `Text`, `Number`, `FormattedNumber`, and `Empty` values.",
            ),
        },
        ApiPropDoc {
            name: "default_sort / on_sort_change",
            ty: "Option<SortState> / Callback",
            default: "None",
            description: Bilingual::new(
                "初始排序状态及列头点击切换排序时的回调。",
                "Initial sort state and callback fired when column headers toggle sort order.",
            ),
        },
        ApiPropDoc {
            name: "selectable / selected / default_selected / on_selection_change",
            ty: "bool / Vec<SharedString> / Callback",
            default: "false / [] / None",
            description: Bilingual::new(
                "启用多选复选框列，支持点击行选、`Shift` 范围选、表头全选/清空以及受控外部状态。",
                "Enables multi-selection with row click, `Shift` range selection, header select-all, and controlled state.",
            ),
        },
        ApiPropDoc {
            name: "item_name / empty_message",
            ty: "(SharedString, SharedString) / SharedString",
            default: "(\"row\", \"rows\")",
            description: Bilingual::new(
                "底部汇总条使用的单复数名词与空数据提示文案。",
                "Singular/plural nouns used in the footer summary and the empty-table fallback copy.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Shift + Click",
            action: Bilingual::new(
                "在锚点行与目标行之间执行连续范围多选。",
                "Selects a contiguous range of rows between the anchor and clicked row.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "聚焦表格时快速清空所有已选行。",
                "Clears all selected rows when the table is focused.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "使用语义化表头按钮与三态复选框；数值列统一右对齐并采用等宽数字排版，便于纵向扫描。",
            "Uses interactive header sort buttons, tri-state header selection, and right-aligned numeric columns for easy scanning.",
        ),
        Bilingual::new(
            "遵循 `prefers-reduced-motion` 全局设置，禁用箭头旋转与页脚计数位移动画。",
            "Respects `prefers-reduced-motion` for sort arrows and footer counter swaps.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "点击已排序列头时，矢量箭头通过 `SpringSpec::SNAPPY` 在 `0°` 与 `180°` 之间连续旋转翻转。",
            "Clicking an active sort column rotates the vector arrow between `0°` and `180°` on `SpringSpec::SNAPPY`.",
        ),
        Bilingual::new(
            "底部统计行在已选数增减时按数值方向做 `6px` 垂直滑入替换。",
            "The footer count slides vertically by `6px` in the direction of the count delta.",
        ),
    ],
    responsive: &[Bilingual::new(
        "主描述列自适应填充宽度，右侧数值列固定宽度并右对齐，适配不同宽度面板。",
        "Primary text columns stretch fluidly while numeric columns stay fixed-width and right-aligned.",
    )],
    performance: &[Bilingual::new(
        "排序函数 `sort_data_table_rows` 基于索引稳定排序，零额外克隆单元格内容，空值一次判断沉底。",
        "`sort_data_table_rows` performs an index-stabilized sort with constant-time empty-cell pinning.",
    )],
    ai_notes: &[Bilingual::new(
        "若表格与 `FilterToolbar` 组合，先在外部过滤 `rows` 再传入 `SortableDataTable`，排序状态会自动保持。",
        "When pairing with `FilterToolbar`, filter `rows` externally before passing them in—sort state stays preserved.",
    )],
};

fn sample_rows(include_empty_only: bool) -> Vec<DataTableRow> {
    if include_empty_only {
        return Vec::new();
    }
    vec![
        DataTableRow::new("gateway")
            .cell("service", "edge-gateway")
            .cell("region", "ap-east-1")
            .cell(
                "p95",
                DataCellValue::FormattedNumber {
                    value: 18.4,
                    display: "18.4 ms".into(),
                },
            )
            .cell(
                "rpm",
                DataCellValue::FormattedNumber {
                    value: 48200.0,
                    display: "48.2k".into(),
                },
            )
            .cell("status", "Healthy"),
        DataTableRow::new("auth")
            .cell("service", "identity-auth")
            .cell("region", "us-west-2")
            .cell(
                "p95",
                DataCellValue::FormattedNumber {
                    value: 42.0,
                    display: "42.0 ms".into(),
                },
            )
            .cell(
                "rpm",
                DataCellValue::FormattedNumber {
                    value: 19400.0,
                    display: "19.4k".into(),
                },
            )
            .cell("status", "Healthy"),
        DataTableRow::new("search")
            .cell("service", "vector-search")
            .cell("region", "eu-central-1")
            .cell(
                "p95",
                DataCellValue::FormattedNumber {
                    value: 114.6,
                    display: "114.6 ms".into(),
                },
            )
            .cell(
                "rpm",
                DataCellValue::FormattedNumber {
                    value: 9120.0,
                    display: "9.1k".into(),
                },
            )
            .cell("status", "Degraded"),
        DataTableRow::new("billing")
            .cell("service", "billing-ledger")
            .cell("region", "us-east-1")
            .cell(
                "p95",
                DataCellValue::FormattedNumber {
                    value: 63.2,
                    display: "63.2 ms".into(),
                },
            )
            .cell(
                "rpm",
                DataCellValue::FormattedNumber {
                    value: 3420.0,
                    display: "3.4k".into(),
                },
            )
            .cell("status", "Healthy"),
        DataTableRow::new("sandbox")
            .cell("service", "canary-worker")
            .cell("region", "ap-northeast-1")
            .cell("p95", DataCellValue::Empty)
            .cell("rpm", DataCellValue::Empty)
            .cell("status", "Warming"),
    ]
}

pub struct SortableDataTableStory {
    selected: Vec<SharedString>,
    show_empty: bool,
    last_sort_label: SharedString,
}

impl SortableDataTableStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            selected: vec![SharedString::from("gateway")],
            show_empty: false,
            last_sort_label: SharedString::from("p95 ↓"),
        }
    }
}

impl Render for SortableDataTableStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let columns = vec![
            DataColumn::new("service", if is_zh { "服务名" } else { "Service" }),
            DataColumn::new("region", if is_zh { "区域" } else { "Region" }).width(124.0),
            DataColumn::new("p95", if is_zh { "P95 延迟" } else { "P95 Latency" })
                .numeric(true)
                .width(114.0),
            DataColumn::new("rpm", if is_zh { "请求/分" } else { "Req / min" })
                .numeric(true)
                .width(104.0),
            DataColumn::new("status", if is_zh { "状态" } else { "Status" })
                .sortable(false)
                .width(92.0),
        ];

        let e_sel = cx.entity().clone();
        let e_sort = cx.entity().clone();
        let e_clear = cx.entity().clone();
        let e_toggle_empty = cx.entity().clone();

        let table = SortableDataTable::new(
            "sortable-data-table-preview",
            columns,
            sample_rows(self.show_empty),
        )
        .caption(if is_zh {
            "微服务性能监控表"
        } else {
            "Service latency metrics"
        })
        .default_sort(SortState::desc("p95"))
        .selectable(true)
        .selected(self.selected.clone())
        .item_name(
            if is_zh { "项服务" } else { "service" },
            if is_zh { "项服务" } else { "services" },
        )
        .empty_message(if is_zh {
            "当前没有匹配的服务指标"
        } else {
            "No service metrics match the current filter"
        })
        .on_selection_change(move |keys, _, cx| {
            let next = keys.clone();
            e_sel.update(cx, |this, cx| {
                this.selected = next;
                cx.notify();
            });
        })
        .on_sort_change(move |sort, _, cx| {
            let arrow = match sort.direction {
                arc_ui::SortDirection::Asc => "↑",
                arc_ui::SortDirection::Desc => "↓",
            };
            let label = SharedString::from(format!("{} {arrow}", sort.key));
            e_sort.update(cx, |this, cx| {
                this.last_sort_label = label;
                cx.notify();
            });
        });

        let preview = div()
            .w_full()
            .max_w(px(740.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("sdt-clear-sel")
                                    .label(if is_zh {
                                        "清空勾选"
                                    } else {
                                        "Clear selection"
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_clear.update(cx, |this, cx| {
                                            this.selected.clear();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("sdt-toggle-empty")
                                    .label(if self.show_empty {
                                        if is_zh {
                                            "恢复数据"
                                        } else {
                                            "Restore rows"
                                        }
                                    } else if is_zh {
                                        "预览空态"
                                    } else {
                                        "Preview empty"
                                    })
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_toggle_empty.update(cx, |this, cx| {
                                            this.show_empty = !this.show_empty;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        Badge::new(
                            "sdt-sort-badge",
                            format!(
                                "{}{} · {}{}",
                                if is_zh { "排序：" } else { "Sort: " },
                                self.last_sort_label,
                                if is_zh { "已选 " } else { "Selected " },
                                self.selected.len()
                            ),
                        )
                        .tone(BadgeTone::Info),
                    ),
            )
            .child(table);

        ComponentDocPage::new(&SORTABLE_DATA_TABLE_DOC, preview)
    }
}
