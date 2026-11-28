//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `morph-select`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{MorphSearchable, MorphSelect, MorphSelectAlign, MorphSelectGroup, MorphSelectOption};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const MORPH_SELECT_DOC: ComponentDoc = ComponentDoc {
    id: "morph-select",
    stage: "P4",
    registry_id: "morph-select",
    name: Bilingual::new("形变选择器 Morph select", "Morph select"),
    description: Bilingual::new(
        "触发器即列表表面的形变选择器：打开时触发器自身沿 `GROW = physical(0.40, 0)` 从胶囊膨胀为完整选项面板，收起时沿 `SHRINK = physical(0.34, 0)` 折叠回紧凑胶囊；列表中单枚高亮胶囊沿 `GLIDE = physical(0.28, 0)` 跨分组滑行；点击某项后，该项文案沿 `FLY = physical(0.30, 0)` 从列表原位置腾空飞入顶盖（速度略快于外壳收拢，确保收拢边缘绝不裁切文字），同时顶盖宽度沿 `WIDTH = physical(0.42, 0)` 零过冲伸缩到新文案宽度；超过 8 个选项时自动将顶盖切换为内嵌搜索栏。",
        "A select whose trigger IS the list: opening grows the trigger surface itself into the options card on `GROW = physical(0.40, 0)` and folds back on `SHRINK = physical(0.34, 0)`; a highlight pill glides across options and group headers on `GLIDE = physical(0.28, 0)`; picking an option lifts its label out of the clicked row into the lid on `FLY = physical(0.30, 0)` while the closed trigger springs to its new width on `WIDTH = physical(0.42, 0)`.",
    ),
    preview_code: r#"MorphSelect::new("timezone-morph", "调度时区")
    .value(selected_tz.clone())
    .group(MorphSelectGroup::new("亚太地区", [
        MorphSelectOption::new("tokyo", "东京 · Tokyo").meta("UTC+9").keywords("japan jst"),
        MorphSelectOption::new("shanghai", "上海 · Shanghai").meta("UTC+8").keywords("china cst"),
        MorphSelectOption::new("singapore", "新加坡 · Singapore").meta("UTC+8").keywords("sg sgt"),
    ]))
    .group(MorphSelectGroup::new("欧洲与美洲", [
        MorphSelectOption::new("zurich", "苏黎世 · Zurich").meta("UTC+1").keywords("switzerland cet"),
        MorphSelectOption::new("london", "伦敦 · London").meta("UTC+0").keywords("uk gmt"),
        MorphSelectOption::new("sf", "旧金山 · San Francisco").meta("UTC-8").keywords("usa pst"),
    ]))
    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
        this.tz = next.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "工具栏属性选择器、工作区环境切换或带分组/元数据（如快捷键、时区偏移、模型参数量）的紧凑单值选择器。",
            "Compact property pickers, workspace switchers, or grouped selectors with trailing metadata (`meta`) and leading icons.",
        ),
        Bilingual::new(
            "希望触发器宽度随当前选中项文案自适应伸缩，并在超过 8 个选项时自动在顶盖原地启用关键词过滤。",
            "When the closed trigger should size itself to the chosen label and automatically turn the lid into a search box above 8 options.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "需要与相邻等宽输入框对齐的传统 100% 宽度表单列——请改用 `Select` 或 `Combobox`。",
            "Full-width form columns that must stay locked to a fixed grid width — use `Select` or `Combobox`.",
        ),
        Bilingual::new(
            "需要同时选择多个标签项——请改用 `MultiSelect`。",
            "Selecting multiple values at once — use `MultiSelect`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `MorphSelect::new(id, label)` 创建形变选择器，支持直接传入 `.option(...)` 或按 `.group(MorphSelectGroup::new(title, [...]))` 分组；`.searchable(MorphSearchable::Auto)` 会在选项总数超过 8 项时自动在展开态顶盖启用搜索框。",
        "Build with `MorphSelect::new(id, label)` using loose `.option(...)` calls or labelled `.group(MorphSelectGroup::new(title, [...]))` sections. `.searchable(MorphSearchable::Auto)` turns the open lid into a search bar above 8 options.",
    ),
    usage_code: r#"use arc_ui::{MorphSearchable, MorphSelect, MorphSelectGroup, MorphSelectOption};

