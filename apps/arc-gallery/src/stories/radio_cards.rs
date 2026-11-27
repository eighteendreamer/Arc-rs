//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `radio-cards`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{RadioCardOption, RadioCards, RadioCardsLayout};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const RADIO_CARDS_DOC: ComponentDoc = ComponentDoc {
    id: "radio-cards",
    stage: "P2",
    registry_id: "radio-cards",
    name: Bilingual::new("单选卡片 Radio cards", "Radio cards"),
    description: Bilingual::new(
        "用于套餐、物流方式、区域等需要标题、说明、价格与图标的多信息单选；单枚 `1.5px` 选中环沿 `physical(0.42, 0)` 弹簧跨卡片平滑滑行。",
        "Selectable option cards for plans, shipping speeds, or regions. One selection ring glides across cards on a critically damped spring while indicator dots snap in.",
    ),
    preview_code: r#"RadioCards::new("billing-plan")
    .value(self.plan.clone())
    .layout(RadioCardsLayout::Grid)
    .options([
        RadioCardOption::new("starter", "个人版")
            .icon(IconName::Sparkles)
            .description("适合独立开发与实验项目")
            .meta("免费"),
        RadioCardOption::new("pro", "专业版")
            .icon(IconName::Zap)
            .description("高并发队列与团队协作")
            .meta("¥168 / 月"),
    ])
    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
        this.plan = next.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "每个互斥选项除了名称外，还需要价格、估算时间、图标或说明来辅助决策。",
            "Mutually exclusive choices that benefit from descriptions, icons, or meta values such as prices.",
        ),
        Bilingual::new(
            "需要同时支持网格卡片（`Grid`）与全宽列表卡片（`List`）两种排版。",
            "Selections that need either multi-column grid cards or stacked full-width list rows.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "仅有纯文本标签与简短副标题——应使用更轻量的 Radio group。",
            "Simple label-only choices — use Radio group instead.",
        ),
        Bilingual::new(
            "支持多选——应使用 Checkbox 列表或 Toggle group。",
            "Multi-select choices — use Checkbox or Toggle group.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `RadioCardOption` 构造卡片数据，可用 `.layout(RadioCardsLayout::Grid | List)` 切换网格或列表模式，禁用项支持 `disabled_reason` 替换说明。",
        "Build options with `RadioCardOption`, switch between `Grid` and `List` layouts, and supply `disabled_reason` for unavailable items.",
    ),
    usage_code: r#"use arc_ui::{RadioCardOption, RadioCards, RadioCardsLayout};

