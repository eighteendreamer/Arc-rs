//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `scrub-input`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{ScrubInput, ScrubInputSize};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SCRUB_INPUT_DOC: ComponentDoc = ComponentDoc {
    id: "scrub-input",
    stage: "P4",
    registry_id: "scrub-input",
    name: Bilingual::new("拖拽搓动数值框 Scrub input", "Scrub input"),
    description: Bilingual::new(
        "面向属性检查器与参数面板的紧凑数值框：按住左侧标签水平拖拽即可搓动数值（按住 `Shift` 10 倍粗调、`Alt` 10 倍细调，并在顶部浮现 `×10` / `×0.1` 倍率胶囊；双击标签重置为 `reset_value`）；点击数字区可直接输入算术表达式（如 `(100-24)/2`、`12*2`）或附带单位（如 `50%`）；右侧单位按钮支持在多单位列表间循环翻转；越过 `min` / `max` 时背景外壳沿越界侧施加 `12px` 渐近橡胶拉伸，数值以 `0.5 * strain` 倾斜跟随并在释放时沿 `physical(0.34, 0)` 弹回。",
        "Compact inspector number field: drag the label sideways to scrub (`Shift` for 10× coarse, `Alt` for 10× fine with a floating multiplier pill; double-click to restore `reset_value`), or click in and type arithmetic expressions (`(100-24)/2`, `12*2`) and units (`50%`); cycle units with the trailing button; past `min`/`max` the background shell stretches with `12px` rubber-band resistance and springs home on `physical(0.34, 0)`.",
    ),
    preview_code: r#"ScrubInput::new("width-scrub", "W")
    .min(0.0)
    .max(400.0)
    .step(1.0)
    .reset_value(180.0)
    .value(width_val)
    .unit(width_unit.clone())
    .units(["px", "%", "rem"])
    .on_value_change(cx.listener(|this, next: &f64, _, cx| {
        this.width_val = *next;
        cx.notify();
    }))
    .on_unit_change(cx.listener(|this, u: &SharedString, _, cx| {
        this.width_unit = u.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "设计工具、着色器面板、3D 变换或布局检查器中的高频紧凑数值字段（如 `X`, `Y`, `W`, `H`, `Angle`, `Opacity`, `Radius`）。",
            "Dense property inspectors, shader panels, or layout controls (`X`, `Y`, `W`, `H`, `Angle`, `Opacity`, `Radius`).",
        ),
        Bilingual::new(
            "用户既需要按住手柄快速拖拽预览连续变化，又经常在框内直接心算输入 `(100-24)/2` 或切换 `px / % / rem` 单位的场景。",
            "When users alternate between fast pointer scrubbing and inline arithmetic expressions (`(100-24)/2`) or unit switching.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "常规表单中需要显式 `-` / `+` 步进按钮与里程表数字动画的独立字段——请改用 `NumberField`。",
            "Standalone form fields that benefit from explicit `-` / `+` stepper buttons and odometer digit wheels — use `NumberField`.",
        ),
        Bilingual::new(
            "带币种转换与账单格式的金额输入——请改用 `MoneyInput`。",
            "Currency and billing inputs — use `MoneyInput`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `ScrubInput::new(id, label)` 创建拖拽数值框，配置 `.min(...)`、`.max(...)`、`.step(...)`、`.units([...])`、`.reset_value(...)` 与 `.wrap(bool)`；当 `min` 与 `max` 均有限时，默认渲染内部比例填充条 (`track`)。",
        "Build with `ScrubInput::new(id, label)` and configure `.min(...)`, `.max(...)`, `.step(...)`, `.units([...])`, `.reset_value(...)`, and `.wrap(bool)`. The quiet progress fill track is enabled automatically when both `min` and `max` are finite.",
    ),
    usage_code: r#"use arc_ui::{ScrubInput, ScrubInputSize};

// 1. 角度循环模式 (wrap = true: 360° 自动环绕回 0°)
ScrubInput::new("angle", "∠")
    .min(0.0)
    .max(360.0)
    .wrap(true)
    .default_value(45.0)
    .reset_value(0.0)
    .unit("°")

// 2. 支持算术表达式与多单位循环的尺寸框
ScrubInput::new("padding", "P")
    .min(0.0)
    .max(128.0)
    .default_value(16.0)
    .units(["px", "rem", "%"])
    .size(ScrubInputSize::Sm)"#,
    api_props: &[
        ApiPropDoc {
            name: "label / icon",
            ty: "SharedString / Option<IconName>",
            default: "— / None",
            description: Bilingual::new(
                "左侧拖拽手柄显示的短标签（如 `\"W\"`, `\"X\"`, `\"Opacity\"`）或 `14px` 图标。",
                "Short text label (`\"W\"`, `\"X\"`, `\"Opacity\"`) or `14px` icon rendered in the left scrub handle.",
            ),
        },
        ApiPropDoc {
            name: "value / default_value / reset_value",
            ty: "Option<f64> / f64 / Option<f64>",
            default: "None / 0.0 / None",
            description: Bilingual::new(
                "受控当前值、非受控初始值与双击左侧标签时恢复的重置值。",
                "Controlled value, uncontrolled initial value, and double-click handle reset target.",
            ),
        },
        ApiPropDoc {
            name: "min / max / wrap / track",
            ty: "f64 / f64 / bool / Option<bool>",
            default: "-∞ / +∞ / false / Some(true)",
            description: Bilingual::new(
                "上下界、首尾环绕开关（如 `0°..360°`）与背景比例填充轨道开关。",
                "Bounds, wrap-around mode (e.g. `0°..360°`), and background proportion fill track.",
            ),
        },
        ApiPropDoc {
            name: "step / fine_step / coarse_step / pixels_per_step",
            ty: "f64 / f64 / f64 / f32",
            default: "1.0 / 0.1*step / 10*step / 2.0",
            description: Bilingual::new(
                "常规步进、`Alt` 精细步进、`Shift` 粗步进以及拖拽每步所需的像素位移。",
                "Normal step, `Alt` fine step, `Shift` coarse step, and pointer travel in pixels per step.",
            ),
        },
        ApiPropDoc {
            name: "unit / default_unit / units",
            ty: "Option<SharedString> / Vec<SharedString>",
            default: "None / []",
            description: Bilingual::new(
                "当前单位与可切换单位列表；提供多个单位时右侧单位变为可点击循环按钮，且支持在输入框内直接键入带单位的表达式（如 `50%`）。",
                "Active unit and allowed unit catalog; multiple units turn the trailing unit into a cycle button and allow typing unit suffixes (`50%`).",
            ),
        },
        ApiPropDoc {
            name: "size",
            ty: "ScrubInputSize (Sm | Md)",
            default: "ScrubInputSize::Md",
            description: Bilingual::new(
                "`Sm` (`30px` 高 / `9px` 圆角 / `text-xs`) 或 `Md` (`36px` 高 / `16px` 圆角 / `text-sm`)。",
                "`Sm` (`30px` height / `9px` radius) or `Md` (`36px` height / `16px` radius).",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_unit_change",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "数值改变（拖拽、按键、算术表达式提交、双击重置）或单位切换时的回调。",
                "Invoked whenever the value or unit changes.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown (Shift / Alt)",
            action: Bilingual::new(
                "按 `step`（按住 `Shift` 为 `coarse_step` 网格对齐，按住 `Alt` 为 `fine_step`）步进。",
                "Steps by `step` (`coarse_step` grid-snapped with `Shift`, `fine_step` with `Alt`).",
            ),
        },
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new(
                "解析并计算输入的四则运算表达式（支持 `+ - * / ()` 及单位后缀）；若语法非法则闪烁红色边框并抖动回退。",
                "Evaluates typed arithmetic expressions (`+ - * / ()` and unit suffixes) or flashes danger red on invalid syntax.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "拖拽途中按下取消本次搓动并恢复起始值；编辑途中按下放弃草稿修改。",
                "Cancels an active scrub and restores the starting value, or reverts an unsubmitted text draft.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "主控声明 `Role::SpinButton`，可循环的单位按钮声明 `\"Unit: <unit>. Change unit\"` 无障碍标签。",
            "Control exposes `Role::SpinButton` and cycleable unit buttons expose `\"Unit: <unit>. Change unit\"`.",
        ),
        Bilingual::new(
            "减弱动画模式下，越界外壳橡胶拉伸、比例轨道弹簧与单位翻转均省去位移。",
            "Under `prefers-reduced-motion`, shell rubber strain, track fill springs, and unit flips skip motion travel.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "分离式外壳越界拉伸 (`strain`, `shell`, `lean`)：背景外壳 `.shell` 为独立图层，越过 `min` / `max` 时沿越界侧施加 `STRAIN = 12px` 渐近橡胶延伸（内部文字仅以 `0.5 * strain` 轻柔倾斜而不发生形变拉伸），释放后沿 `settle = physical(0.34, 0)` 弹回。",
            "Decoupled shell rubber strain (`STRAIN = 12px`): the background `.shell` stretches toward the limit while the text body leans by `0.5 * strain` without distorting glyph proportions, springing back on `physical(0.34, 0)`.",
        ),
        Bilingual::new(
            "轨道填充与单位翻转：进度填充在拖拽时 `1:1` 紧随指针，在键入或步进时沿 `spring.smooth` 滑行；切换单位时新单位自 `y = +6px`、`blur(2px) -> 0` 升起。",
            "Track fill tracks 1:1 during scrubs and glides on `spring.smooth` for typed/stepped edits; unit cycling flips labels across `±6px`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "默认紧凑宽度 `148px`（可通过 `.width(px(...))` 自由定制以放入双列或四列检查器网格）。",
        "Defaults to a compact `148px` inspector width (customizable via `.width(px(...))` for 2-up or 4-up property grids).",
    )],
    performance: &[Bilingual::new(
        "内置零依赖递归下降四则运算解析器 `evaluate_scrub_expression`；累计越界行程限制在 `OVERSHOOT_CAP = 90px`，确保反向回拖时无需漫长空行程即可立即响应。",
        "Includes a zero-allocation recursive-descent arithmetic evaluator and caps stored overshoot at `90px` so reversing a scrub responds immediately.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/scrub-input/scrub-input.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/scrub-input/scrub-input.tsx` & `.module.css`.",
    )],
};

pub struct ScrubInputStory {
    width_val: f64,
    width_unit: SharedString,
    opacity_val: f64,
    angle_val: f64,
    radius_sm: f64,
}

impl ScrubInputStory {
    pub fn new() -> Self {
        Self {
            width_val: 180.0,
            width_unit: "px".into(),
            opacity_val: 84.0,
            angle_val: 45.0,
            radius_sm: 12.0,
        }
    }
}

impl Render for ScrubInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let width_val = self.width_val;
        let width_unit = self.width_unit.clone();
        let opacity_val = self.opacity_val;
        let angle_val = self.angle_val;
        let radius_sm = self.radius_sm;

        let caption = |text: &'static str| {
            div()
                .text_size(Typography::TEXT_XS)
                .text_color(colors.text_muted)
                .child(text)
        };

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(caption(locale.text(
                "提示：按住左侧字母（W / Opacity / ∠ / R）左右拖拽；按住 Shift 粗调（×10）、Alt 细调（×0.1）；双击字母重置；也可以点击数字输入 (100-24)/2 或 50% 按回车计算。",
                "Tip: drag the left label (W / Opacity / ∠ / R) sideways; hold Shift (×10) or Alt (×0.1); double-click label to reset; or click in and type (100-24)/2 or 50% + Enter.",
            )))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S4)
                    .child(
                        ScrubInput::new("story-scrub-width", "W")
                            .width(px(156.0))
                            .min(0.0)
                            .max(400.0)
                            .step(1.0)
                            .reset_value(180.0)
                            .value(width_val)
                            .unit(width_unit)
                            .units(["px", "%", "rem"])
                            .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                                this.width_val = *next;
                                cx.notify();
                            }))
                            .on_unit_change(cx.listener(|this, u: &SharedString, _, cx| {
                                this.width_unit = u.clone();
                                cx.notify();
                            })),
                    )
                    .child(
                        ScrubInput::new("story-scrub-opacity", "Opacity")
                            .width(px(172.0))
                            .min(0.0)
                            .max(100.0)
                            .step(1.0)
                            .reset_value(100.0)
                            .value(opacity_val)
                            .unit("%")
                            .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                                this.opacity_val = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        ScrubInput::new("story-scrub-angle", "∠")
                            .width(px(144.0))
                            .min(0.0)
                            .max(360.0)
                            .step(1.0)
                            .wrap(true)
                            .track(false)
                            .reset_value(0.0)
                            .value(angle_val)
                            .unit("°")
                            .units(["°", "deg"])
                            .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                                this.angle_val = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        ScrubInput::new("story-scrub-radius-sm", "R")
                            .width(px(136.0))
                            .size(ScrubInputSize::Sm)
                            .min(0.0)
                            .max(64.0)
                            .step(0.5)
                            .reset_value(12.0)
                            .value(radius_sm)
                            .unit("px")
                            .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                                this.radius_sm = *next;
                                cx.notify();
                            })),
                    ),
            );

        ComponentDocPage::new(&SCRUB_INPUT_DOC, preview).into_any_element()
    }
}
