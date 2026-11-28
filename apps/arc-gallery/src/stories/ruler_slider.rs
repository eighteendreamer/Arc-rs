//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `ruler-slider`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::RulerSlider;
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const RULER_DOC: ComponentDoc = ComponentDoc {
    id: "ruler-slider",
    stage: "P4",
    registry_id: "ruler-slider",
    name: Bilingual::new("标尺滑块 Ruler slider", "Ruler slider"),
    description: Bilingual::new(
        "卷尺造型的精确数值输入：刻度带在固定指针下滑动——1:1 拖拽、甩动后沿 Momentum 惯性（power 0.42 / timeConstant 260ms / 边界回弹 420/36）滑落到刻度上、拉过两端 `44px` 橡皮筋回弹、点击某处让被点的刻度滑到指针下；读数的每一位数字随指针经过滚动（与 `slider` 共享里程表公式，列按位值键控）；方向键走一格、Shift+方向键与 PageUp/PageDown 走一个主刻度、Home/End 到两端；触控板横向滚动也能移动标尺（停顿 `120ms` 后落格）。",
        "A precise value input shaped like a tape measure: a ruler of ticks slides under a fixed needle — drag 1:1, flick and it coasts onto a tick with Momentum inertia (power 0.42 / timeConstant 260ms / boundary bounce 420/36), rubber-bands `44px` past either end, and a tap glides the tapped tick under the needle; each readout digit rolls as the tape passes (shared odometer formulas with `slider`, columns keyed by place value); arrows step one tick, Shift+arrows / PageUp/PageDown one labelled tick, Home/End the ends; horizontal trackpad scrolling moves the tape too (settling `120ms` after the wheel pauses).",
    ),
    preview_code: r#"RulerSlider::new("height-dial", "Height")
    .min(0.0)
    .max(200.0)
    .step(1.0)
    .major_every(10)
    .spacing(10.0)
    .unit("cm")
    .value(height_cm)
    .on_value_commit(cx.listener(|this, value: &f32, _, cx| {
        this.height_cm = *value;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "需要精确连续取值且能一眼读出当前位置的输入（高度、温度、金额微调）——拖拽、甩动、点击三种手势都要顺手。",
            "Precise continuous values that must stay readable (height, temperature, fine money tweaks) — drag, flick, and tap all need to feel right.",
        ),
        Bilingual::new(
            "数值始终落在 `step` 网格上，且大刻度标签提供视觉锚点时。",
            "When values must rest on the `step` grid and major tick labels provide visual anchors.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "离散选项或窄区间——用 `SegmentedControl` 或 `NumberField`；需要区间输出用 `Slider` 的 Range。",
        "Discrete options or narrow ranges — use `SegmentedControl` / `NumberField`; ranges belong in `Slider`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `RulerSlider::new(id, label)` 创建；`.step(...)` 决定一格的值，`.spacing(...)` 决定一格的像素宽度（越宽越精细），`.major_every(...)` 决定主刻度间隔，`.unit(...)` 附加在读数后。",
        "Build with `RulerSlider::new(id, label)`; `.step(...)` is one tick's value, `.spacing(...)` its pixel width (wider = finer), `.major_every(...)` the labelled interval, `.unit(...)` a readout suffix.",
    ),
    usage_code: r#"use arc_ui::RulerSlider;

RulerSlider::new("temperature", "Target temperature")
    .min(16.0)
    .max(30.0)
    .step(0.5)
    .major_every(4)
    .spacing(14.0)
    .format(|v| format!("{v:.1}"))
    .unit("°C")"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<f32>",
            default: "None / min",
            description: Bilingual::new(
                "受控/非受控数值（始终吸附到 `step` 网格）。",
                "The controlled/uncontrolled value (always snapped to the `step` grid).",
            ),
        },
        ApiPropDoc {
            name: "min / max / step",
            ty: "f32",
            default: "0 / 100 / 1",
            description: Bilingual::new("范围与一格刻度的值。", "The range and one tick's value."),
        },
        ApiPropDoc {
            name: "major_every / spacing / large_step",
            ty: "usize / f32 / Option<f32>",
            default: "10 / 10px / step × major_every",
            description: Bilingual::new(
                "主刻度间隔（格数）、小刻度像素间距与 Shift/Page 键的大步长。",
                "The labelled tick interval (in ticks), small-tick pixel spacing, and the Shift/Page large stride.",
            ),
        },
        ApiPropDoc {
            name: "format / unit",
            ty: "Fn(f64) -> String / Option<SharedString>",
            default: "en-US 分组 / None",
            description: Bilingual::new(
                "读数、刻度标签与无障碍读法的格式化函数及单位后缀。",
                "The readout/tick-label/spoken formatter and the unit suffix.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_value_commit",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "指针经过刻度或按键时回传 `&f32`；标尺停稳（拖拽/甩动/点击/按键结束）后 `on_value_commit` 触发一次。",
                "Emits `&f32` as ticks pass the needle or on keys; `on_value_commit` fires once the tape rests.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "← / → / ↑ / ↓",
            action: Bilingual::new(
                "按 `step` 走一格并滑行落位。",
                "Steps one tick and glides onto it.",
            ),
        },
        KeyBindingDoc {
            key: "Shift + 方向键 / PageUp / PageDown",
            action: Bilingual::new(
                "走一个主刻度（`majorEvery` 格）。",
                "Steps one labelled tick (`majorEvery` ticks).",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new("滑行到最小/最大值。", "Glides to the minimum/maximum."),
        },
        KeyBindingDoc {
            key: "触控板横向滚动",
            action: Bilingual::new(
                "移动标尺；滚轮停顿 `120ms` 后吸附到刻度。",
                "Moves the tape; a `120ms` wheel pause snaps to a tick.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "视口声明 `Role::Slider`、`aria_label` 与带单位的 `aria_value` 读法。",
            "The viewport exposes `Role::Slider`, an `aria_label`, and the unit-suffixed `aria_value` reading.",
        ),
        Bilingual::new(
            "减弱动画模式下拖拽、点击与键盘全部瞬时落位，甩动惯性改为直接吸附最近刻度。",
            "Under reduced motion, drags, taps, and keys land instantly and flicks snap straight to the nearest tick.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "甩动惯性使用 Motion 的精确 inertia 求解器（`arc_motion::InertiaSolver`）：`power 0.42`、`timeConstant 260ms`、边界弹簧 `420/36`、静止阈值 `step/200`；越界拖拽 `rubber_band_signed(44px)`。",
            "Flicks use Motion's exact inertia solver (`arc_motion::InertiaSolver`): `power 0.42`, `timeConstant 260ms`, boundary spring `420/36`, rest delta `step/200`; over-drag rubber-bands `rubber_band_signed(44px)`.",
        ),
        Bilingual::new(
            "读数为逐位里程表（与 `slider`/`animated-counter` 共享公式）；键与点击的滑行走 `spring.snappy` 物理重述弹簧（静止阈值 `step/200`、`step/20`）。",
            "The readout is a per-digit odometer (formulas shared with `slider`/`animated-counter`); key and tap glides run a physically restated `spring.snappy` (rest thresholds `step/200`, `step/20`).",
        ),
    ],
    responsive: &[Bilingual::new(
        "视口占满可用宽度（或 `.width(...)` 固定），指针固定在中心；刻度间距 `.spacing(...)` 越大控制越精细。",
        "The viewport fills the available width (or a fixed `.width(...)`); the needle stays centered; wider `.spacing(...)` gives finer control.",
    )],
    performance: &[Bilingual::new(
        "刻度带在 `canvas()` 中按可视窗口裁剪绘制（只画视口内的刻度），惯性 coasting 每帧采样 `InertiaSolver` 而非逐帧动画元素。",
        "Ticks paint clipped to the viewport in `canvas()`; coasting samples `InertiaSolver` per frame instead of animating elements.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/ruler-slider/ruler-slider.tsx`；已知差异见 `crates/arc-ui/src/inputs/ruler_slider.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/ruler-slider/ruler-slider.tsx`; known deviations in the `crates/arc-ui/src/inputs/ruler_slider.rs` header.",
    )],
};

pub struct RulerSliderStory {
    height_cm: f32,
}

impl RulerSliderStory {
    pub fn new() -> Self {
        Self { height_cm: 100.0 }
    }
}

impl Render for RulerSliderStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let height_cm = self.height_cm;

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).child(
            RulerSlider::new(
                "story-ruler-slider",
                locale.text(
                    "身高标尺（拖拽 / 甩动 / 点击）",
                    "Height tape (drag / flick / tap)",
                ),
            )
            .min(0.0)
            .max(200.0)
            .step(1.0)
            .major_every(10)
            .spacing(10.0)
            .unit("cm")
            .value(height_cm)
            .on_value_change(cx.listener(|this, value: &f32, _, cx| {
                this.height_cm = *value;
                cx.notify();
            })),
        );

        ComponentDocPage::new(&RULER_DOC, preview).into_any_element()
    }
}