MorphSelect::new("status-picker", "工单状态")
    .default_value("in-progress")
    .searchable(MorphSearchable::Disabled)
    .options([
        MorphSelectOption::new("todo", "待规划 Backlog").meta("12"),
        MorphSelectOption::new("in-progress", "进行中 In Progress").meta("4"),
        MorphSelectOption::new("review", "待评审 In Review").meta("2"),
        MorphSelectOption::new("done", "已完成 Done").meta("38"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "label / hide_label",
            ty: "SharedString / bool",
            default: "— / false",
            description: Bilingual::new(
                "字段名称（同时作为无障碍标签）；`hide_label(true)` 可隐藏可见标题。",
                "Field label and accessible name; `.hide_label(true)` hides the visible caption.",
            ),
        },
        ApiPropDoc {
            name: "items (.option / .group)",
            ty: "Vec<MorphSelectItem>",
            default: "[]",
            description: Bilingual::new(
                "支持散装 `MorphSelectOption`（含 `icon`、`meta`、`keywords`、`disabled`）与带标题的 `MorphSelectGroup`。",
                "Loose `MorphSelectOption` items (`icon`, `meta`, `keywords`, `disabled`) and labelled `MorphSelectGroup` sections.",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "受控当前选中值或非受控初始值。",
                "Controlled selected value or uncontrolled initial value.",
            ),
        },
        ApiPropDoc {
            name: "searchable",
            ty: "MorphSearchable (Auto | Enabled | Disabled)",
            default: "MorphSearchable::Auto",
            description: Bilingual::new(
                "`Auto` 在总选项数 `> 8` 时于展开顶盖显示搜索输入框；也可显式开启或关闭。",
                "`Auto` enables the lid search input when total options exceed 8; can also be forced on or off.",
            ),
        },
        ApiPropDoc {
            name: "panel_width / max_list_height",
            ty: "f32 / f32",
            default: "272.0 / 296.0",
            description: Bilingual::new(
                "展开表面目标宽度（绝不小于闭合触发器宽度）与列表滚动区最大高度。",
                "Open surface width (never narrower than the closed trigger) and max scroll height.",
            ),
        },
        ApiPropDoc {
            name: "align",
            ty: "MorphSelectAlign (Start | End)",
            default: "MorphSelectAlign::Start",
            description: Bilingual::new(
                "表面展开时保持锚定不动的边缘（左对齐 `Start` 或右对齐 `End`）。",
                "Which trigger edge stays anchored while the surface expands (`Start` or `End`).",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "选中新选项时触发。",
                "Invoked when a new option is committed.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "未展开时打开表面；展开时跨分组在可用选项间滑行高亮。",
                "Opens the surface when closed, or glides highlight across enabled options.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳至首个或最后一个可用选项。",
                "Jumps highlight to the first or last enabled option.",
            ),
        },
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new(
                "确认选中当前高亮项，触发文字从该行腾空飞入顶盖并收拢表面。",
                "Commits the active option, lifting its label from the row into the lid while folding the surface.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "将列表表面折叠回闭合触发器并清空搜索词。",
                "Folds the surface back into the closed trigger and clears any search query.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "顶盖按钮声明无障碍名称，展开列表声明 `Role::ListBox`，选项声明 `Role::ListBoxOption`。",
            "Lid trigger binds the field label while the open list exposes `Role::ListBox` and `Role::ListBoxOption`.",
        ),
        Bilingual::new(
            "减弱动画模式下，表面宽高、高亮胶囊与文字切换均省去弹簧飞行与模糊。",
            "Under `prefers-reduced-motion`, surface dimensions, highlight pill, and label transitions skip spring flight and blur.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "单一材质双轴弹簧形变：展开时沿 `GROW = physical(0.40, 0)` 放大宽高并抬升至 `floating` 阴影，收起时沿 `SHRINK = physical(0.34, 0)` 收回；闭合触发器宽度沿 `WIDTH = physical(0.42, 0)` 零过冲过渡，绝不因半像素下冲导致文案闪烁省略号。",
            "Single-surface 2D spring morph: expands on `GROW = physical(0.40, 0)` and folds on `SHRINK = physical(0.34, 0)` while closed trigger width glides on zero-overshoot `WIDTH = physical(0.42, 0)`.",
        ),
        Bilingual::new(
            "腾空飞入顶盖 (`FLY = physical(0.30, 0)`) 与跨组滑行高亮 (`GLIDE = physical(0.28, 0)`)：选中列表行时，文案从该行纵坐标以 `0.30s` 飞入顶盖（快于外壳收拢的 `0.34s`）；高亮胶囊以 `0.28s` 在选项间滑行。",
            "Lifted label flight (`FLY = physical(0.30, 0)`) travels slightly faster than the folding edge (`0.34s`), while the highlight pill glides across rows on `GLIDE = physical(0.28, 0)`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "闭合态通过隐藏测量探针实时测量当前选中项自然宽度，展开态取 `max(trigger_w, panel_width)`，支持左边缘 (`Start`) 或右边缘 (`End`) 锚定生长。",
        "Measures the natural closed trigger width via an invisible probe and expands to `max(trigger_w, panel_width)` anchored at `Start` or `End`.",
    )],
    performance: &[Bilingual::new(
        "展开或收拢途中自动提升至 `deferred` 顶层渲染，避免推挤下方文档流，静止闭合态则回归普通内联层。",
        "Elevates into a `deferred` layer while open or mid-flight so surrounding layout never shifts.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/morph-select/morph-select.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/morph-select/morph-select.tsx` & `.module.css`.",
    )],
};