RadioCards::new("shipping")
    .layout(RadioCardsLayout::List)
    .default_value("standard")
    .options([
        RadioCardOption::new("standard", "标准配送").meta("免费"),
        RadioCardOption::new("express", "次日达").meta("¥18"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: ".options(iter)",
            ty: "Vec<RadioCardOption>",
            default: "[]",
            description: Bilingual::new(
                "选项卡片列表，支持 `icon`、`description`、`meta`、`disabled`、`disabled_reason`。",
                "Card options with optional icon, description, meta, disabled, and disabled_reason.",
            ),
        },
        ApiPropDoc {
            name: ".layout(layout)",
            ty: "RadioCardsLayout",
            default: "Grid",
            description: Bilingual::new(
                "`Grid` 自适应多列网格或 `List` 全宽单列列表。",
                "`Grid` responsive columns or `List` full-width rows.",
            ),
        },
        ApiPropDoc {
            name: ".min_column_width(px)",
            ty: "f32",
            default: "180.0",
            description: Bilingual::new(
                "网格模式下单张卡片的最小宽度（px）。",
                "Minimum width of a grid column before wrapping.",
            ),
        },
        ApiPropDoc {
            name: ".value / .default_value",
            ty: "SharedString",
            default: "None",
            description: Bilingual::new(
                "受控或非受控当前选中值。",
                "Controlled or uncontrolled selected value.",
            ),
        },
        ApiPropDoc {
            name: ".on_value_change(fn)",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "选中卡片变更时的回调。",
                "Callback invoked when the selected card changes.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Arrow keys",
            action: Bilingual::new(
                "在可用卡片间循环移动并立即选中，跳过禁用项。",
                "Moves and selects across enabled cards, skipping disabled ones.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳转并选中第一张或最后一张可用卡片。",
                "Selects the first or last enabled card.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "复用 `gpui_kit::base::RadioGroup` + `Radio`，提供 `Role::RadioGroup`、`Role::RadioButton`、`set_position` 与禁用态标记。",
        "Uses `gpui_kit::base::RadioGroup` + `Radio` exposing `Role::RadioGroup`, `Role::RadioButton`, and `disabled` state.",
    )],
    motion: &[
        Bilingual::new(
            "单枚 `1.5px` 选中环覆盖在卡片描边之上，通过 `sample_shared_layout` 与 `motion.spring.morph.as_physical()`（`visualDuration=0.42s, bounce=0`）跨卡片平滑滑行，卡片本身尺寸永不跳动。",
            "One `1.5px` ring overlays card borders and glides via `sample_shared_layout` (`physical(0.42, 0)`) without shifting layout.",
        ),
        Bilingual::new(
            "18×18 指示圈内的 6×6 实心圆点沿 `motion.spring.snappy` 从 `0 -> 1` 弹出；减弱动画模式下即时切换。",
            "The 6×6 indicator dot springs `0 -> 1` on `motion.spring.snappy` and snaps immediately under reduced motion.",
        ),
    ],
    responsive: &[Bilingual::new(
        "网格模式依据 `min_column_width` 自动换行铺满容器；列表模式将价格/元信息右对齐以适应窄屏。",
        "Grid mode wraps fluidly using `min_column_width`; list mode aligns meta values cleanly on narrow widths.",
    )],
    performance: &[Bilingual::new(
        "所有卡片共用一层顶层 Canvas 绘制选中环，静止时零重绘开销。",
        "A single overlay canvas paints the travelling ring with zero idle frame requests.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/radio-cards/radio-cards.tsx`；已单测覆盖点击选中、禁用拦截与 `Role::RadioButton`。",
        "Upstream reference: `Arc源码/arc-library/registry/components/radio-cards/radio-cards.tsx`; tested for click selection, disabled guard, and AccessKit role.",
    )],
};

pub struct RadioCardsStory {
    plan: SharedString,
    shipping: SharedString,
}

impl RadioCardsStory {
    pub fn new() -> Self {
        Self {
            plan: "pro".into(),
            shipping: "standard".into(),
        }
    }
}

impl Render for RadioCardsStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("网格布局（Grid）", "Grid layout")),
                    )
                    .child(
                        RadioCards::new("story-radio-cards-grid")
                            .value(self.plan.clone())
                            .layout(RadioCardsLayout::Grid)
                            .min_column_width(190.0)
                            .options([
                                RadioCardOption::new("starter", locale.text("个人版", "Starter"))
                                    .icon(IconName::Sparkles)
                                    .description(locale.text(
                                        "适合个人实验与开源项目。",
                                        "For side projects and prototypes.",
                                    ))
                                    .meta(locale.text("¥0 / 月", "$0 / mo")),
                                RadioCardOption::new("pro", locale.text("专业版", "Pro"))
                                    .icon(IconName::Zap)
                                    .description(locale.text(
                                        "高优先级推理与团队共享空间。",
                                        "Priority throughput and team seats.",
                                    ))
                                    .meta(locale.text("¥168 / 月", "$24 / mo")),
                                RadioCardOption::new(
                                    "scale",
                                    locale.text("企业专属", "Enterprise"),
                                )
                                .icon(IconName::Shield)
                                .description(locale.text(
                                    "独享部署与审计合规。",
                                    "Dedicated cluster and compliance.",
                                ))
                                .meta(locale.text("定制", "Custom"))
                                .disabled(true)
                                .disabled_reason(
                                    locale.text("需联系客户经理开通", "Contact sales to enable"),
                                ),
                            ])
                            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                                this.plan = v.clone();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .max_w(px(460.0))
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("列表布局（List）", "List layout")),
                    )
                    .child(
                        RadioCards::new("story-radio-cards-list")
                            .value(self.shipping.clone())
                            .layout(RadioCardsLayout::List)
                            .options([
                                RadioCardOption::new(
                                    "standard",
                                    locale.text("标准配送", "Standard"),
                                )
                                .description(locale.text("3–5 个工作日送达", "3–5 business days"))
                                .meta(locale.text("免费", "Free")),
                                RadioCardOption::new("express", locale.text("次日达", "Express"))
                                    .description(
                                        locale.text("明天 18:00 前送达", "Arrives tomorrow"),
                                    )
                                    .meta(locale.text("¥18", "$12")),
                            ])
                            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                                this.shipping = v.clone();
                                cx.notify();
                            })),
                    ),
            );

        ComponentDocPage::new(&RADIO_CARDS_DOC, preview)
    }
}
