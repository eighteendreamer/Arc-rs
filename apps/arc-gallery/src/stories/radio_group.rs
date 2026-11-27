//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `radio-group`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{RadioGroup, RadioOption};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const RADIO_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "radio-group",
    stage: "P2",
    registry_id: "radio-group",
    name: Bilingual::new("单选框组 Radio group", "Radio group"),
    description: Bilingual::new(
        "单枚选中高亮边框在选项行间沿 `spring.morph` 物理滑行，同时新选项圆点弹性弹出、按压时预览淡淡的 22% 占位圆点。",
        "Vertical radio list where one selection highlight glides smoothly from row to row on `spring.morph` while the active dot springs in.",
    ),
    preview_code: r#"RadioGroup::new("plan-radio", "计费周期")
    .value(self.plan.clone())
    .options([
        RadioOption::new("monthly", "按月计费").description("随时可取消，灵活试用"),
        RadioOption::new("yearly", "按年计费").description("立省 20%，含优先支持"),
    ])
    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
        this.plan = next.clone();
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "2–5 个互斥选项，且每项需要配简短说明文案帮助用户做决定时。",
        "2–5 mutually exclusive options where short descriptions aid decision making.",
    )],
    when_not_to_use: &[
        Bilingual::new(
            "需要展示价格、图标与丰富网格排版——应使用 Radio cards。",
            "Rich multi-column cards with icons and prices — use Radio cards.",
        ),
        Bilingual::new(
            "选项超过 6 个——应使用 Select 或 Combobox。",
            "More than 6 options — use Select or Combobox.",
        ),
    ],
    usage_intro: Bilingual::new(
        "传入组标题与 `RadioOption` 列表；支持受控 `.value(...)` 与非受控 `.default_value(...)`。",
        "Provide a group legend and `RadioOption` items; works in both controlled and uncontrolled modes.",
    ),
    usage_code: r#"use arc_ui::{RadioGroup, RadioOption};

RadioGroup::new("notify-mode", "通知频率")
    .default_value("instant")
    .options([
        RadioOption::new("instant", "实时推送"),
        RadioOption::new("digest", "每日摘要"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "RadioGroup::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "元素 ID 与组标题。",
                "Element ID and visible group legend.",
            ),
        },
        ApiPropDoc {
            name: ".options(iter)",
            ty: "Vec<RadioOption>",
            default: "[]",
            description: Bilingual::new(
                "单选项列表（含 `value`、`label`、`description`、`disabled`）。",
                "Option rows with value, label, optional description, and disabled flag.",
            ),
        },
        ApiPropDoc {
            name: ".value / .default_value",
            ty: "SharedString",
            default: "首可用项",
            description: Bilingual::new(
                "受控或非受控当前选中值。",
                "Controlled or uncontrolled active value.",
            ),
        },
        ApiPropDoc {
            name: ".on_value_change(fn)",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new("选项变更回调。", "Called when selection changes."),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在可用选项间循环切换选中项并驱动高亮滑行。",
                "Cycles selection across enabled rows with highlight glide.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "快速跳转至首项或末项。",
                "Jumps to the first or last enabled option.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "复用 `gpui_kit::base::RadioGroup` + `BaseRadio`，暴露 `Role::RadioGroup`、`Role::RadioButton` 与 `set_position`。",
        "Built on `gpui_kit::base::RadioGroup` + `BaseRadio` exposing `Role::RadioGroup` and `Role::RadioButton`.",
    )],
    motion: &[
        Bilingual::new(
            "单枚选中高亮框（`control_on` 描边 + 5% 柔底色）通过 `sample_shared_layout` + `motion.spring.morph` 在列表行间物理滑行。",
            "One selection highlight frame glides between rows via `sample_shared_layout` (`motion.spring.morph`).",
        ),
        Bilingual::new(
            "17×17 单选圆圈按压时独立微缩至 `0.88` 并预览 22% 占位圆点，松手后 7×7 实心圆点沿 `snappy` 弹出。",
            "Pressing dips only the 17×17 mark to `0.88` with a 22% preview dot before the 7×7 dot springs in.",
        ),
    ],
    responsive: &[Bilingual::new(
        "列表自适应父容器全宽，行内说明自动换行，高亮框实时贴合任意行高。",
        "Full-width stacked rows with wrapping copy; highlight automatically matches any row height.",
    )],
    performance: &[Bilingual::new(
        "单层背景 Canvas 绘制滑行高亮，每行仅在切换或按压时请求动画帧。",
        "Single backdrop canvas paints the travelling highlight with zero idle frame requests.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/radio-group/radio-group.tsx`；点击切换与 Role::RadioButton 已通过单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/radio-group/radio-group.tsx`; click selection and AccessKit role are unit-tested.",
    )],
};

pub struct RadioGroupStory {
    selected: SharedString,
}

impl RadioGroupStory {
    pub fn new() -> Self {
        Self {
            selected: "balanced".into(),
        }
    }
}

impl Render for RadioGroupStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div().max_w(px(420.0)).child(
                    RadioGroup::new(
                        "story-radio-group",
                        locale.text("推理模式", "Inference Profile"),
                    )
                    .value(self.selected.clone())
                    .options([
                        RadioOption::new("fast", locale.text("极速响应", "Fast")).description(
                            locale.text(
                                "优先极低首字延迟，适合实时补全。",
                                "Lowest first-token latency for live edits.",
                            ),
                        ),
                        RadioOption::new("balanced", locale.text("均衡模式", "Balanced"))
                            .description(locale.text(
                                "速度与推理质量兼顾，默认推荐。",
                                "Balanced speed and reasoning quality.",
                            )),
                        RadioOption::new("deep", locale.text("深度思考", "Deep Reasoning"))
                            .description(locale.text(
                                "复杂架构与多步排错场景，耗时略长。",
                                "Extended thinking for multi-step debugging.",
                            )),
                        RadioOption::new(
                            "enterprise",
                            locale.text("专属集群（未开通）", "Dedicated Cluster (Unavailable)"),
                        )
                        .disabled(true),
                    ])
                    .on_value_change(cx.listener(
                        |this, v: &SharedString, _, cx| {
                            this.selected = v.clone();
                            cx.notify();
                        },
                    )),
                ),
            );

        ComponentDocPage::new(&RADIO_GROUP_DOC, preview)
    }
}
