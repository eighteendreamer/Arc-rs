//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `tree-view`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing};
use arc_ui::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, TreeNode, TreeView};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TREE_VIEW_DOC: ComponentDoc = ComponentDoc {
    id: "tree-view",
    stage: "P6",
    registry_id: "tree-view",
    name: Bilingual::new("树形视图 Tree view", "Tree view"),
    description: Bilingual::new(
        "面向文件浏览器、组件目录与层级大纲的交互式树形视图。单行高 `36px`（行距 `38px`）、每级缩进 `18px` 并绘制祖先垂直参考线；按文件后缀（`.ts/.tsx/.rs/.css/.json/.md/.toml`）自动着色文件图标；文件夹展开时矢量箭头平滑旋转 `90°`、子节点以 `35ms` 错层渐入；选中高亮采用共享滑动胶囊跟随目标行，并支持完整的键盘树导航（`Up/Down/Left/Right/Home/End/Enter/Space`）。",
        "An interactive file and hierarchy tree (`36px` rows, `38px` pitch, `18px` indent per level) with ancestor guide rails, extension-colored file icons (`.ts/.tsx/.rs/.css/.json/.md/.toml`), smoothly rotating vector chevrons, `35ms`-staggered child reveals, a sliding spring selection pill, and full ARIA tree keyboard navigation.",
    ),
    preview_code: r#"TreeView::new("project-tree", nodes)
    .default_expanded_ids(["crates", "arc-ui"])
    .selected_id("card.rs")"#,
    when_to_use: &[
        Bilingual::new(
            "代码目录树、文档侧边大纲、分类管理或任意父子层级资源选择。",
            "File explorers, documentation outlines, taxonomy pickers, and any nested parent-child hierarchy.",
        ),
        Bilingual::new(
            "需要键盘方向键快速穿梭多层节点（左键折叠或跳至父节点、右键展开或进入首个子节点）的桌面效率场景。",
            "Keyboard-heavy desktop workflows needing arrow-key expand/collapse and parent-jumping.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "每个节点还附带多列结构化属性（如大小、更新时间、状态）时请使用 `TreeTable`；只有平铺顺序且需要拖拽重排时请使用 `ReorderableList`。",
        "Use `TreeTable` when nodes carry multi-column metadata, and `ReorderableList` for flat drag-to-reorder lists.",
    )],
    usage_intro: Bilingual::new(
        "使用 `TreeNode::branch(id, label, children)` 与 `TreeNode::leaf(id, label)` 构建节点树，传入 `TreeView::new(id, nodes)`，支持受控与非受控的展开和选中状态。",
        "Build trees with `TreeNode::branch(id, label, children)` and `TreeNode::leaf(id, label)`, then render with `TreeView::new(id, nodes)` in controlled or uncontrolled mode.",
    ),
    usage_code: r#"use arc_ui::{TreeNode, TreeView};

let nodes = vec![
    TreeNode::branch("crates", "crates", vec![
        TreeNode::branch("arc-ui", "arc-ui", vec![
            TreeNode::leaf("card.rs", "card.rs"),
            TreeNode::leaf("tree_view.rs", "tree_view.rs"),
        ]),
    ]),
    TreeNode::leaf("Cargo.toml", "Cargo.toml"),
];

TreeView::new("repo-tree", nodes)
    .default_expanded_ids(["crates", "arc-ui"])
    .selected_id("card.rs")"#,
    api_props: &[
        ApiPropDoc {
            name: "nodes",
            ty: "Vec<TreeNode>",
            default: "required",
            description: Bilingual::new(
                "顶层树节点数组，通过 `TreeNode::branch` 与 `TreeNode::leaf` 构造，可选 `.icon(IconName)` 覆盖默认文件/文件夹图标。",
                "Top-level tree nodes constructed via `TreeNode::branch` and `TreeNode::leaf`, with optional `.icon(IconName)` override.",
            ),
        },
        ApiPropDoc {
            name: "selected_id / on_select",
            ty: "Option<SharedString> / Callback",
            default: "None",
            description: Bilingual::new(
                "受控选中节点 ID 及节点选中回调；不传 `selected_id` 时组件内部维护选中态。",
                "Controlled selected node ID and selection callback; uncontrolled when omitted.",
            ),
        },
        ApiPropDoc {
            name: "expanded_ids / default_expanded_ids / on_expanded_change",
            ty: "Option<Vec<SharedString>> / Vec<SharedString> / Callback",
            default: "None / [] / None",
            description: Bilingual::new(
                "受控或默认展开的文件夹 ID 列表及展开集合变化回调。",
                "Controlled or default expanded folder IDs and change callback.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在可见节点之间上下移动选中项，选中高亮胶囊以弹簧滑动跟随。",
                "Moves selection across visible rows with the spring selection pill.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowRight",
            action: Bilingual::new(
                "折叠文件夹时展开该文件夹；已展开时跳至其第一个子节点。",
                "Expands a collapsed folder, or moves focus to its first child when already open.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowLeft",
            action: Bilingual::new(
                "已展开文件夹时收起该文件夹；否则跳回其父文件夹。",
                "Collapses an open folder, or jumps to the parent folder.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End / Enter / Space",
            action: Bilingual::new(
                "`Home`/`End` 跳至首尾可见行；`Enter`/`Space` 切换文件夹展开状态。",
                "`Home`/`End` jump to first/last visible node; `Enter`/`Space` toggles folder expansion.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "树容器采用 `Role::Tree`，每一行暴露 `Role::TreeItem` 与焦点追踪，完整支持 WAI-ARIA TreeView 键盘约定。",
            "Container uses `Role::Tree` and rows use `Role::TreeItem` with full WAI-ARIA TreeView keyboard navigation.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 时直接跳变选中位置、箭头角度与子节点显隐。",
            "Snaps selection highlight, chevron rotation, and child visibility under `prefers-reduced-motion`.",
        ),
    ],
    motion: &[Bilingual::new(
        "选中高亮胶囊使用 `motion.spring.snappy` 纵向追踪目标行 `y` 偏移；文件夹展开箭头以无回弹弹簧在 `0° ↔ 90°` 旋转；新展开子节点以 `35ms` 错层（最多 7 档）渐入。",
        "The shared selection pill tracks row `y` on `motion.spring.snappy`; folder chevrons rotate `0° ↔ 90°` on a critically damped spring; newly revealed children stagger in at `35ms` intervals (capped at 7).",
    )],
    responsive: &[Bilingual::new(
        "文件名在窄列宽下自动省略截断（`truncate`），祖先参考线与缩进保持精确像素对齐。",
        "Labels truncate cleanly in narrow sidebars while keeping ancestor guide lines pixel-aligned.",
    )],
    performance: &[Bilingual::new(
        "通过 `flatten_tree` 仅渲染当前已展开的可见节点，折叠子树不参与布局计算。",
        "`flatten_tree` renders only currently visible expanded nodes; collapsed subtrees incur zero layout cost.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `tree-view.tsx`：导出 `TreeView`、`TreeNode`、`VisibleTreeNode`、`flatten_tree` 与 `tree_row_reveal_sample`。",
        "Faithful port of `tree-view.tsx`, exporting `TreeView`, `TreeNode`, `VisibleTreeNode`, `flatten_tree`, and `tree_row_reveal_sample`.",
    )],
};

fn sample_workspace_tree() -> Vec<TreeNode> {
    vec![
        TreeNode::branch(
            "crates",
            "crates",
            vec![
                TreeNode::branch(
                    "arc-ui",
                    "arc-ui",
                    vec![
                        TreeNode::branch(
                            "data",
                            "data",
                            vec![
                                TreeNode::leaf("card.rs", "card.rs"),
                                TreeNode::leaf("metric_card.rs", "metric_card.rs"),
                                TreeNode::leaf("empty_state.rs", "empty_state.rs"),
                                TreeNode::leaf("tree_view.rs", "tree_view.rs"),
                            ],
                        ),
                        TreeNode::leaf("lib.rs", "lib.rs"),
                    ],
                ),
                TreeNode::branch(
                    "arc-tokens",
                    "arc-tokens",
                    vec![
                        TreeNode::leaf("colors.rs", "colors.rs"),
                        TreeNode::leaf("motion.rs", "motion.rs"),
                    ],
                ),
            ],
        ),
        TreeNode::branch(
            "docs",
            "docs",
            vec![
                TreeNode::leaf("PROGRESS.md", "PROGRESS.md"),
                TreeNode::leaf("tokens.json", "tokens.json"),
                TreeNode::leaf("theme.css", "theme.css"),
            ],
        ),
        TreeNode::leaf("Cargo.toml", "Cargo.toml"),
        TreeNode::leaf("README.md", "README.md"),
    ]
}

pub struct TreeViewStory {
    selected: SharedString,
    expanded: Vec<SharedString>,
}

impl TreeViewStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            selected: SharedString::from("tree_view.rs"),
            expanded: vec![
                SharedString::from("crates"),
                SharedString::from("arc-ui"),
                SharedString::from("data"),
            ],
        }
    }
}

impl Render for TreeViewStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let entity_sel = cx.entity().clone();
        let entity_exp = cx.entity().clone();
        let entity_expand_all = cx.entity().clone();
        let entity_collapse_all = cx.entity().clone();

        let tree = TreeView::new("tree-view-preview", sample_workspace_tree())
            .selected_id(self.selected.clone())
            .expanded_ids(self.expanded.clone())
            .on_select(move |node, _, cx| {
                let next = node.id.clone();
                entity_sel.update(cx, |this, cx| {
                    this.selected = next;
                    cx.notify();
                });
            })
            .on_expanded_change(move |ids, _, cx| {
                let next = ids.clone();
                entity_exp.update(cx, |this, cx| {
                    this.expanded = next;
                    cx.notify();
                });
            });

        let preview = div()
            .w_full()
            .max_w(px(520.0))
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
                                Button::new("tree-expand-all")
                                    .label(if is_zh { "全部展开" } else { "Expand all" })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        entity_expand_all.update(cx, |this, cx| {
                                            this.expanded = vec![
                                                "crates".into(),
                                                "arc-ui".into(),
                                                "data".into(),
                                                "arc-tokens".into(),
                                                "docs".into(),
                                            ];
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("tree-collapse-all")
                                    .label(if is_zh {
                                        "全部收起"
                                    } else {
                                        "Collapse all"
                                    })
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        entity_collapse_all.update(cx, |this, cx| {
                                            this.expanded.clear();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        Badge::new(
                            "tree-selected-badge",
                            format!(
                                "{}{}",
                                if is_zh { "当前：" } else { "Selected: " },
                                self.selected
                            ),
                        )
                        .tone(BadgeTone::Info),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .p(Spacing::S2)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(tree),
            )
            .child(
                div()
                    .w_full()
                    .p(Spacing::S2)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(
                        TreeView::new(
                            "tree-view-ex-web",
                            vec![TreeNode::branch(
                                "web",
                                "registry",
                                vec![
                                    TreeNode::leaf("card.tsx", "card.tsx"),
                                    TreeNode::leaf("card.module.css", "card.module.css"),
                                    TreeNode::leaf("meta.json", "meta.json"),
                                    TreeNode::leaf("README.md", "README.md"),
                                ],
                            )],
                        )
                        .default_expanded_ids(["web"])
                        .selected_id("card.tsx"),
                    ),
            );

        ComponentDocPage::new(&TREE_VIEW_DOC, preview)
    }
}
