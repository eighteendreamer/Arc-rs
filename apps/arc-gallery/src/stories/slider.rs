//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `slider`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{Slider, SliderMark, SliderValue};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SLIDER_DOC: ComponentDoc = ComponentDoc {
    id: "slider",
    stage: "P4",
    registry_id: "slider",
    name: Bilingual::new("滑块 Slider", "Slider"),
    description: Bilingual::new(
        "单值或区间滑块：拇指 1:1 跟随指针、越界 `9px` 橡皮筋阻尼、松手时以释放速度落回步进网格（粗网格下动量最多多走一格）；按压轨道时最近的拇指从原位弹簧滑移到指尖而非瞬移；拖拽、键盘聚焦或松手后 `700ms` 内拇指上方悬浮里程表数字气泡（数字沿变化方向滚动、9→0 进位换向）；区间双拇指保持 `minStepsBetweenThumbs` 间距；方向键 / Shift+方向键 / PageUp / PageDown / Home / End 与原生 range 一致，到界时拇指朝按键方向吃力回弹；带标签的刻度在轨道下方高亮显示且可点击跳转。",
        "A value or a range on one track: the thumb follows the pointer 1:1, rubber-bands `9px` past its limits, and settles on the step grid with the release velocity (a coarse grid lets momentum carry at most one extra step); pressing the track springs the nearest thumb over from where it was; a bubble with odometer digits rides the thumb while dragged, keyboard focused, or for `700ms` after release (digits roll in the direction of change and wrap 9 → 0); range thumbs keep `min_steps_between_thumbs` apart; arrows / Shift+arrows / PageUp / PageDown / Home / End match a native range input with a strain-at-limit kick; labelled marks highlight under the track and jump on click.",
    ),
    preview_code: r#"Slider::new("budget-slider", "预算分配")
    .min(0.0)
    .max(100.0)
    .step(5.0)
    .marks([SliderMark::with_label(0.0, "0"), SliderMark::with_label(100.0, "100")])
    .value(SliderValue::Range(25.0, 75.0))
    .min_steps_between_thumbs(2.0)
    .on_value_change(cx.listener(|this, value: &SliderValue, _, cx| {
        this.budget = *value;
        cx.notify();
    }))
    .on_value_commit(cx.listener(|this, value: &SliderValue, _, cx| {
        this.committed = Some(*value);
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "音量、亮度、透明度、预算区间等连续或粗步进的单值/双值选择——需要精确拖拽手感、越界阻尼与释放惯性。",
            "Continuous or coarse single/range picks such as volume, brightness, opacity, or budget windows — when precise drag feel, rubber limits, and release momentum matter.",
        ),
        Bilingual::new(
            "数值需要随时可见（拖拽中的里程表气泡）或轨道上有可点击的语义刻度时。",
            "When the value must stay visible while dragging (the odometer bubble) or the track carries clickable semantic marks.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "离散选项切换请用 `SegmentedControl` 或 `ToggleGroup`；精确数字输入请用 `NumberField`。",
        "Discrete option switching calls for `SegmentedControl` / `ToggleGroup`; exact numbers call for `NumberField`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Slider::new(id, label)` 创建，`.value(SliderValue::Single(v) | SliderValue::Range(a, b))` 受控、`.default_value(...)` 非受控；`on_value_change` 每步回传，`on_value_commit` 在松手或键盘改动后回传一次。",
        "Build with `Slider::new(id, label)`; `.value(...)` controls it (`.default_value(...)` for uncontrolled); `on_value_change` fires per step and `on_value_commit` once per drag release or key change.",
    ),
    usage_code: r#"use arc_ui::{Slider, SliderValue};

Slider::new("opacity", "Layer opacity")
    .min(0.0)
    .max(1.0)
    .step(0.05)
    .format(|v| format!("{}%", (v * 100.0).round()))
    .default_value(SliderValue::Single(0.6))"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SliderValue>",
            default: "None / min",
            description: Bilingual::new(
                "`SliderValue::Single(f32)` 单拇指或 `SliderValue::Range(f32, f32)` 双拇指的受控/非受控值。",
                "The controlled/uncontrolled `SliderValue::Single(f32)` or `SliderValue::Range(f32, f32)`.",
            ),
        },
        ApiPropDoc {
            name: "min / max / step / large_step",
            ty: "f32",
            default: "0 / 100 / 1 / range ÷ 10",
            description: Bilingual::new(
                "数值范围与步进网格；`large_step` 为 PageUp/PageDown 与 Shift+方向键的步长。",
                "The value range and step grid; `large_step` is the PageUp/PageDown and Shift+arrow stride.",
            ),
        },
        ApiPropDoc {
            name: "marks / min_steps_between_thumbs",
            ty: "Vec<SliderMark> / f32",
            default: "[] / 0",
            description: Bilingual::new(
                "轨道刻度（带标签的刻度会打印在轨道下方并高亮可点击）与区间双拇指的最小间距（按步数）。",
                "Track ticks (labelled ones print, highlight, and jump on click) and the minimum range-thumb gap in steps.",
            ),
        },
        ApiPropDoc {
            name: "format / show_value / thumb_labels",
            ty: "Fn(f64) -> String / bool / [&str; 2]",
            default: "en-US 分组 / true / \"<label>, min/max\"",
            description: Bilingual::new(
                "读数与气泡的格式化函数、是否在标签旁显示读数、区间双拇指的无障碍名称。",
                "The readout/bubble formatter, whether the readout shows beside the label, and the range thumbs' accessible names.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_value_commit",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "`on_value_change` 随每次改动触发；`on_value_commit` 在拖拽松手或一次键盘改动后触发（适合较重的联动）。",
                "`on_value_change` fires on every change; `on_value_commit` fires once per drag release or key change (for heavy side effects).",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "← / → / ↑ / ↓",
            action: Bilingual::new(
                "按 `step` 步进；到界时拇指朝按键方向吃力回弹（150px/s 冲量）。",
                "Steps by `step`; at a limit the thumb strains toward the press (a 150px/s kick).",
            ),
        },
        KeyBindingDoc {
            key: "Shift + 方向键",
            action: Bilingual::new("按 `large_step` 大步进。", "Steps by `large_step`."),
        },
        KeyBindingDoc {
            key: "PageUp / PageDown",
            action: Bilingual::new("按 `large_step` 增减。", "Adds / subtracts `large_step`."),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳到该拇指的最小/最大可达值（区间受间距约束）。",
                "Jumps to the thumb's reachable minimum/maximum (gap-limited in a range).",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "每个拇指声明 `Role::Slider`、`aria_label`（区间用 `thumbLabels` 或 \"<label>, minimum/maximum\"）与格式化后的 `aria_value` 读数。",
            "Each thumb exposes `Role::Slider`, an `aria_label` (`thumbLabels` or \"<label>, minimum/maximum\" for ranges), and the formatted readout as its `aria_value`.",
        ),
        Bilingual::new(
            "减弱动画模式下，拇指滑移、按压轨道滑移与吃力回弹全部瞬时落位，气泡仅保留透明度变化。",
            "Under reduced motion, thumb springs, the pressed-track glide, and the at-limit kick land instantly; the bubble keeps opacity changes only.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "拇指与释放物理：拖拽中 `with_travel(false)` 1:1 跟手；松手以 `spring.snappy`（物理重述，静止阈值 0.002/0.02）带释放速度落位；越界用 `rubber_band_signed(9px)` 阻尼。",
            "Thumb physics: `with_travel(false)` tracks 1:1 while dragging; release settles on `spring.snappy` (restated physically, rest thresholds 0.002/0.02) carrying the release velocity; overscroll uses `rubber_band_signed(9px)`.",
        ),
        Bilingual::new(
            "里程表气泡：数字轮公式与 `animated-counter` 共享（y `±1.05em`、透明度 `1 − |offset|^1.5 × 1.1`、模糊 `4px × 0.75 × d`），9→0 沿整体变化方向进位；气泡出现/消失走 `spring.snappy` + `instant` 淡出，松手后驻留 `700ms`。",
            "Odometer bubble: shares the `animated-counter` wheel formulas (y `±1.05em`, opacity `1 − |offset|^1.5 × 1.1`, blur `4px × 0.75 × d`), wrapping 9 → 0 toward the change; the bubble pops on `spring.snappy` with an `instant` fade and lingers `700ms` after release.",
        ),
    ],
    responsive: &[Bilingual::new(
        "滑块占满可用宽度（或 `.width(...)` 固定）；释放动量步进仅当单步宽度 ≥ `12px` 时启用，窄轨道自动禁用以避免过冲。",
        "The slider fills the available width (or a fixed `.width(...)`); release momentum stepping enables only when one step is ≥ `12px` on the track, avoiding overshoot on narrow tracks.",
    )],
    performance: &[Bilingual::new(
        "轨道、填充与刻度在同一 `canvas()` 中直接绘制（无元素树），拖拽期间窗口级指针捕获，动画通道按 `(id, \"pos-{index}\")` 稳定寻址。",
        "Track, fill, and ticks paint in one `canvas()` (no element tree); drags capture the pointer at window level; animation channels address stably as `(id, \"pos-{index}\")`.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/slider/slider.tsx` 与 `.module.css`；已知差异见 `crates/arc-ui/src/inputs/slider.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/slider/slider.tsx` & `.module.css`; known deviations in the `crates/arc-ui/src/inputs/slider.rs` header.",
    )],
};

