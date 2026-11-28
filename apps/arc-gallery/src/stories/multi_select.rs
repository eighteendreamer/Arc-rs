//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `multi-select`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{MultiSelect, MultiSelectOption};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const MULTI_SELECT_DOC: ComponentDoc = ComponentDoc {
    id: "multi-select",
    stage: "P4",
    registry_id: "multi-select",
    name: Bilingual::new("多选标签选择器 Multi-select", "Multi-select"),
    description: Bilingual::new(
        "多值下拉标签选择器：每枚选中胶囊都位于一个宽度沿 `spring.smooth` 伸缩的裁剪槽位中，使相邻胶囊平滑随行而不重叠；超出 `max_visible`（默认 2 项）的选中数汇聚为 `+N` 胶囊，数字随增减方向沿 `±0.5em` 垂直滚动；已选状态下尖角左移 `26px` 为 `22×22px` 清空按钮预留固定空间；下拉列表中每项的勾选图标沿 `pathLength: 0 ↔ 1` 矢量绘制与回缩。",
        "Multi-value dropdown selector: each chip sits inside a slot whose width opens and collapses on `spring.smooth` so neighbours travel smoothly without overlap; selections beyond `max_visible` (default 2) collapse into a `+N` pill whose count rolls directionally by `±0.5em`; option checkmarks draw and retract their vector stroke via `pathLength: 0 ↔ 1`.",
    ),
    preview_code: r#"MultiSelect::new("stack-multi-select", "启用渲染特性")
    .description("前 2 项展示为胶囊，其余合并为方向滚动的 +N 计数。")
    .placeholder("选择特性…")
    .max_visible(2)
    .value(selected_features.clone())
    .options([
        MultiSelectOption::new("flip", "FLIP 共享布局"),
        MultiSelectOption::new("spring", "临界阻尼弹簧"),
        MultiSelectOption::new("path", "SVG 路径截断"),
        MultiSelectOption::new("blur", "高斯模糊降级"),
    ])
    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
        this.features = next.to_vec();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "从预定义集合中选择 0 到多个属性标签（如筛选分类、权限角色、开启的引擎特性或通知渠道），同时要求触发器保持单行固定高度。",
            "Picking zero or more tags from a fixed catalog (filters, roles, feature flags, notification channels) while keeping a compact single-row trigger height.",
        ),
        Bilingual::new(
            "需要通过 `+N` 自动收拢超出项、避免多选胶囊把表单撑成多行时。",
            "When selections beyond a threshold should collapse into a `+N` counter instead of wrapping across multiple rows.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "允许用户自由输入自定义新标签——请改用 `TagInput`。",
            "When users can type and mint arbitrary free-form tags — use `TagInput`.",
        ),
        Bilingual::new(
            "所有选项数量很少（≤ 5 个）且应当直接平铺在画布上一键切换——请改用 `ChipGroup` 或 `ToggleGroup`。",
            "Small sets (≤ 5 items) that should remain visible inline — use `ChipGroup` or `ToggleGroup`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `MultiSelect::new(id, label)` 创建多选器，使用 `.max_visible(n)` 控制触发器内直接展示的胶囊上限；支持 `.default_value([...])` 非受控与 `.value([...])` + `.on_value_change(...)` 受控联动。",
        "Create with `MultiSelect::new(id, label)` and configure `.max_visible(n)` to cap visible chips before the `+N` pill appears. Supports both uncontrolled and controlled modes.",
    ),
    usage_code: r#"use arc_ui::{MultiSelect, MultiSelectOption};

