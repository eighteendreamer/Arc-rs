//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `chip-group`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{ChipGroup, ChipOption};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CHIP_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "chip-group",
    stage: "P4",
    registry_id: "chip-group",
    name: Bilingual::new("可筛选标签胶囊组 Chip group", "Chip group"),
    description: Bilingual::new(
        "用于按主题、状态或分面快速筛选的可选胶囊组：点击选中某枚胶囊时，`18px` 前置勾选槽位沿 `spring.morph` 撑开，单枚 `grown` 进度同时驱动 `14×14px` 手绘勾选的路径截断 (`pathLength`)、左边缘锚定缩放与清晰化，恰好在文案让出的空间内同步书写；超出 `max_visible` 的胶囊折叠在 `\"+N more\"` / `\"Show less\"` 胶囊之后，展开时按 `35ms` 错层浮现，收起时已选胶囊自动固定在视野内而不被隐藏；外层 `HeightFrame` 沿 `spring.smooth` 平滑跟随折行总高度。",
        "Selectable filter chips for narrowing lists by facets: selecting morphs a `18px` leading slot on `spring.morph` while a `14×14px` checkmark draws itself in exact step with the space the label opens up; sets beyond `max_visible` fold behind a `\"+N more\"` chip that reveals overflow items with a `35ms` stagger and pins selected chips in view when folded; `HeightFrame` springs the outer height across wrapped rows.",
    ),
    preview_code: r#"ChipGroup::new("topics-chip-group", "筛选技术主题")
    .show_label(true)
    .max_visible(5)
    .value(selected_topics.clone())
    .options([
        ChipOption::new("spring", "Spring Physics"),
        ChipOption::new("flip", "Shared Layout FLIP"),
        ChipOption::new("shader", "GPU Shaders"),
        ChipOption::new("oklab", "Oklab Color"),
        ChipOption::new("a11y", "AccessKit A11y"),
        ChipOption::new("path", "SVG Path Slicing"),
        ChipOption::new("bezier", "Cubic Bezier"),
        ChipOption::new("rubber", "Rubber-Band Drag"),
    ])
    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
        this.topics = next.to_vec();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "搜索结果顶栏、列表筛选器或标签云——用户需要高频一键切换多个（或单个）分面过滤条件，并直观看到所有激活项。",
            "Filter bars, facet pickers, or tag clouds where people toggle one or several categories directly inline.",
        ),
        Bilingual::new(
            "候选项有 6–15 个，希望默认只展示前几项并通过 `\"+N more\"` 按需展开其余项，且已选中的项在收起后依然保留在视野中。",
            "Catalogs of 6–15 facets that benefit from folding behind `\"+N more\"` while keeping any selected overflow chips pinned in view.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "互斥的视图切换栏（必选其一、不可全部取消）——请改用 `SegmentedControl` 或 `Tabs`。",
            "Mutually exclusive view switchers where one option must always remain active — use `SegmentedControl` or `Tabs`.",
        ),
        Bilingual::new(
            "选项超过 20 个且垂直空间严格限制为单行——请改用 `MultiSelect`。",
            "Large sets (>20 options) constrained to a single fixed-height row — use `MultiSelect`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `ChipGroup::new(id, label)` 创建胶囊组，链式调用 `.options([...])`、`.multiple(bool)` 与 `.max_visible(n)`；默认多选（`multiple = true`），设为 `.multiple(false)` 时切换为可清空的单选模式。",
        "Create with `ChipGroup::new(id, label)` and configure `.options([...])`, `.multiple(bool)`, and `.max_visible(n)`. Defaults to multi-select (`multiple = true`); pass `.multiple(false)` for clearable single-select.",
    ),
    usage_code: r#"use arc_ui::{ChipGroup, ChipOption};

