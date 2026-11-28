//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `range-histogram-slider`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::RangeHistogramSlider;
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const HIST_DOC: ComponentDoc = ComponentDoc {
    id: "range-histogram-slider",
    stage: "P4",
    registry_id: "range-histogram-slider",
    name: Bilingual::new(
        "直方图区间滑块 Range histogram slider",
        "Range histogram slider",
    ),
    description: Bilingual::new(
        "在数据直方图上选取过滤区间的双拇指滑块：范围内的柱条点亮并在拇指移动的同一帧内精确裁切；拇指 1:1 跟随指针、永不相交（`minStepsBetweenThumbs`）、两端 `10px` 橡皮筋阻尼，并以释放速度落位——动量最多多走一根柱，随后 `9px` 内的柱边缘收编拇指使区间对齐数据；按压直方图或轨道任意处会把最近的拇指弹簧送达；方向键按 `step` 步进，Shift+方向键 / PageUp / PageDown 沿柱边缘逐柱行走，Home / End 到拇指极限。",
        "A two-thumb range over a histogram of the data it filters: bars inside the range light up, cut exactly at each thumb on the frame it moves; the thumbs follow the pointer 1:1, never cross (`min_steps_between_thumbs`), rubber-band `10px` at the ends, and settle with the release velocity — momentum carries at most one bar before a nearby bar edge (within `9px`) claims the thumb so the range lines up with the data; a press anywhere springs the nearest thumb there; arrows step by `step`, Shift+arrows / PageUp / PageDown walk bar edges, Home / End go to a thumb's limit.",
    ),
    preview_code: r#"RangeHistogramSlider::new("price-filter", "Price range")
    .data(all_listing_prices.iter().copied())
    .min(0.0)
    .max(200.0)
    .step(5.0)
    .bins(32)
    .snap_to_bins(true)
    .min_steps_between_thumbs(1.0)
    .value((25.0, 120.0))
    .on_value_change(cx.listener(|this, value: &(f32, f32), _, cx| {
        this.price_range = *value;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "价格、评分、面积等数据驱动的过滤面板——直方图让数据分布可见，区间与柱对齐让筛选结果可预期。",
            "Data-driven filter panels for prices, ratings, or sizes — the histogram shows the distribution and bin-aligned ranges keep results predictable.",
        ),
        Bilingual::new(
            "区间输出需要与柱边缘对齐（`snapToBins`），避免区间把一根柱切成两半时。",
            "When the range output should align to bar edges (`snap_to_bins`) instead of cutting a bar in half.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "没有底层数据分布或只需单一数值时——用 `Slider`（单值）或纯区间 `SliderValue::Range`。",
        "Without underlying distribution data or for single values — use `Slider`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `RangeHistogramSlider::new(id, label)` 创建，`.data([...])` 传入原始数据，`.value((lo, hi))` 受控区间；范围默认取数据的最小/最大值，柱数 `bins` 默认 32。",
        "Build with `RangeHistogramSlider::new(id, label)`; `.data([...])` feeds raw values and `.value((lo, hi))` controls the range; bounds default to the data extremes and `bins` defaults to 32.",
    ),
    usage_code: r#"use arc_ui::RangeHistogramSlider;

RangeHistogramSlider::new("sizes", "File sizes")
    .data(sizes.iter().copied())
    .bins(24)
    .snap_to_bins(true)
    .format(|v| format!("{v:.0} MB"))
    .on_value_commit(cx.listener(|this, value: &(f32, f32), _, cx| {
        this.filter = *value;
        cx.notify();
    }))"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "impl IntoIterator<Item = f32>",
            default: "[]",
            description: Bilingual::new(
                "直方图计数的原始数据（如所有房源价格）；范围外的值不计入。",
                "The raw values the histogram counts (e.g. every listing's price); out-of-range values are ignored.",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<(f32, f32)>",
            default: "None / (min, max)",
            description: Bilingual::new(
                "受控/非受控区间（低值在前）。",
                "The controlled/uncontrolled range, low value first.",
            ),
        },
        ApiPropDoc {
            name: "min / max / step",
            ty: "Option<f32> / Option<f32> / f32",
            default: "数据最小值 / 数据最大值 / 1",
            description: Bilingual::new("轨道范围与步进网格。", "Track bounds and step grid."),
        },
        ApiPropDoc {
            name: "bins / snap_to_bins",
            ty: "usize / bool",
            default: "32 / true",
            description: Bilingual::new(
                "柱数与“释放后吸附到 `9px` 内的柱边缘”开关。",
                "Bar count and the flag that settles a released thumb onto a bar edge within `9px`.",
            ),
        },
        ApiPropDoc {
            name: "min_steps_between_thumbs / thumb_labels / format",
            ty: "f32 / [&str; 2] / Fn(f64) -> String",
            default: "1 / \"<label>, min/max\" / en-US 分组",
            description: Bilingual::new(
                "双拇指最小间距（按步数）、无障碍名称与读数格式化。",
                "The minimum thumb gap in steps, accessible names, and the readout formatter.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_value_commit",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "每次改动回传 `&(f32, f32)`；松手或键盘改动后 `on_value_commit` 触发一次。",
                "Every change emits `&(f32, f32)`; `on_value_commit` fires once per release or key change.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "← / → / ↑ / ↓",
            action: Bilingual::new(
                "按 `step` 步进；到界时朝按键方向吃力回弹（150px/s 冲量）。",
                "Steps by `step`; at a limit the thumb strains toward the press (a 150px/s kick).",
            ),
        },
        KeyBindingDoc {
            key: "Shift + 方向键 / PageUp / PageDown",
            action: Bilingual::new(
                "沿柱边缘行走（PageUp/PageDown 走两根柱），键控逐柱遍历直方图。",
                "Walks bar edges (PageUp/PageDown two bars), so keys traverse the histogram bar by bar.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳到该拇指的最小/最大可达值。",
                "Jumps to the thumb's reachable minimum/maximum.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "每个拇指声明 `Role::Slider`、`aria_label`（`thumb_labels` 或 \"<label>, minimum/maximum\"）与格式化后的 `aria_value`。",
            "Each thumb exposes `Role::Slider`, an `aria_label` (`thumb_labels` or \"<label>, minimum/maximum\"), and the formatted readout as its `aria_value`.",
        ),
        Bilingual::new(
            "减弱动画模式下拇指滑移、按压轨道滑移与吃力回弹瞬时落位。",
            "Under reduced motion, thumb springs, the pressed-track glide, and the kick land instantly.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "拇指与释放物理与 `slider` 同源：拖拽中 `with_travel(false)` 1:1 跟手，松手以 `spring.snappy` 物理重述弹簧带释放速度落位，越界 `rubber_band_signed(10px)`；动量投影 `velocity × 0.099` 且最多一根柱。",
            "Thumb physics mirror `slider`: `with_travel(false)` tracks 1:1, release settles on a physically restated `spring.snappy` carrying velocity, overscroll uses `rubber_band_signed(10px)`; momentum projects `velocity × 0.099` capped at one bar.",
        ),
        Bilingual::new(
            "范围内柱条点亮与轨道填充共享同一对 shown 百分比，拇指移动的同一帧内精确裁切；按压轨道的最近拇指沿 `spring.snappy` 从原位滑移。",
            "Lit bars and the track fill share the same shown percentages and cut exactly on the frame a thumb moves; a track press glides the nearest thumb over on `spring.snappy`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "直方图与轨道占满可用宽度（或 `.width(...)` 固定）；柱条高度按 `tallest` 归一，空柱不占位。",
        "The histogram and track fill the available width (or a fixed `.width(...)`); bar heights normalize against the tallest bin and empty bins take no space.",
    )],
    performance: &[Bilingual::new(
        "直方图计数与柱条均在 `canvas()` 直接绘制（无元素树），拖拽窗口级指针捕获，动画通道 `(id, \"pos-{index}\")` 稳定寻址。",
        "Histogram counting and bars paint in `canvas()` (no element tree); drags capture the pointer at window level; channels address stably as `(id, \"pos-{index}\")`.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/range-histogram-slider/range-histogram-slider.tsx`；已知差异见 `crates/arc-ui/src/inputs/range_histogram_slider.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/range-histogram-slider/range-histogram-slider.tsx`; known deviations in the `crates/arc-ui/src/inputs/range_histogram_slider.rs` header.",
    )],
};

pub struct RangeHistogramSliderStory {
    value: (f32, f32),
}

impl RangeHistogramSliderStory {
    pub fn new() -> Self {
        Self {
            value: (25.0, 120.0),
        }
    }
}

impl Render for RangeHistogramSliderStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let value = self.value;

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).child(
            RangeHistogramSlider::new(
                "story-range-histogram",
                locale.text(
                    "价格区间过滤（直方图 + 柱边缘吸附）",
                    "Price filter (histogram + bin snapping)",
                ),
            )
            .data([
                8.0, 12.0, 18.0, 22.0, 27.0, 33.0, 38.0, 44.0, 49.0, 55.0, 61.0, 66.0, 72.0, 78.0,
                84.0, 90.0, 97.0, 104.0, 112.0, 121.0, 133.0, 148.0, 165.0, 182.0,
            ])
            .min(0.0)
            .max(200.0)
            .step(5.0)
            .bins(24)
            .snap_to_bins(true)
            .min_steps_between_thumbs(1.0)
            .thumb_labels(["最低价", "最高价"])
            .value(value)
            .on_value_change(cx.listener(|this, value: &(f32, f32), _, cx| {
                this.value = *value;
                cx.notify();
            })),
        );

        ComponentDocPage::new(&HIST_DOC, preview).into_any_element()
    }
}