MultiSelect::new("channels", "告警投递渠道")
    .placeholder("选择投递渠道")
    .max_visible(2)
    .default_value(["webhook", "slack"])
    .options([
        MultiSelectOption::new("webhook", "HTTP Webhook"),
        MultiSelectOption::new("slack", "Slack 频道"),
        MultiSelectOption::new("pagerduty", "PagerDuty 值班"),
        MultiSelectOption::new("sms", "短信网关（维护中）").disabled(true),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "字段顶部标签与无障碍名称。",
                "Field label rendered above the trigger and wired as accessible name.",
            ),
        },
        ApiPropDoc {
            name: "options",
            ty: "Vec<MultiSelectOption>",
            default: "[]",
            description: Bilingual::new(
                "多选候选项集合（`value`、`label`、`.disabled(bool)`）。",
                "Selectable options (`value`, `label`, and `.disabled(bool)`).",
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
            name: "max_visible",
            ty: "usize",
            default: "2",
            description: Bilingual::new(
                "触发器内直接渲染的胶囊数量上限，超出部分聚合为 `+N` 胶囊。",
                "Maximum number of individual chips shown in the trigger before collapsing remaining items into `+N`.",
            ),
        },
        ApiPropDoc {
            name: "placeholder / description",
            ty: "SharedString / Option<SharedString>",
            default: "\"Select options\" / None",
            description: Bilingual::new(
                "空选时的绝对定位静音占位符与底部辅助说明。",
                "Out-of-flow placeholder copy when empty, and optional bottom helper caption.",
            ),
        },
        ApiPropDoc {
            name: "disabled",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "禁用整个触发器（50% 不透明度）。",
                "Disables the trigger at 50% opacity.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&[SharedString], &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "勾选、取消勾选或点击清空按钮后回传最新的选中值切片。",
                "Invoked with the updated selection slice whenever options are toggled or cleared.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "打开菜单并在可用候选项间循环移动高亮（自动跳过禁用项）。",
                "Opens the menu and cycles highlight across enabled options.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "菜单关闭时展开浮层；菜单打开且有高亮项时切换该项的选中状态（不关闭菜单以便连续多选）。",
                "Opens the menu when closed, or toggles the highlighted option while keeping the menu open for multi-picking.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "关闭下拉菜单并清空高亮记忆。",
                "Closes the floating menu and resets the active highlight.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "浮层声明 `Role::ListBox`，选项声明 `Role::ListBoxOption`；清空按钮声明 `\"Clear selections\"` 无障碍名称。",
            "Menu exposes `Role::ListBox` with `Role::ListBoxOption` items; clear button carries `\"Clear selections\"`.",
        ),
        Bilingual::new(
            "减弱动画模式下，胶囊槽位宽度瞬切，`+N` 数字滚动与勾选图标切换为 `120ms` 透明度过渡。",
            "Under `prefers-reduced-motion`, chip slots resize immediately and both `+N` rolls and checkmarks use `120ms` opacity fades.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "胶囊槽位弹簧 (`slot` + `chip`)：外层槽位宽度沿 `spring.smooth (0.40s, bounce 0)` 打开与收拢，内层胶囊保持自然宽度（绝不在飞行途中重新截断省略号）并配合 `BlurFallback::soft` 清晰化。",
            "Chip slot spring (`slot` + `chip`): outer slot width opens and collapses on `spring.smooth` while the inner chip keeps its natural width so labels never re-truncate mid-flight.",
        ),
        Bilingual::new(
            "方向性 `+N` 滚轮与手绘勾选：溢出数量增加时新数字自 `+0.5em (6px)` 升起、减少时自 `-0.5em` 落下；列表项勾选沿 `PolylinePath::slice(0.0, pathLength)` 在 `240ms` (`ease.enter`) 内从左至右手绘完成，取消时 `120ms` 回缩。",
            "Directional `+N` count roll & drawn check: overflow count rolls by `±0.5em` (`6px`) based on count delta; option checkmarks draw via `PolylinePath::slice` over `240ms` (`ease.enter`) and retract over `120ms`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "单枚胶囊最大宽度限制为 `9rem (144px)` 并自动单行省略；触发器悬停或展开时，内部胶囊底色自 `surface_muted` 反转为 `surface` 以维持层次对比。",
        "Individual chips cap at `9rem (144px)` with ellipsis truncation and invert from `surface_muted` to `surface` when the trigger is hovered or open.",
    )],
    performance: &[Bilingual::new(
        "占位符采用绝对定位脱离文档流，确保首枚胶囊从左侧边缘平滑撑开；仅在槽位伸缩或数字滚动过渡期内请求动画帧。",
        "Placeholder sits out-of-flow so the first chip opens cleanly from the leading edge; animation frames run only during active transitions.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/multi-select/multi-select.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/multi-select/multi-select.tsx` & `.module.css`.",
    )],
};

pub struct MultiSelectStory {
    features: Vec<SharedString>,
    channels: Vec<SharedString>,
}

impl MultiSelectStory {
    pub fn new() -> Self {
        Self {
            features: vec!["flip".into(), "spring".into(), "path".into()],
            channels: Vec::new(),
        }
    }
}

impl Render for MultiSelectStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let features = self.features.clone();
        let channels = self.channels.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(Spacing::S5)
            .child(
                div().w(px(320.0)).child(
                    MultiSelect::new(
                        "story-multi-select-features",
                        locale.text("启用动效引擎特性", "Enabled motion capabilities"),
                    )
                    .description(locale.text(
                        "最多展示 2 枚胶囊，继续勾选观察 +N 溢出计数垂直滚动与手绘勾选动画。",
                        "Shows up to 2 chips; toggle more items to observe the +N count roll and drawn checkmarks.",
                    ))
                    .placeholder(locale.text("选择动效特性…", "Select capabilities…"))
                    .max_visible(2)
                    .value(features)
                    .options([
                        MultiSelectOption::new(
                            "flip",
                            locale.text("FLIP 共享布局", "FLIP shared layout"),
                        ),
                        MultiSelectOption::new(
                            "spring",
                            locale.text("临界阻尼弹簧", "Critically damped spring"),
                        ),
                        MultiSelectOption::new(
                            "path",
                            locale.text("SVG 路径截断", "SVG pathLength slicing"),
                        ),
                        MultiSelectOption::new(
                            "blur",
                            locale.text("模糊降级补偿", "Blur fallback curve"),
                        ),
                        MultiSelectOption::new(
                            "rubber",
                            locale.text("渐近橡胶越界", "Asymptotic rubber-band"),
                        ),
                        MultiSelectOption::new(
                            "webgl",
                            locale.text("外部 WebGL 管线（未启用）", "External WebGL pipeline (off)"),
                        )
                        .disabled(true),
                    ])
                    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.features = next.to_vec();
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().w(px(320.0)).child(
                    MultiSelect::new(
                        "story-multi-select-channels",
                        locale.text("告警投递渠道", "Alert delivery channels"),
                    )
                    .description(locale.text(
                        "空选起始（max_visible = 3），观察首枚胶囊从左边缘平滑撑开槽位。",
                        "Starts empty (max_visible = 3); watch the first chip open its slot from the leading edge.",
                    ))
                    .placeholder(locale.text("选择投递渠道…", "Choose delivery channels…"))
                    .max_visible(3)
                    .value(channels)
                    .options([
                        MultiSelectOption::new("webhook", "HTTP Webhook"),
                        MultiSelectOption::new("slack", "Slack #ops-alerts"),
                        MultiSelectOption::new("pagerduty", "PagerDuty On-Call"),
                        MultiSelectOption::new("email", "SMTP Digest"),
                    ])
                    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.channels = next.to_vec();
                        cx.notify();
                    })),
                ),
            );

        ComponentDocPage::new(&MULTI_SELECT_DOC, preview).into_any_element()
    }
}