ChipGroup::new("severity-filter", "工单优先级")
    .multiple(false)
    .default_value(["p1"])
    .options([
        ChipOption::new("p0", "P0 · 阻塞"),
        ChipOption::new("p1", "P1 · 严重"),
        ChipOption::new("p2", "P2 · 一般"),
        ChipOption::new("p3", "P3 · 建议"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "label / show_label",
            ty: "SharedString / bool",
            default: "— / false",
            description: Bilingual::new(
                "胶囊组的无障碍名称；`.show_label(true)` 可在上方渲染可见标题。",
                "Accessible group label; `.show_label(true)` renders a visible heading above the chips.",
            ),
        },
        ApiPropDoc {
            name: "options",
            ty: "Vec<ChipOption>",
            default: "[]",
            description: Bilingual::new(
                "筛选项集合（`value` 与 `label`）。",
                "List of selectable chip options (`value` and `label`).",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<Vec<SharedString>> / Vec<SharedString>",
            default: "None / []",
            description: Bilingual::new(
                "受控当前选中值切片或非受控初始列表。",
                "Controlled selected values or uncontrolled initial values.",
            ),
        },
        ApiPropDoc {
            name: "multiple",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "`true` 允许多选并按声明顺序输出；`false` 为单选模式（再次点击已选项可取消选中）。",
                "`true` allows multiple selections in declaration order; `false` selects at most one chip (clicking the active chip clears it).",
            ),
        },
        ApiPropDoc {
            name: "max_visible",
            ty: "Option<usize>",
            default: "None (全部显示)",
            description: Bilingual::new(
                "折叠前最多展示的胶囊数；展开期间被选中的溢出胶囊在收起后自动固定（`pinned`）在视野内。",
                "Caps initially visible chips and adds a `\"+N more\"` toggle; overflow chips selected while expanded stay pinned when folded.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&[SharedString], &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击或键盘切换胶囊选中状态时触发。",
                "Invoked with the updated selection slice whenever a chip is toggled.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowRight / ArrowDown / ArrowLeft / ArrowUp",
            action: Bilingual::new(
                "在可见胶囊与 `\"+N more\"` 按钮之间循环移动焦点。",
                "Cycles roving focus across visible chips and the `\"+N more\"` button.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳至首枚或末尾胶囊。",
                "Jumps focus to the first or last chip.",
            ),
        },
        KeyBindingDoc {
            key: "Space / Enter",
            action: Bilingual::new(
                "切换当前聚焦胶囊的选中状态，或展开/收起 `\"+N more\"` 折叠区。",
                "Toggles the focused chip's selection or expands/collapses the `\"+N more\"` overflow chip.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "外层容器声明 `Role::Group` 与 `aria_label`；选中态同时通过 Oklab 强调色底色与 `14×14px` 勾选图标双重表达，绝不仅靠颜色区分。",
            "Container exposes `Role::Group` with `aria_label`; selection is communicated by both an Oklab accent tint and a `14×14px` checkmark, never colour alone.",
        ),
        Bilingual::new(
            "减弱动画模式下，前置勾选槽位、折行高度与溢出展开均省去弹簧位移与错层延迟。",
            "Under `prefers-reduced-motion`, check-slot growth, `HeightFrame`, and overflow reveal skip spring travel and stagger delays.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "联动勾选槽位 (`SLOT = 18px`, `grown`)：选中时 `grown` 沿 `spring.morph (0.42s, bounce 0)` 从 `0` 升至 `1`，同步驱动槽位宽度 `18px * grown`、勾选缩放 `min(grown, 1.1)`、透明度 `min(1, grown * 1.4)` 与路径书写 `pathLength = grown`，使对勾恰好在文字让出的间隙里手绘生成，绝不与文字重叠。",
            "Coupled check-slot growth (`SLOT = 18px`): `grown` springs on `spring.morph`, driving slot width, check scale, opacity, and `pathLength` in lockstep so the checkmark writes itself inside the gap the label opens.",
        ),
        Bilingual::new(
            "错层展开 (`35ms` stagger) 与 `HeightFrame` 高度弹簧：点击 `\"+N more\"` 揭示的胶囊按阅读顺序依次错开 `35ms`（上限 `300ms`）浮现，外框高度沿 `spring.smooth` 平滑跟随行数变化。",
            "Overflow reveal staggers hidden chips by `35ms` (capped at `300ms`) while `HeightFrame` springs the outer height on `spring.smooth`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "采用 `flex-wrap` 自动折行，无论是勾选撑宽导致某枚胶囊换入下一行，还是展开 `\"+N more\"` 新增一行，外层 `HeightFrame` 均以临界阻尼弹簧平滑过渡高度。",
        "Wraps chips freely across rows while `HeightFrame` springs vertical growth or collapse.",
    )],
    performance: &[Bilingual::new(
        "勾选绘制直接基于 `PolylinePath::slice` 矢量截断渲染，仅在 `spring.morph` 或 `HeightFrame` 过渡期间请求动画帧。",
        "Renders checkmarks via `PolylinePath::slice` and requests animation frames only while morph springs are active.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/chip-group/chip-group.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/chip-group/chip-group.tsx` & `.module.css`.",
    )],
};

pub struct ChipGroupStory {
    topics: Vec<SharedString>,
    single_topic: Vec<SharedString>,
}

impl ChipGroupStory {
    pub fn new() -> Self {
        Self {
            topics: vec!["spring".into(), "oklab".into()],
            single_topic: vec!["p1".into()],
        }
    }
}

impl Render for ChipGroupStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let topics = self.topics.clone();
        let single_topic = self.single_topic.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(
                div().w(px(520.0)).child(
                    ChipGroup::new(
                        "story-chip-group-topics",
                        locale.text(
                            "多选模式 + 折叠展开（max_visible = 5，点击 +4 more 观察错层展开与 HeightFrame 高度弹簧）",
                            "Multi-select + overflow folding (max_visible = 5; click +4 more for staggered reveal & HeightFrame)",
                        ),
                    )
                    .show_label(true)
                    .max_visible(5)
                    .value(topics)
                    .options([
                        ChipOption::new("spring", locale.text("弹簧物理 Spring", "Spring Physics")),
                        ChipOption::new("flip", locale.text("共享布局 FLIP", "Shared Layout FLIP")),
                        ChipOption::new("oklab", locale.text("Oklab 混色", "Oklab Mixing")),
                        ChipOption::new("path", locale.text("路径截断 Path", "SVG Path Slicing")),
                        ChipOption::new("a11y", locale.text("无障碍 AccessKit", "AccessKit A11y")),
                        ChipOption::new("bezier", locale.text("三次贝塞尔 Bezier", "Cubic Bezier")),
                        ChipOption::new("rubber", locale.text("橡胶阻尼 Rubber", "Rubber-Band")),
                        ChipOption::new("blur", locale.text("模糊降级 Blur", "Blur Fallback")),
                        ChipOption::new("portal", locale.text("窗口浮层 Overlay", "Overlay Layer")),
                    ])
                    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.topics = next.to_vec();
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().w(px(520.0)).child(
                    ChipGroup::new(
                        "story-chip-group-single",
                        locale.text(
                            "单选模式（multiple = false，再次点击已选项可取消选中）",
                            "Single-select mode (multiple = false; click active chip to clear)",
                        ),
                    )
                    .show_label(true)
                    .multiple(false)
                    .value(single_topic)
                    .options([
                        ChipOption::new("p0", locale.text("P0 · 阻塞发布", "P0 · Blocker")),
                        ChipOption::new("p1", locale.text("P1 · 核心路径", "P1 · Critical")),
                        ChipOption::new("p2", locale.text("P2 · 常规迭代", "P2 · Standard")),
                        ChipOption::new("p3", locale.text("P3 · 体验打磨", "P3 · Polish")),
                    ])
                    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.single_topic = next.to_vec();
                        cx.notify();
                    })),
                ),
            );

        ComponentDocPage::new(&CHIP_GROUP_DOC, preview).into_any_element()
    }
}