pub struct SliderStory {
    opacity: SliderValue,
    price_range: SliderValue,
}

impl SliderStory {
    pub fn new() -> Self {
        Self {
            opacity: SliderValue::Single(38.0),
            price_range: SliderValue::Range(240.0, 780.0),
        }
    }
}

impl Render for SliderStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let opacity = self.opacity;
        let price_range = self.price_range;

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(
                Slider::new(
                    "story-slider-opacity",
                    locale.text("不透明度 Opacity", "Opacity"),
                )
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .format(|v| format!("{}%", v.round() as i64))
                .marks([
                    SliderMark::with_label(0.0, "0%"),
                    SliderMark::with_label(50.0, "50%"),
                    SliderMark::with_label(100.0, "100%"),
                ])
                .value(opacity)
                .on_value_change(cx.listener(
                    |this, value: &SliderValue, _, cx| {
                        this.opacity = *value;
                        cx.notify();
                    },
                )),
            )
            .child(
                Slider::new(
                    "story-slider-range",
                    locale.text("价格区间 Price range", "Price range"),
                )
                .min(0.0)
                .max(1000.0)
                .step(20.0)
                .min_steps_between_thumbs(2.0)
                .format(|v| format!("${}", arc_ui::slider_format_default(v, 0)))
                .marks([
                    SliderMark::with_label(0.0, "$0"),
                    SliderMark::with_label(250.0, "$250"),
                    SliderMark::with_label(500.0, "$500"),
                    SliderMark::with_label(750.0, "$750"),
                    SliderMark::with_label(1000.0, "$1,000"),
                ])
                .value(price_range)
                .thumb_labels(["最低价格", "最高价格"])
                .on_value_change(cx.listener(
                    |this, value: &SliderValue, _, cx| {
                        this.price_range = *value;
                        cx.notify();
                    },
                )),
            );

        ComponentDocPage::new(&SLIDER_DOC, preview).into_any_element()
    }
}