pub struct MorphSelectStory {
    status: SharedString,
    timezone: SharedString,
}

impl MorphSelectStory {
    pub fn new() -> Self {
        Self {
            status: "in-progress".into(),
            timezone: "shanghai".into(),
        }
    }
}

impl Render for MorphSelectStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let status = self.status.clone();
        let timezone = self.timezone.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_start()
            .gap(Spacing::S8)
            .child(
                MorphSelect::new(
                    "story-morph-select-status",
                    locale.text(
                        "工单状态（紧凑无搜索 · 观察宽度自适应与文字腾空飞入）",
                        "Issue status (compact · observe width morph & lifted label flight)",
                    ),
                )
                .value(status)
                .panel_width(256.0)
                .options([
                    MorphSelectOption::new("backlog", locale.text("待规划 · Backlog", "Backlog"))
                        .icon(IconName::Clock)
                        .meta("14"),
                    MorphSelectOption::new(
                        "in-progress",
                        locale.text("研发进行中 · In Progress", "In Progress"),
                    )
                    .icon(IconName::Zap)
                    .meta("5"),
                    MorphSelectOption::new(
                        "in-review",
                        locale.text("代码评审中 · In Review", "In Review"),
                    )
                    .icon(IconName::Eye)
                    .meta("3"),
                    MorphSelectOption::new(
                        "shipped",
                        locale.text("已发布上线 · Shipped", "Shipped"),
                    )
                    .icon(IconName::Check)
                    .meta("42"),
                    MorphSelectOption::new(
                        "archived",
                        locale.text("已冻结归档 · Archived", "Archived"),
                    )
                    .disabled(true)
                    .meta("0"),
                ])
                .on_value_change(cx.listener(
                    |this, next: &SharedString, _, cx| {
                        this.status = next.clone();
                        cx.notify();
                    },
                )),
            )
            .child(
                MorphSelect::new(
                    "story-morph-select-timezone",
                    locale.text(
                        "分组时区（>8 项自动开启顶盖搜索栏）",
                        "Grouped timezone (>8 options auto-enables lid search)",
                    ),
                )
                .value(timezone)
                .searchable(MorphSearchable::Auto)
                .align(MorphSelectAlign::Start)
                .panel_width(292.0)
                .group(MorphSelectGroup::new(
                    locale.text("亚太地区 · Asia Pacific", "Asia Pacific"),
                    [
                        MorphSelectOption::new(
                            "shanghai",
                            locale.text("上海 · Shanghai", "Shanghai"),
                        )
                        .meta("UTC+8")
                        .keywords("china beijing cst"),
                        MorphSelectOption::new("tokyo", locale.text("东京 · Tokyo", "Tokyo"))
                            .meta("UTC+9")
                            .keywords("japan jst"),
                        MorphSelectOption::new(
                            "singapore",
                            locale.text("新加坡 · Singapore", "Singapore"),
                        )
                        .meta("UTC+8")
                        .keywords("sg sgt"),
                        MorphSelectOption::new("sydney", locale.text("悉尼 · Sydney", "Sydney"))
                            .meta("UTC+10")
                            .keywords("australia aest"),
                    ],
                ))
                .group(MorphSelectGroup::new(
                    locale.text("欧洲与中东 · Europe", "Europe"),
                    [
                        MorphSelectOption::new("zurich", locale.text("苏黎世 · Zurich", "Zurich"))
                            .meta("UTC+1")
                            .keywords("switzerland cet"),
                        MorphSelectOption::new("london", locale.text("伦敦 · London", "London"))
                            .meta("UTC+0")
                            .keywords("uk gmt"),
                        MorphSelectOption::new("berlin", locale.text("柏林 · Berlin", "Berlin"))
                            .meta("UTC+1")
                            .keywords("germany cet"),
                    ],
                ))
                .group(MorphSelectGroup::new(
                    locale.text("美洲 · Americas", "Americas"),
                    [
                        MorphSelectOption::new(
                            "sf",
                            locale.text("旧金山 · San Francisco", "San Francisco"),
                        )
                        .meta("UTC-8")
                        .keywords("usa california pst"),
                        MorphSelectOption::new("nyc", locale.text("纽约 · New York", "New York"))
                            .meta("UTC-5")
                            .keywords("usa est"),
                    ],
                ))
                .on_value_change(cx.listener(
                    |this, next: &SharedString, _, cx| {
                        this.timezone = next.clone();
                        cx.notify();
                    },
                )),
            );

        ComponentDocPage::new(&MORPH_SELECT_DOC, preview).into_any_element()
    }
}
