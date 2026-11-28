//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `select`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Select, SelectOption};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SELECT_DOC: ComponentDoc = ComponentDoc {
    id: "select",
    stage: "P4",
    registry_id: "select",
    name: Bilingual::new("下拉选择器 Select", "Select"),
    description: Bilingual::new(
        "单值下拉选择器：触发器保持 44px 稳定几何尺寸（仅通过颜色反馈按压，确保锚定菜单定位零抖动）；切换选中项时，显示文本按列表先后方向执行垂直翻转滚入（`valueRoll`：后项自 `+0.35em` 升起、前项自 `-0.35em` 落下，伴随 `4px -> 0px` 清晰化与旧值 `-0.3em` 退场）；右侧尖角沿 `spring.snappy` 旋转 `180°`；浮层面板沿 `ease.enter (240ms)` 自 `-6px` 展开，选中项右侧勾选图标延迟 `40ms` 从 `scale(0.6)` 浮现。",
        "Single-value dropdown select: 44px trigger with colour-only press feedback so the anchored listbox measures a still rect; changing values rolls the visible label in the list direction (`±0.35em` enter over `240ms` with `4px` blur sharpen, `-0.3em` exit over `160ms`), rotates the chevron `180°` on `spring.snappy`, and reveals the checkmark after a `40ms` delay.",
    ),
    preview_code: r#"Select::new("region-select", "部署区域")
    .description("工作负载与持久化卷将调度至所选区域。")
    .placeholder("选择区域")
    .value(selected_region.clone())
    .options([
        SelectOption::new("ap-east", "亚太东部 · 东京 (ap-east-1)"),
        SelectOption::new("eu-central", "欧洲中部 · 法兰克福 (eu-central-1)"),
        SelectOption::new("us-west", "北美西部 · 俄勒冈 (us-west-2)"),
        SelectOption::new("sa-east", "南美东部 · 圣保罗 (sa-east-1)").disabled(true),
    ])
    .on_value_change(cx.listener(|this, next, _, cx| {
        this.region = next.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "表单中从 4–12 个互斥预设项里选取单一值（如部署区域、时区、模型版本或权限角色）。",
            "Choosing one value from 4–12 mutually exclusive options in forms or settings.",
        ),
        Bilingual::new(
            "界面空间受限、无法像 `SegmentedControl` 或 `RadioCards` 那样将所有选项直接平铺展开时。",
            "When horizontal space is too tight to lay out all choices inline like `SegmentedControl` or `RadioCards`.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "选项超过 15 个且需要拼音/关键词搜索过滤——请改用 `Combobox`。",
            "Long lists (>15 options) that benefit from type-ahead filtering — use `Combobox`.",
        ),
        Bilingual::new(
            "需要同时选择多个标签项——请改用 `MultiSelect`。",
            "Selecting multiple values at once — use `MultiSelect`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `Select::new(id, label)` 创建选择器，链式传入 `.options(...)`、`.placeholder(...)` 与 `.description(...)`；既可通过 `.default_value(...)` 非受控运行，也可通过 `.value(...)` + `.on_value_change(...)` 受控联动。",
        "Build with `Select::new(id, label)` and attach `.options(...)`, `.placeholder(...)`, and `.description(...)`. Supports both uncontrolled (`.default_value(...)`) and controlled (`.value(...)` + `.on_value_change(...)`) modes.",
    ),
    usage_code: r#"use arc_ui::{Select, SelectOption};

Select::new("model-tier", "推理引擎")
    .placeholder("选择推理档位")
    .default_value("balanced")
    .options([
        SelectOption::new("fast", "Flash · 低延迟实时响应"),
        SelectOption::new("balanced", "Pro · 均衡推理与代码生成"),
        SelectOption::new("deep", "Ultra · 深度多步规划"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "字段上方显示的表单标签（`text-sm`, `font-medium`），同时作为无障碍名称。",
                "Field label rendered above the trigger (`text-sm`, `font-medium`) and wired as accessible name.",
            ),
        },
        ApiPropDoc {
            name: "description",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "触发器下方显示的辅助说明文字（`text-xs`, `text_muted`）。",
                "Optional helper caption rendered beneath the trigger.",
            ),
        },
        ApiPropDoc {
            name: "placeholder",
            ty: "SharedString",
            default: "\"Select an option\"",
            description: Bilingual::new(
                "未选中任何值时的静音色占位文案。",
                "Muted placeholder copy shown when no option is selected.",
            ),
        },
        ApiPropDoc {
            name: "options",
            ty: "Vec<SelectOption>",
            default: "[]",
            description: Bilingual::new(
                "选项集合，每项包含 `value`、`label` 与可选的 `.disabled(true)`。",
                "List of options (`value`, `label`, and optional `.disabled(true)`).",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "受控当前值或非受控初始默认值；索引变化时自动触发方向性 `valueRoll` 滚轮动画。",
                "Controlled current value or uncontrolled initial value; index changes trigger the directional `valueRoll` animation.",
            ),
        },
        ApiPropDoc {
            name: "disabled",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "禁用整个触发器（50% 不透明度，禁止展开下拉列表）。",
                "Disables the trigger at 50% opacity and prevents opening the menu.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "用户通过点击或键盘选中新选项时触发。",
                "Invoked when the user commits a new option via click or keyboard.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "在浮层列表中循环高亮下一个/上一个可用选项（自动跳过禁用项）。",
                "Cycles highlight to the next or previous enabled option, skipping disabled items.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "直接跳至首个或末尾可用选项。",
                "Jumps highlight to the first or last enabled option.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "确认选中当前高亮项、触发方向性文本滚轮并关闭浮层。",
                "Commits the highlighted option, triggers the directional value roll, and closes the listbox.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "关闭下拉浮层并保持原选中值不变。",
                "Closes the floating listbox without changing the selected value.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "浮层声明 `Role::ListBox`，每个选项声明 `Role::ListBoxOption` 与 `aria_label`；触发器绑定顶栏 `label` 作为无障碍标签。",
            "Floating content exposes `Role::ListBox` with `Role::ListBoxOption` items; the trigger binds `label` as its accessibility label.",
        ),
        Bilingual::new(
            "减弱动画模式下，`valueRoll` 自动切换为 `valueFade`（`120ms` 纯透明度交叉淡入），浮层与勾选指示器省去位移与缩放。",
            "Under `prefers-reduced-motion`, `valueRoll` switches to `valueFade` (`120ms` opacity crossfade) and menu/indicator skip travel and scale.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "方向性文本滚轮 (`valueRoll`)：选向列表后方时 `direction = +1`，新值自 `+0.35em (4.9px)` 沿 `duration.standard (240ms)` + `ease.enter` 升起并从 `blur.soft (4px)` 变清晰，旧值沿 `duration.fast (160ms)` + `ease.standard` 向 `-0.3em (-4.2px)` 退场；选向列表前方时方向反转。",
            "Directional `valueRoll`: moving down the list (`direction = +1`) lifts the new label from `+0.35em` over `240ms` (`ease.enter`) with `4px` blur sharpen while the previous label exits toward `-0.3em` over `160ms`; moving up reverses direction.",
        ),
        Bilingual::new(
            "尖角与浮层：`ChevronDown` 沿 `spring.snappy` 旋转 `0° ↔ 180°`；浮层沿 `ArcPresence`（`240ms` `ease.enter` 入场 / `120ms` `ease.standard` 退场）自 `-6px` 展开；选中项对勾延迟 `40ms` 执行 `indicator-in`（`scale 0.6 -> 1.0`）。",
            "Chevron & menu: chevron rotates `0° ↔ 180°` on `spring.snappy`; listbox enters over `240ms` (`ease.enter`) from `-6px` and exits over `120ms`; checkmark plays `indicator-in` after a `40ms` delay.",
        ),
    ],
    responsive: &[Bilingual::new(
        "默认撑满父容器宽度（或通过 `.width(px(...))` 指定固定宽度），浮层严格对齐触发器等宽并在超长文案时单行省略号截断。",
        "Expands to container width (or fixed `.width(px(...))`); floating listbox matches trigger width and truncates overflowing labels with an ellipsis.",
    )],
    performance: &[Bilingual::new(
        "触发器按压仅改变颜色而不做 `scale` 缩放，确保锚定浮层测量的触发器边界框始终静止；仅在文本滚轮或开合过渡期内请求动画帧。",
        "Trigger press feedback is colour-only (never scaled) so the anchored listbox measures a still box; animation frames run only during value-roll or open/close transitions.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/select/select.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/select/select.tsx` & `.module.css`.",
    )],
};

