//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `billing-toggle`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{BillingPrice, BillingToggle, BillingToggleOption, BillingToggleSize};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DOC: ComponentDoc = ComponentDoc {
    id: "billing-toggle",
    stage: "P4",
    registry_id: "billing-toggle",
    name: Bilingual::new("计费周期切换 Billing toggle", "Billing toggle"),
    description: Bilingual::new(
        "用于月付 / 年付（或自定义周期）切换的胶囊控件与配套滚动报价 `BillingPrice`：单枚抬升滑块沿临界阻尼弹簧（0.34s, bounce=0）在选项间平滑滑行，省钱徽章在选中后切换为成功语义色并可替换为 `active_badge`，搭配 `AnimatedCounter` 实现价格数字的里程表式滚动与原价删除线展示。",
        "A billing period pill switch paired with `BillingPrice`: one raised thumb glides between options on a critically damped spring (0.34s, bounce=0), the savings badge tints with semantic success tone and swaps to `active_badge` when selected, and `BillingPrice` rolls the amount via `AnimatedCounter` alongside an optional struck-through `was` price.",
    ),
    preview_code: r#"BillingToggle::new("plan-billing", period.clone())
    .options(vec![
        BillingToggleOption::new("monthly", "Monthly"),
        BillingToggleOption::new("yearly", "Yearly")
            .badge("Save 20%")
            .active_badge("You save $60"),
    ])
    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
        this.period = next.clone();
        cx.notify();
    }))

BillingPrice::new("plan-price", if yearly { 19.0 } else { 24.0 })
    .was(24.0)
    .period("per month")"#,
    when_to_use: &[
        Bilingual::new(
            "定价页或订阅弹窗中切换月付/年付并联动展示折扣徽章与滚动价格时。",
            "Pricing tables and subscription modals toggling monthly/annual billing with a savings badge and rolling price.",
        ),
        Bilingual::new(
            "需要突出某一项优惠并在选中后切换为“已省 $XX”反馈时。",
            "When highlighting a discounted option whose badge upgrades to a personalized savings note once chosen.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "通用视图切换或不含优惠徽章的选项卡请用 `SegmentedControl` 或 `Tabs`。",
        "For general view switching without pricing badges, use `SegmentedControl` or `Tabs`.",
    )],
    usage_intro: Bilingual::new(
        "`BillingToggle::new(id, value)` 默认提供 Monthly / Yearly 两项，可通过 `.options(...)` 自定义任意周期，并搭配 `BillingPrice` 渲染联动报价。",
        "`BillingToggle::new(id, value)` defaults to Monthly / Yearly, accepts custom periods via `.options(...)`, and pairs naturally with `BillingPrice`.",
    ),
    usage_code: r#"use arc_ui::{BillingPrice, BillingToggle, BillingToggleOption, BillingToggleSize};

BillingToggle::new("billing", "yearly")
    .size(BillingToggleSize::Lg)
    .options(vec![
        BillingToggleOption::new("monthly", "Monthly"),
        BillingToggleOption::new("yearly", "Yearly").badge("Save 20%"),
    ]);

