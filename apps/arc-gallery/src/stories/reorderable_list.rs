//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `reorderable-list`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, ReorderableItem, ReorderableList,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const REORDERABLE_LIST_DOC: ComponentDoc = ComponentDoc {
    id: "reorderable-list",
    stage: "P6",
    registry_id: "reorderable-list",
    name: Bilingual::new("可拖拽排序列表 Reorderable list", "Reorderable list"),
    description: Bilingual::new(
        "支持鼠标拖拽把手与键盘方向键重排的垂直清单。每行前导 6 点抓握把手按下即触发抬升阴影与强调色描边，纵向拖动跨过相邻行中点（`60px × 0.65`）时实时提交位置交换；右侧 `01..NN` 序号根据行移动方向做垂直滚动替换，同时支持聚焦把手后用 `ArrowUp` / `ArrowDown` 精准微调顺序。",
        "A vertical list whose rows reorder via pointer drag on the leading 6-dot grip handle or `ArrowUp` / `ArrowDown` keyboard nudges. Dragging lifts the row with an elevated shadow and accent border, commits swaps immediately across row midpoints, and rolls the zero-padded `01..NN` rank counter in the direction the row moved.",
    ),
    preview_code: r#"ReorderableList::new("release-queue", items)
    .label("Deployment order")
    .on_reorder(move |next, _, cx| { /* save new order */ })"#,
    when_to_use: &[
        Bilingual::new(
            "优先级队列、播放列表、导航菜单排序或工作流步骤顺序调整等用户自定义排序场景。",
            "Priority queues, playlists, navigation menu ordering, and pipeline step sequencing.",
        ),
        Bilingual::new(
            "希望兼顾鼠标直接拖拽与键盘无障碍微调的桌面表单与设置面板。",
            "Desktop settings panels that require both direct pointer dragging and accessible keyboard reordering.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "数据需要按字段值自动排序（如按时间、延迟或字母顺序）时，请使用 `SortableDataTable`。",
        "Use `SortableDataTable` when order is derived from column values rather than manual ranking.",
    )],
    usage_intro: Bilingual::new(
        "构造 `Vec<ReorderableItem>`（含 `id`、`title` 与可选 `detail`），并在 `on_reorder` 中把新切片回写到状态实体即可。",
        "Create a `Vec<ReorderableItem>` with `id`, `title`, and optional `detail`, then persist the reordered vector inside `on_reorder`.",
    ),
    usage_code: r#"use arc_ui::{ReorderableItem, ReorderableList};

let items = vec![
    ReorderableItem::new("lint", "Run clippy & fmt").detail("Static analysis gate"),
    ReorderableItem::new("test", "Execute workspace tests").detail("arc-tokens · arc-motion · arc-ui"),
    ReorderableItem::new("build", "Package release binary").detail("macOS · Windows · Linux"),
];

ReorderableList::new("pipeline-steps", items)
    .label("CI pipeline steps")
    .on_reorder(|next, _, cx| {
        // update state with next.clone()
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "items",
            ty: "Vec<ReorderableItem>",
            default: "required",
            description: Bilingual::new(
                "有序条目列表；每项必须具备稳定的唯一 `id` 以便追踪拖拽态与序号滚动方向。",
                "Ordered items; each item needs a stable unique `id` to track drag state and rank roll direction.",
            ),
        },
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "\"Reorder items\"",
            description: Bilingual::new(
                "列表的无障碍语义标签。",
                "Accessible label describing the reorderable collection.",
            ),
        },
        ApiPropDoc {
            name: "on_reorder",
            ty: "Fn(&Vec<ReorderableItem>, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "每次跨行交换或键盘上/下移触发的新序列回调。",
                "Callback invoked with the updated item sequence on every drag swap or keyboard move.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "ArrowUp / ArrowDown",
        action: Bilingual::new(
            "将当前聚焦条目向上或向下移动一位，并同步播放短暂抬升与序号滚动动画。",
            "Moves the focused row up or down by one slot with a brief lift pulse and directional rank roll.",
        ),
    }],
    accessibility: &[
        Bilingual::new(
            "容器使用 `Role::List`，每行暴露 `Role::ListItem`，不依赖鼠标也能通过方向键完成全部重排操作。",
            "Uses `Role::List` and `Role::ListItem`, giving keyboard-only users full parity with pointer dragging.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 后，拖拽交换和序号更新直接到位，跳过垂直位移动效。",
            "Respects `prefers-reduced-motion` by disabling rank-roll offsets and lift motion.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "拖拽或键盘移动中的行获得 `Shadows::raised` 阴影与强调色混色边框，视觉上浮出列表平面。",
            "Active dragged or keyboard-nudged rows lift with `Shadows::raised` and an accent-tinted border.",
        ),
        Bilingual::new(
            "右侧两位数序号（`01`, `02`, …）沿行移动方向做 `10px` 垂直滑入与渐显。",
            "The trailing two-digit rank (`01`, `02`, …) slides vertically by `10px` along the travel direction.",
        ),
    ],
    responsive: &[Bilingual::new(
        "单列占满父容器宽度，标题与描述左对齐，序号固定在右端，适合侧栏或主内容区。",
        "Spans full container width with left-aligned copy and a right-pinned rank readout.",
    )],
    performance: &[Bilingual::new(
        "全局指针移动监听器仅在拖拽开始后生效，未拖拽时立即短路返回；重排逻辑为 O(1) 原地相邻交换。",
        "Global pointer-move handling short-circuits when idle, and swaps execute in O(1) via adjacent element swap.",
    )],
    ai_notes: &[Bilingual::new(
        "配套导出 `reorder_move_item(&items, id, delta)` 纯函数，便于在外部按钮或单元测试中复用相同交换语义。",
        "Use the exported `reorder_move_item(&items, id, delta)` helper when wiring external move controls or tests.",
    )],
};