pub struct SelectStory {
    region: SharedString,
    model: SharedString,
}

impl SelectStory {
    pub fn new() -> Self {
        Self {
            region: "ap-east".into(),
            model: "".into(),
        }
    }
}

impl Render for SelectStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let region = self.region.clone();
        let model = self.model.clone();

        let quick_switcher = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2)
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(locale.text(
                        "快速切换观察方向性文本滚轮 (valueRoll)：",
                        "Quick-switch to observe directional valueRoll:",
                    )),
            )
            .children(
                [
                    ("ap-east", locale.text("① 东京", "1. Tokyo")),
                    ("eu-central", locale.text("② 法兰克福", "2. Frankfurt")),
                    ("us-west", locale.text("③ 俄勒冈", "3. Oregon")),
                ]
                .into_iter()
                .map(|(val, label)| {
                    let active = region.as_ref() == val;
                    div()
                        .id(SharedString::from(format!("select-quick-{val}")))
                        .px(Spacing::S3)
                        .py(Spacing::S1)
                        .rounded(Radii::PILL)
                        .border_1()
                        .border_color(if active { colors.accent } else { colors.border })
                        .bg(if active {
                            colors.accent_subtle
                        } else {
                            colors.surface
                        })
                        .text_size(Typography::TEXT_XS)
                        .text_color(if active {
                            colors.accent_strong
                        } else {
                            colors.text_secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.region = val.into();
                            cx.notify();
                        }))
                        .child(label)
                }),
            );

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(quick_switcher)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(Spacing::S5)
                    .child(
                        div().w(px(280.0)).child(
                            Select::new(
                                "story-select-region",
                                locale.text("部署区域", "Deployment region"),
                            )
                            .description(locale.text(
                                "工作负载与持久化卷将调度至所选区域。",
                                "Workloads and persistent volumes will be scheduled in this region.",
                            ))
                            .placeholder(locale.text("选择区域", "Select a region"))
                            .value(region)
                            .options([
                                SelectOption::new(
                                    "ap-east",
                                    locale.text(
                                        "亚太东部 · 东京 (ap-east-1)",
                                        "Asia Pacific · Tokyo (ap-east-1)",
                                    ),
                                ),
                                SelectOption::new(
                                    "eu-central",
                                    locale.text(
                                        "欧洲中部 · 法兰克福 (eu-central-1)",
                                        "Europe · Frankfurt (eu-central-1)",
                                    ),
                                ),
                                SelectOption::new(
                                    "us-west",
                                    locale.text(
                                        "北美西部 · 俄勒冈 (us-west-2)",
                                        "US West · Oregon (us-west-2)",
                                    ),
                                ),
                                SelectOption::new(
                                    "sa-east",
                                    locale.text(
                                        "南美东部 · 圣保罗（维护中）",
                                        "South America · São Paulo (Maintenance)",
                                    ),
                                )
                                .disabled(true),
                            ])
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.region = next.clone();
                                cx.notify();
                            })),
                        ),
                    )
                    .child(
                        div().w(px(280.0)).child(
                            Select::new(
                                "story-select-model",
                                locale.text("推理引擎档位", "Inference tier"),
                            )
                            .description(locale.text(
                                "支持占位态起始与键盘 ↑ / ↓ / Enter 选择。",
                                "Starts from placeholder state; supports keyboard ArrowUp/Down/Enter.",
                            ))
                            .placeholder(locale.text("选择推理档位…", "Choose an inference tier…"))
                            .value(model)
                            .options([
                                SelectOption::new(
                                    "flash",
                                    locale.text("Flash · 极速低延迟", "Flash · Low-latency stream"),
                                ),
                                SelectOption::new(
                                    "pro",
                                    locale.text("Pro · 均衡代码与工具调用", "Pro · Balanced coding & tools"),
                                ),
                                SelectOption::new(
                                    "ultra",
                                    locale.text("Ultra · 深度多步规划", "Ultra · Deep multi-step reasoning"),
                                ),
                            ])
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.model = next.clone();
                                cx.notify();
                            })),
                        ),
                    )
                    .child(
                        div().w(px(220.0)).child(
                            Select::new(
                                "story-select-disabled",
                                locale.text("只读锁定区域", "Lockedcompliance zone"),
                            )
                            .description(locale.text("禁用状态示例", "Disabled state example"))
                            .default_value("locked")
                            .disabled(true)
                            .options([SelectOption::new(
                                "locked",
                                locale.text("主权隔离区 (gov-1)", "Sovereign enclave (gov-1)"),
                            )]),
                        ),
                    ),
            );

        ComponentDocPage::new(&SELECT_DOC, preview).into_any_element()
    }
}
