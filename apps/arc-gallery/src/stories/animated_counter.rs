//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `animated-counter`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{AnimatedCounter, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const ANIMATED_COUNTER_DOC: ComponentDoc = ComponentDoc {
    id: "animated-counter",
    stage: "P2",
    registry_id: "animated-counter",
    name: Bilingual::new("数字滚动 Animated counter", "Animated counter"),
    description: Bilingual::new(
        "里程表式数字：每一位是一条被裁剪的 0–9 数字轮，位置值同时决定每个字形的偏移、透明度与轻微模糊；数值变化时整串按变化方向转动，9 → 0 自然绕回。",
        "Odometer-style number: every digit is a clipped 0–9 wheel; one position value drives each glyph's offset, opacity and micro-blur, and the whole number turns in the direction it moved with 9 → 0 wrapping.",
    ),
    preview_code: r#"AnimatedCounter::new("revenue", self.value)
    .label("月度经常性收入")
    .prefix("¥")
    .text_size(Typography::TEXT_4XL)"#,
    when_to_use: &[Bilingual::new(
        "仪表盘指标、统计数字在数值更新时需要让变化方向可读。",
        "Dashboard metrics and statistics where the direction of change should stay readable.",
    )],
    when_not_to_use: &[Bilingual::new(
        "每秒多次刷新的实时计数——直接替换文本更省帧。",
        "High-frequency live counters — plain text replacement costs fewer frames.",
    )],
    usage_intro: Bilingual::new(
        "值每帧由外部传入，组件自行比较前后差值决定转动方向；`.animate_on_view(true)` 让数字在首次进入视口时从 0 滚起。",
        "Pass the value each frame; the component diffs it to pick the wheel direction. `.animate_on_view(true)` rolls every digit up from zero on first entry.",
    ),
    usage_code: r#"use arc_ui::AnimatedCounter;

AnimatedCounter::new("users", 12_480.0)
    .label("活跃用户")
    .suffix(" 人")"#,
    api_props: &[
        ApiPropDoc {
            name: "AnimatedCounter::new(id, value)",
            ty: "f64",
            default: "—",
            description: Bilingual::new("当前数值。", "Current value."),
        },
        ApiPropDoc {
            name: ".label(text)",
            ty: "SharedString",
            default: "None",
            description: Bilingual::new(
                "数值上方的说明文字，换文案时重新升起进入。",
                "Caption above the value; updates rise in again when the copy changes.",
            ),
        },
        ApiPropDoc {
            name: ".prefix(text) / .suffix(text)",
            ty: "SharedString",
            default: "\"\"",
            description: Bilingual::new(
                "数值前后的固定符号（货币、单位）。",
                "Fixed symbols before/after the digits (currency, units).",
            ),
        },
        ApiPropDoc {
            name: ".decimals(n)",
            ty: "usize",
            default: "0",
            description: Bilingual::new("小数位数，最多 6 位。", "Fraction digits, capped at six."),
        },
        ApiPropDoc {
            name: ".animate_on_view(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "首次进入视口（60% 可见）时从 0 滚起。",
                "Rolls up from zero the first time 60% of the counter is visible.",
            ),
        },
        ApiPropDoc {
            name: ".text_size(px)",
            ty: "Pixels",
            default: "36px",
            description: Bilingual::new("字号覆盖。", "Display size override."),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "组件以完整格式化文本（`¥1,286`）作为无障碍名称，视觉数字轮仅为装饰，读屏不会逐位朗读。",
        "The whole formatted string (`¥1,286`) is the accessible name; the visual wheels are decorative and are not read digit by digit.",
    )],
    motion: &[Bilingual::new(
        "首次滚动使用 `visualDuration 0.48s / bounce 0`，后续变化使用 `spring.smooth`；每位按 `stagger.item` 错开（上限 0.25s）。新增位数以 `spring.morph` 淡入。减弱动画下直接落到目标值。",
        "The first roll uses `visualDuration 0.48s / bounce 0`, later changes use `spring.smooth`, each digit is staggered by `stagger.item` (capped at 0.25s), and newly added columns fade in on `spring.morph`. Reduced motion snaps to the target.",
    )],
    responsive: &[Bilingual::new(
        "整串不换行；位数增加时宽度自然增长（不收缩已移除的列）。",
        "The number never wraps; width grows as digits are added (removed columns do not collapse).",
    )],
    performance: &[Bilingual::new(
        "静止时每种轮子位置只读一次通道状态，无额外帧；滚动期间最多 10 个字形参与绘制。",
        "At rest each wheel reads its channel once with no extra frames; at most ten glyphs paint per wheel while rolling.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/animated-counter/animated-counter.tsx`；本地设计：仅支持 `en-US` 式 `,` 分组与 `.` 小数（不接 Intl 区域格式），模糊降级为统一透明度衰减，省略轮窗 `mask-image` 羽化与列宽收拢动画。",
        "Upstream: `Arc源码/arc-library/registry/components/animated-counter/animated-counter.tsx`; local design: only `en-US` grouping (`,`) and `.` decimals (no Intl locales), blur degrades to the unified opacity attenuation, and the wheel-window `mask-image` feather plus column width collapse are omitted.",
    )],
};

pub struct AnimatedCounterStory {
    value: f64,
}

impl AnimatedCounterStory {
    pub fn new() -> Self {
        Self { value: 1_286.0 }
    }
}

impl Render for AnimatedCounterStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        AnimatedCounter::new("story-counter", self.value)
                            .label(locale.text("月度经常性收入", "Monthly recurring revenue"))
                            .prefix("¥")
                            .text_size(Typography::TEXT_4XL),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-counter-add")
                                    .label("+1,000")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.value += 1_000.0;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-counter-bump")
                                    .label("+7")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.value += 7.0;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-counter-sub")
                                    .label("-13")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.value -= 13.0;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-counter-reset")
                                    .label(locale.text("重置", "Reset"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.value = 1_286.0;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_end()
                    .gap(px(40.0))
                    .child(
                        AnimatedCounter::new("story-counter-precision", 0.864)
                            .label(locale.text("转化率", "Conversion"))
                            .suffix("%")
                            .decimals(1)
                            .text_size(Typography::TEXT_2XL),
                    )
                    .child(
                        AnimatedCounter::new("story-counter-users", 12_480.0)
                            .label(locale.text("活跃用户", "Active users"))
                            .suffix(" 人")
                            .text_size(Typography::TEXT_2XL),
                    )
                    .child(
                        AnimatedCounter::new("story-counter-negative", -312.0)
                            .label(locale.text("本月净增", "Net this month"))
                            .text_size(Typography::TEXT_2XL),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "进入视口时从 0 滚起（重新打开该页可再次观察）",
                                "Rolls up from zero when it enters view (reopen this page to see it again)",
                            )),
                    )
                    .child(
                        AnimatedCounter::new("story-counter-in-view", 8_640.0)
                            .label(locale.text("累计安装", "Total installs"))
                            .animate_on_view(true)
                            .text_size(Typography::TEXT_2XL),
                    ),
            );

        ComponentDocPage::new(&ANIMATED_COUNTER_DOC, preview)
    }
}
