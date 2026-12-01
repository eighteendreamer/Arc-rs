//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `tree-table`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Spacing};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, TreeTable, TreeTableAlign,
    TreeTableColumn, TreeTableRow, TreeTableSort, collect_tree_table_expandable_ids,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TREE_TABLE_DOC: ComponentDoc = ComponentDoc {
    id: "tree-table",
    stage: "P6",
    registry_id: "tree-table",
    name: Bilingual::new("树形表格 Tree table", "Tree table"),
    description: Bilingual::new(
        "面向文件清单、组织架构与预算明细的层级数据表格。每行固定 `44px` 高度，按深度每级缩进 `20px` 并绘制祖先垂直引导线；展开箭头以弹簧平滑旋转 `90°`，子行以 `35ms` 错层入场；列排序仅在各自父节点内部的兄弟行之间重排而绝不破坏树结构；可选三态勾选列自底向上实时汇总全选/半选状态，并完整支持 WAI-ARIA TreeGrid 键盘导航（含 `*` 展开全部同级）。",
        "A nested hierarchical data table (`44px` rows, `20px` indent per level, vertical ancestor guide rails) with rotating chevrons, `35ms`-staggered child reveals, sibling-only sorting that preserves hierarchy, tri-state checkbox selection with automatic ancestor normalization, and full WAI-ARIA treegrid keyboard navigation.",
    ),
    preview_code: r#"TreeTable::new("org-table", "Release bundle", columns, rows)
    .selectable(true)
    .default_expanded(["crates", "arc-ui"])
    .default_sort(TreeTableSort::descending("size"))"#,
    when_to_use: &[
        Bilingual::new(
            "每个树节点都需要对照多列结构化属性（如体积、负责人、构建耗时、状态）的场景。",
            "Hierarchies where every node carries multi-column structured metrics such as size, owner, latency, or status.",
        ),
        Bilingual::new(
            "需要按父节点批量选择全部子项，且直观表达部分选中的三态复选框工作流。",
            "Bulk-selection workflows where toggling a parent selects all descendants and partial coverage renders an indeterminate state.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "仅有单列名称导航时请使用更轻量的 `TreeView`；数据本身没有父子层级时请使用 `SortableDataTable`。",
        "Use `TreeView` for single-column navigation and `SortableDataTable` for flat tabular datasets.",
    )],
    usage_intro: Bilingual::new(
        "通过 `TreeTableColumn::new(id, header)` 定义列，通过 `TreeTableRow::new(id).cell(...).children(...)` 构造嵌套行，然后交给 `TreeTable::new(id, label, columns, rows)` 渲染。",
        "Define columns with `TreeTableColumn::new` and nested rows with `TreeTableRow::new(...).cell(...).children(...)`, then pass them into `TreeTable::new`.",
    ),
    usage_code: r#"use arc_ui::{TreeTable, TreeTableAlign, TreeTableColumn, TreeTableRow, TreeTableSort};

let columns = vec![
    TreeTableColumn::new("name", "Module").sortable(true),
    TreeTableColumn::new("owner", "Owner").sortable(true).width(120.0),
    TreeTableColumn::new("kb", "Size (KB)").sortable(true).width(104.0).align(TreeTableAlign::End),
];

let rows = vec![
    TreeTableRow::new("crates")
        .cell("name", "crates/")
        .cell("owner", "Core")
        .cell("kb", 842.0)
        .children([
            TreeTableRow::new("arc-ui")
                .cell("name", "arc-ui")
                .cell("owner", "UI")
                .cell("kb", 612.0),
        ]),
];

TreeTable::new("bundle-tree", "Workspace modules", columns, rows)
    .selectable(true)
    .default_expanded(["crates"])
    .default_sort(TreeTableSort::descending("kb"))"#,
    api_props: &[
        ApiPropDoc {
            name: "columns / rows",
            ty: "Vec<TreeTableColumn> / Vec<TreeTableRow>",
            default: "required",
            description: Bilingual::new(
                "列定义与递归行数据；列支持 `.sortable(bool)`、`.width(f32)` 与 `.align(TreeTableAlign)`。",
                "Column schema and nested row tree; columns support `.sortable`, `.width`, and `.align`.",
            ),
        },
        ApiPropDoc {
            name: "selectable / selected / default_selected",
            ty: "bool / Vec<SharedString>",
            default: "false / []",
            description: Bilingual::new(
                "启用左侧三态复选框列；选中父节点会联动所有后代，部分后代选中时自动显示半选横杠。",
                "Enables the tri-state selection column with recursive parent/descendant propagation and automatic mixed state.",
            ),
        },
        ApiPropDoc {
            name: "expanded / default_expanded / on_expanded_change",
            ty: "Vec<SharedString> / Callback",
            default: "[] / None",
            description: Bilingual::new(
                "受控或默认展开行 ID 列表，以及展开状态变更回调。",
                "Controlled or initial expanded row IDs and expansion change callback.",
            ),
        },
        ApiPropDoc {
            name: "sort / default_sort / on_sort_change",
            ty: "Option<TreeTableSort> / Callback",
            default: "None",
            description: Bilingual::new(
                "兄弟级排序配置：仅在相同父节点内部排序，保留父子层级不变。",
                "Sibling-only sort descriptor: reorders children within each parent without flattening the tree.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在当前可见的树形行之间上下移动焦点。",
                "Moves focus vertically across visible rows.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowRight / ArrowLeft",
            action: Bilingual::new(
                "右键展开折叠行或跳入首个子行；左键折叠已展开行或跳回父行。",
                "Right expands or descends into the first child; Left collapses or jumps back to the parent row.",
            ),
        },
        KeyBindingDoc {
            key: "Space / Enter / Home / End / *",
            action: Bilingual::new(
                "`Space` 切换勾选（可选模式）或展开；`Enter` 激活行；`Home`/`End` 跳首尾；`*` 展开所有同级分组。",
                "`Space` toggles selection or expansion; `Enter` activates the row; `Home`/`End` jump to edges; `*` expands all sibling groups.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "容器暴露 `Role::Tree`，每行暴露 `Role::TreeItem`，表头勾选与行勾选统一维护三态语义。",
            "Uses `Role::Tree` on the table and `Role::TreeItem` on rows, preserving tri-state checkbox semantics.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 后，展开箭头角度与子行错层入场立即到位。",
            "Honors `prefers-reduced-motion` by snapping chevron rotation and child reveals immediately.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "展开箭头使用 `SpringSpec::SNAPPY`（stiffness 500, damping 30）在 `0°` 与 `90°` 间旋转，子行按 `35ms` 错层微升显露。",
            "Disclosure chevrons rotate between `0°` and `90°` with `SpringSpec::SNAPPY`, while newly opened children stagger in at `35ms` intervals.",
        ),
        Bilingual::new(
            "表头排序箭头使用 `SpringSpec::SNAPPY` 在 `0°`（升序）与 `180°`（降序）之间平滑翻转。",
            "Column sort arrows rotate smoothly between `0°` (ascending) and `180°` (descending) on `SpringSpec::SNAPPY`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "首列自动占用剩余空间并支持无限层级缩进；右侧属性列可固定像素宽度并右对齐数字列，确保列对齐稳定。",
        "The primary tree column flexes to fill remaining width while metric columns keep explicit widths and tabular numeric alignment.",
    )],
    performance: &[Bilingual::new(
        "仅展平当前已展开分支的可见行，折叠子树不参与布局和绘制；兄弟排序与三态归一化均为单次线性遍历。",
        "Only visible expanded branches are flattened and painted; sibling sorting and tri-state normalization run in a single linear pass.",
    )],
    ai_notes: &[Bilingual::new(
        "可通过 `collect_tree_table_expandable_ids(&rows)` 一键获取全部可展开节点 ID 配合“全部展开”按钮使用。",
        "Use `collect_tree_table_expandable_ids(&rows)` to wire one-click Expand All toolbars cleanly.",
    )],
};

fn sample_tree_table_rows() -> Vec<TreeTableRow> {
    vec![
        TreeTableRow::new("crates")
            .cell("name", "crates/")
            .cell("owner", "Core Team")
            .cell("files", 98.0)
            .cell("size", 842.0)
            .children([
                TreeTableRow::new("arc-ui")
                    .cell("name", "arc-ui")
                    .cell("owner", "Design Sys")
                    .cell("files", 74.0)
                    .cell("size", 612.0)
                    .children([
                        TreeTableRow::new("data")
                            .cell("name", "src/data/")
                            .cell("owner", "Data Viz")
                            .cell("files", 12.0)
                            .cell("size", 184.0),
                        TreeTableRow::new("inputs")
                            .cell("name", "src/inputs/")
                            .cell("owner", "Forms")
                            .cell("files", 28.0)
                            .cell("size", 268.0),
                        TreeTableRow::new("overlay")
                            .cell("name", "src/overlay/")
                            .cell("owner", "Core UI")
                            .cell("files", 9.0)
                            .cell("size", 160.0),
                    ]),
                TreeTableRow::new("arc-motion")
                    .cell("name", "arc-motion")
                    .cell("owner", "Physics")
                    .cell("files", 14.0)
                    .cell("size", 148.0),
                TreeTableRow::new("arc-tokens")
                    .cell("name", "arc-tokens")
                    .cell("owner", "Foundations")
                    .cell("files", 10.0)
                    .cell("size", 82.0),
            ]),
        TreeTableRow::new("apps")
            .cell("name", "apps/")
            .cell("owner", "Platform")
            .cell("files", 96.0)
            .cell("size", 418.0)
            .children([TreeTableRow::new("arc-gallery")
                .cell("name", "arc-gallery")
                .cell("owner", "Docs")
                .cell("files", 96.0)
                .cell("size", 418.0)]),
    ]
}

fn sample_columns(is_zh: bool) -> Vec<TreeTableColumn> {
    vec![
        TreeTableColumn::new("name", if is_zh { "模块 / 路径" } else { "Module" }).sortable(true),
        TreeTableColumn::new("owner", if is_zh { "负责团队" } else { "Owner" })
            .sortable(true)
            .width(120.0),
        TreeTableColumn::new("files", if is_zh { "文件数" } else { "Files" })
            .sortable(true)
            .width(86.0)
            .align(TreeTableAlign::End),
        TreeTableColumn::new("size", if is_zh { "体积 (KB)" } else { "Size (KB)" })
            .sortable(true)
            .width(106.0)
            .align(TreeTableAlign::End),
    ]
}

pub struct TreeTableStory {
    expanded: Vec<SharedString>,
    selected: Vec<SharedString>,
    sort: Option<TreeTableSort>,
    last_activated: Option<SharedString>,
}

impl TreeTableStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            expanded: vec![SharedString::from("crates"), SharedString::from("arc-ui")],
            selected: vec![SharedString::from("data"), SharedString::from("arc-motion")],
            sort: Some(TreeTableSort::descending("size")),
            last_activated: None,
        }
    }
}

