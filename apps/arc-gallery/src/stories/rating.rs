//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `rating`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{Rating, RatingSize};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const RATING_DOC: ComponentDoc = ComponentDoc {
    id: "rating",
    stage: "P4",
    registry_id: "rating",
    name: Bilingual::new("评分 Rating", "Rating"),
    description: Bilingual::new(
        "五星评分：每颗星三层绘制（空描边 / 已提交的暗色 kept 填充 / 从左向右扫入的活性填充，矢量星形直接在 `canvas()` 中绘制）；活性填充沿物理重述的 `spring.snappy` 带逐星错峰（35ms × 距扫掠起点距离），提交时选中星以初速度 `9`/s 弹跳（峰值 ≈1.18）；`260ms` 内的连续提交只弹当前星，按住方向键不炸屏；指针洗刷逐星预览（`allow_half` 半星），拖过首星在允许时清零；词语读数（Poor→Excellent）随数值方向滚动。",
        "Star rating with three layers per star (empty outline, the faint committed kept fill, and the live fill sweeping left to right — vector stars painted straight in `canvas()`); the live fill animates on a physically restated `spring.snappy` with per-star stagger (35ms × distance from the sweep origin) and committing pops chosen stars at an initial velocity of `9`/s (peaks ≈1.18); commits within `260ms` pop only the chosen star so held arrow keys stay calm; pointer scrubbing previews star by star (half stars with `allow_half`), dragging past the first star clears when `allow_clear`; the word readout (Poor→Excellent) rolls toward the value.",
    ),
    preview_code: r#"Rating::new("satisfaction", "How was your experience?")
    .max(5)
    .allow_half(true)
    .allow_clear(true)
    .show_value(true)
    .value(score)
    .size(RatingSize::Md)
    .on_change(cx.listener(|this, value: &f32, _, cx| {
        this.score = *value;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "订单评价、满意度调查、内容打分等以星数为语义的输入——洗刷预览与弹跳波让每次选择都有回应。",
            "Reviews, satisfaction surveys, and content scores where stars carry the meaning — scrub preview and the pop wave answer every choice.",
        ),
        Bilingual::new(
            "需要半星精度（`allow_half`）或允许清空（`allow_clear`）的细粒度评分。",
            "Fine-grained ratings needing half stars (`allow_half`) or a clearable value (`allow_clear`).",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "非星形的数值选择用 `Slider` / `Stepper`；二元好/坏反馈用一对按钮。",
        "Non-star numeric picks belong to `Slider` / `Stepper`; binary thumbs-up/down to a button pair.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Rating::new(id, label)` 创建；`.value(f32)` 受控、`.default_value(f32)` 非受控；`on_change` 回传提交值（`0` 表示已清空）。",
        "Build with `Rating::new(id, label)`; `.value(f32)` controls it (`.default_value(f32)` uncontrolled); `on_change` emits the committed value (`0` means cleared).",
    ),
    usage_code: r#"use arc_ui::{Rating, RatingSize};

Rating::new("product-stars", "Product rating")
    .max(5)
    .size(RatingSize::Lg)
    .value_labels(["Poor", "Fair", "Good", "Great", "Excellent"])
    .empty_label("Not rated yet")
    .default_value(0.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<f32> / f32",
            default: "None / 0",
            description: Bilingual::new(
                "受控/非受控评分（半星步进受 `allow_half` 控制）。",
                "The controlled/uncontrolled rating (half steps depend on `allow_half`).",
            ),
        },
        ApiPropDoc {
            name: "max",
            ty: "usize",
            default: "5",
            description: Bilingual::new("星星数量。", "The number of stars."),
        },
        ApiPropDoc {
            name: "allow_half / allow_clear",
            ty: "bool",
            default: "false / true",
            description: Bilingual::new(
                "半星步进与重复选择当前值清零（Backspace/Delete 亦可清空）。",
                "Half-star steps and re-choosing the current value clears it (Backspace/Delete clear too).",
            ),
        },
        ApiPropDoc {
            name: "value_labels / empty_label / show_value",
            ty: "Vec<SharedString> / SharedString / bool",
            default: "Poor→Excellent / \"Not rated\" / true",
            description: Bilingual::new(
                "每整星一个词、空值旁的提示语与读数开关；无词时读 \"N out of max\"。",
                "One word per whole star, the empty-state hint, and the readout switch; without words it reads \"N out of max\".",
            ),
        },
        ApiPropDoc {
            name: "size / read_only / disabled",
            ty: "RatingSize / bool / bool",
            default: "Md / false / false",
            description: Bilingual::new(
                "星形尺寸（16/22/28px）、只读展示（`Role::Image`）与禁用态。",
                "Glyph size (16/22/28px), read-only display (`Role::Image`), and the disabled state.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "提交评分时回传 `&f32`；`0` 表示清空。",
                "Emits `&f32` on commit; `0` means cleared.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "← / → / ↑ / ↓",
            action: Bilingual::new(
                "按 `step`（1 或 0.5）步进并错峰弹跳。",
                "Steps by `step` (1 or 0.5) with a staggered pop.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new("跳到 1 星 / 满星。", "Jumps to one star / full stars."),
        },
        KeyBindingDoc {
            key: "1–9",
            action: Bilingual::new(
                "直接选择对应星数（不超过 `max`）。",
                "Picks that star count directly (capped at `max`).",
            ),
        },
        KeyBindingDoc {
            key: "Space / Enter",
            action: Bilingual::new(
                "切换当前值（`allow_clear` 时清零）。",
                "Toggles the current value (clears when `allow_clear`).",
            ),
        },
        KeyBindingDoc {
            key: "Backspace / Delete",
            action: Bilingual::new("清空评分。", "Clears the rating."),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "星组声明 `Role::RadioGroup`（只读时 `Role::Image`）与标签；每颗星带 \"N <word>\" 无障碍标签。",
            "The group exposes `Role::RadioGroup` (`Role::Image` when read-only) with a label; each star carries an \"N <word>\" accessible label.",
        ),
        Bilingual::new(
            "减弱动画模式下填充与弹跳瞬时落位，词语读数仅保留透明度变化。",
            "Under reduced motion, fills and pops land instantly and the word readout keeps opacity changes only.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "填充与 kept 层：`spring.snappy` / `spring.smooth` 物理重述，逐星错峰 `35ms`；提交弹跳以初速度 `9`/s 峰值 ≈1.18 后回落；`260ms` 内的提交只弹当前星。",
            "Fill and kept layers run physically restated `spring.snappy` / `spring.smooth` with a 35ms per-star stagger; commits pop at an initial velocity of `9`/s peaking ≈1.18; commits within `260ms` pop only the chosen star.",
        ),
        Bilingual::new(
            "词语读数随数值方向滚动（±0.3em + 2–8px 模糊锐化），按压星缩至 0.86，空星软缩至 0.9。",
            "The word readout rolls toward the value (±0.3em with a 2–8px blur sharpen); a pressed star squeezes to 0.86 and empty stars soften to 0.9.",
        ),
    ],
    responsive: &[Bilingual::new(
        "星组占可用宽度按内容收缩；`RatingSize` 三档（16/22/28px）适配密集表单与展示页。",
        "The star group shrinks to content; the three `RatingSize` presets (16/22/28px) fit dense forms and display pages.",
    )],
    performance: &[Bilingual::new(
        "星形为矢量路径在 `canvas()` 中三层直接绘制（无元素树），每星一条填充弹簧通道按 `(id, \"fill-{index}\")` 稳定寻址。",
        "Stars paint as vector paths in three layers inside `canvas()` (no element tree); each star's fill spring addresses stably as `(id, \"fill-{index}\")`.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/rating/rating.tsx`；已知差异见 `crates/arc-ui/src/inputs/rating.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/rating/rating.tsx`; known deviations in the `crates/arc-ui/src/inputs/rating.rs` header.",
    )],
};

pub struct RatingStory {
    score: f32,
}

impl RatingStory {
    pub fn new() -> Self {
        Self { score: 0.0 }
    }
}

impl Render for RatingStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let score = self.score;

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).children([
            Rating::new(
                "story-rating-half",
                locale.text(
                    "满意度（半星 + 可清空）",
                    "Satisfaction (half stars + clearable)",
                ),
            )
            .max(5)
            .allow_half(true)
            .show_value(true)
            .value(score)
            .on_change(cx.listener(|this, value: &f32, _, cx| {
                this.score = *value;
                cx.notify();
            })),
            Rating::new(
                "story-rating-readonly",
                locale.text("只读展示（3 星）", "Read-only display (3 stars)"),
            )
            .max(5)
            .read_only(true)
            .size(RatingSize::Lg)
            .value(3.0),
        ]);

        ComponentDocPage::new(&RATING_DOC, preview).into_any_element()
    }
}