BillingPrice::new("price", 19.0)
    .currency("$")
    .was(24.0)
    .period("per month");"#,
    api_props: &[
        ApiPropDoc {
            name: "value / options",
            ty: "SharedString / Vec<BillingToggleOption>",
            default: "必填 / Monthly & Yearly",
            description: Bilingual::new(
                "当前选中的周期值与选项列表（可附带 `badge` 与 `active_badge`）。",
                "Selected billing value and option entries (with optional `badge` and `active_badge`).",
            ),
        },
        ApiPropDoc {
            name: "size / label",
            ty: "BillingToggleSize / SharedString",
            default: "Md / \"Billing period\"",
            description: Bilingual::new(
                "尺寸规格（Md 34px / Lg 42px）与单选组无障碍名称。",
                "Control size (Md 34px / Lg 42px) and radiogroup accessible name.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "切换周期时回调 `&SharedString`。",
                "Invoked with `&SharedString` when the user picks another billing period.",
            ),
        },
        ApiPropDoc {
            name: "BillingPrice::amount / currency / was / period",
            ty: "f64 / SharedString / Option<f64> / Option<SharedString>",
            default: "必填 / \"$\" / None / None",
            description: Bilingual::new(
                "滚动金额、货币符号、高于当前价时显示的删除线原价与周期后缀。",
                "Rolling amount, currency symbol, struck-through prior price when higher, and period suffix.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Left / Right / Up / Down",
            action: Bilingual::new(
                "在相邻计费周期之间循环切换。",
                "Cycles between billing period options.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳至第一项或最后一项。",
                "Jumps to the first or last option.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "容器暴露 `Role::RadioGroup` 与 `aria_label`，所有选项按钮均带清晰标签并支持完整键盘切换。",
            "The track exposes `Role::RadioGroup` with `aria_label`, and every option button is keyboard accessible.",
        ),
        Bilingual::new(
            "减弱动画模式下，滑块与价格数字直接落位无过冲。",
            "Under reduced motion, both the sliding thumb and price counter settle immediately.",
        ),
    ],
    motion: &[Bilingual::new(
        "滑块轨道使用 `BILLING_GLIDE_SPRING`（`0.34s, bounce = 0`）临界阻尼滑行，价格数字复用 `AnimatedCounter` 里程表滚轮。",
        "The thumb glides on `BILLING_GLIDE_SPRING` (`0.34s, bounce = 0`) while `BillingPrice` reuses `AnimatedCounter` digit wheels.",
    )],
    responsive: &[Bilingual::new(
        "轨道按选项实际测量宽度自适应排布，Md 与 Lg 两种高度满足卡片与落地页场景。",
        "Measures each option's rendered bounds dynamically and provides Md and Lg sizing.",
    )],
    performance: &[Bilingual::new(
        "滑块通过单次 GPUI `canvas` 绘制，位置与宽度由同一临界阻尼弹簧驱动，零重排开销。",
        "Paints the pill thumb in a single GPUI `canvas` pass driven by one critically damped spring.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/billing-toggle/billing-toggle.tsx`；已知差异记录在 `crates/arc-ui/src/inputs/billing_toggle.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/billing-toggle/billing-toggle.tsx`; known deviations are documented in `crates/arc-ui/src/inputs/billing_toggle.rs`.",
    )],
};

pub struct BillingToggleStory {
    period: SharedString,
}

impl BillingToggleStory {
    pub fn new() -> Self {
        Self {
            period: "yearly".into(),
        }
    }
}

impl Render for BillingToggleStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let colors = cx.arc_theme().colors;
        let yearly = self.period.as_ref() == "yearly";

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(Spacing::S5)
            .child(
                BillingToggle::new("story-billing-toggle", self.period.clone())
                    .label(locale.text("计费周期", "Billing period"))
                    .size(BillingToggleSize::Md)
                    .options(vec![
                        BillingToggleOption::new("monthly", locale.text("按月", "Monthly")),
                        BillingToggleOption::new("yearly", locale.text("按年", "Yearly"))
                            .badge(locale.text("省 20%", "Save 20%"))
                            .active_badge(locale.text("已省 $60", "You save $60")),
                    ])
                    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                        this.period = next.clone();
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .w(px(340.0))
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .font_medium()
                            .text_color(colors.text_secondary)
                            .child(locale.text("Pro 专业版", "Pro Plan")),
                    )
                    .child(
                        BillingPrice::new("story-billing-price", if yearly { 19.0 } else { 24.0 })
                            .currency("$")
                            .was(24.0)
                            .period(if yearly {
                                locale.text("每月（按年计费）", "per month, billed yearly")
                            } else {
                                locale.text("每月", "per month")
                            }),
                    ),
            );

        ComponentDocPage::new(&DOC, preview).into_any_element()
    }
}