fn default_items(is_zh: bool) -> Vec<ReorderableItem> {
    if is_zh {
        vec![
            ReorderableItem::new("tokens", "同步 Design Tokens")
                .detail("Oklab 混色与亮暗主题变量校验"),
            ReorderableItem::new("motion", "验证弹簧物理曲线")
                .detail("arc-motion 慢放时钟与 Reduced Motion"),
            ReorderableItem::new("components", "编译核心 UI 组件")
                .detail("arc-ui 数据展示与表格单测"),
            ReorderableItem::new("gallery", "启动双语画廊验收")
                .detail("arc-gallery 15 节文档无崩溃巡检"),
        ]
    } else {
        vec![
            ReorderableItem::new("tokens", "Sync design tokens")
                .detail("Oklab color mixing and light/dark parity"),
            ReorderableItem::new("motion", "Verify spring physics")
                .detail("arc-motion slow-mo clock and reduced motion"),
            ReorderableItem::new("components", "Compile core UI crates")
                .detail("arc-ui data display & table unit tests"),
            ReorderableItem::new("gallery", "Run bilingual gallery audit")
                .detail("arc-gallery 15-section crash-free pass"),
        ]
    }
}

pub struct ReorderableListStory {
    order_ids: Vec<SharedString>,
    swap_count: usize,
}

impl ReorderableListStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            order_ids: vec![
                SharedString::from("tokens"),
                SharedString::from("motion"),
                SharedString::from("components"),
                SharedString::from("gallery"),
            ],
            swap_count: 0,
        }
    }

    fn resolved_items(&self, is_zh: bool) -> Vec<ReorderableItem> {
        let catalog = default_items(is_zh);
        self.order_ids
            .iter()
            .filter_map(|id| catalog.iter().find(|it| &it.id == id).cloned())
            .collect()
    }
}

impl Render for ReorderableListStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);
        let items = self.resolved_items(is_zh);

        let e_reorder = cx.entity().clone();
        let e_reset = cx.entity().clone();

        let list = ReorderableList::new("reorderable-list-preview", items)
            .label(if is_zh {
                "发布流水线顺序"
            } else {
                "Release pipeline order"
            })
            .on_reorder(move |next, _, cx| {
                let ids: Vec<SharedString> = next.iter().map(|it| it.id.clone()).collect();
                e_reorder.update(cx, |this, cx| {
                    this.order_ids = ids;
                    this.swap_count += 1;
                    cx.notify();
                });
            });

        let order_summary: String = self
            .order_ids
            .iter()
            .map(|id| id.as_ref())
            .collect::<Vec<_>>()
            .join(" → ");

        let preview = div()
            .w_full()
            .max_w(px(580.0))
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
                        Button::new("rl-reset-order")
                            .label(if is_zh {
                                "恢复初始顺序"
                            } else {
                                "Reset order"
                            })
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(move |_, _, cx| {
                                e_reset.update(cx, |this, cx| {
                                    this.order_ids = vec![
                                        "tokens".into(),
                                        "motion".into(),
                                        "components".into(),
                                        "gallery".into(),
                                    ];
                                    this.swap_count = 0;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        Badge::new(
                            "rl-order-badge",
                            format!(
                                "{} · {}{}",
                                order_summary,
                                if is_zh { "重排次数 " } else { "Moves: " },
                                self.swap_count
                            ),
                        )
                        .tone(BadgeTone::Info),
                    ),
            )
            .child(list);

        ComponentDocPage::new(&REORDERABLE_LIST_DOC, preview)
    }
}