impl Render for TreeTableStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);
        let rows = sample_tree_table_rows();
        let all_expandable = collect_tree_table_expandable_ids(&rows);

        let e_exp = cx.entity().clone();
        let e_sel = cx.entity().clone();
        let e_sort = cx.entity().clone();
        let e_act = cx.entity().clone();
        let e_expand_all = cx.entity().clone();
        let e_collapse_all = cx.entity().clone();
        let all_exp_clone = all_expandable.clone();

        let table = TreeTable::new(
            "tree-table-preview",
            if is_zh {
                "工作区模块清单"
            } else {
                "Workspace modules"
            },
            sample_columns(is_zh),
            rows,
        )
        .selectable(true)
        .expanded(self.expanded.clone())
        .selected(self.selected.clone())
        .sort(self.sort.clone())
        .on_expanded_change(move |ids, _, cx| {
            let next = ids.clone();
            e_exp.update(cx, |this, cx| {
                this.expanded = next;
                cx.notify();
            });
        })
        .on_selected_change(move |ids, _, cx| {
            let next = ids.clone();
            e_sel.update(cx, |this, cx| {
                this.selected = next;
                cx.notify();
            });
        })
        .on_sort_change(move |sort, _, cx| {
            let next = sort.clone();
            e_sort.update(cx, |this, cx| {
                this.sort = next;
                cx.notify();
            });
        })
        .on_row_activate(move |row, _, cx| {
            let id = row.id.clone();
            e_act.update(cx, |this, cx| {
                this.last_activated = Some(id);
                cx.notify();
            });
        });

        let status_badge = match &self.last_activated {
            Some(id) => format!(
                "{}{} · {}{}",
                if is_zh { "已选中 " } else { "Selected " },
                self.selected.len(),
                if is_zh { "激活：" } else { "Activated: " },
                id
            ),
            None => format!(
                "{}{}",
                if is_zh { "已选中 " } else { "Selected: " },
                self.selected.len()
            ),
        };

        let preview = div()
            .w_full()
            .max_w(px(720.0))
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
                                Button::new("tt-expand-all")
                                    .label(if is_zh { "全部展开" } else { "Expand all" })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        let ids = all_exp_clone.clone();
                                        e_expand_all.update(cx, |this, cx| {
                                            this.expanded = ids;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("tt-collapse-all")
                                    .label(if is_zh {
                                        "全部收起"
                                    } else {
                                        "Collapse all"
                                    })
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_collapse_all.update(cx, |this, cx| {
                                            this.expanded.clear();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(Badge::new("tt-status-badge", status_badge).tone(BadgeTone::Info)),
            )
            .child(table);

        ComponentDocPage::new(&TREE_TABLE_DOC, preview)
    }
}
