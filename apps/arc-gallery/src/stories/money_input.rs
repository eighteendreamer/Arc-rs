//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `money-input`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{MoneyInput, MoneyValueEvent};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const MONEY_INPUT_DOC: ComponentDoc = ComponentDoc {
    id: "money-input",
    stage: "P4",
    registry_id: "money-input",
    name: Bilingual::new("多币种金额输入框 Money input", "Money input"),
    description: Bilingual::new(
        "以最小货币单位（minor units，如美分 `1250 = $12.50`、日元 `1250 = ¥1,250`）存储的大号多币种金额输入框：尚未输入的整数与小数分位以半透明幽灵字符（`55% text_muted`）预先占位，确保定稿时小数点与整体宽度零跳变；点击底部 `+$10` / `+$50` / `+$100` 快捷胶囊或按上下方向键时，数字按位值列 (`i0`, `i1`, …, `f0`, `f1`) 翻滚；右侧币种菜单支持在 8 种 ISO 4217 货币间切换并自动自适应符号前后缀位置（如 `$` 前置、`CHF` 后置）与小数位数（如 `JPY` 0 位小数）；超过 `max` 时触发 `bumpX` 水平吃力回弹并闪烁警告色范围提示。",
        "Multi-currency amount field in minor units (`1250` = `$12.50` for USD, `1250` = `¥1,250` for JPY): missing cents wait as faint ghosts (`55% text_muted`) so settling never shifts layout width; quick-add chips (`+$10`, `+$50`, `+$100`) and arrow keys roll digits by place value; switching currencies morphs symbol width, placement (prefix `$` vs suffix `CHF`), and decimal precision (`JPY` 0 decimals); exceeding `max` kicks `bumpX` and flashes the allowed range in warning colour.",
    ),
    preview_code: r#"MoneyInput::new("pledge-money", "赞助与预算金额")
    .description("支持点击 +$10 / +$50 / +$100 快捷累加、切换 USD / EUR / JPY / CHF 币种，或点击金额区直接键入数字。")
    .min(500)
    .max(500_000)
    .value(amount_minor)
    .currency(currency_code.clone())
    .quick_add([10, 50, 100])
    .on_value_change(cx.listener(|this, event: &MoneyValueEvent, _, cx| {
        this.amount_minor = event.minor;
        cx.notify();
    }))
    .on_currency_change(cx.listener(|this, code: &SharedString, _, cx| {
        this.currency_code = code.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "充值、转账、赞助额度、订阅预算或报价单等核心财务输入场景——金额需要作为视觉焦点以大字号展示，并严格以最小整数货币单位（分/日元）传递以避免浮点精度误差。",
            "Transfers, pledges, budgets, or billing flows where the amount is the hero element and must be emitted in integer minor units (cents/yen) to avoid floating-point rounding bugs.",
        ),
        Bilingual::new(
            "需要支持多币种切换（自动处理前置/后置货币符号与 2 位/0 位小数制式）以及一键快捷加额胶囊时。",
            "When users can switch between currencies with different symbol positions or decimal places and use quick-add chips.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "密集表格或属性面板中的紧凑单价微调——请改用带 `.prefix(\"$\")` 的 `NumberField` 或 `ScrubInput`。",
        "Compact unit-price steppers inside dense property grids — use `NumberField` with `.prefix(\"$\")` or `ScrubInput`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `MoneyInput::new(id, label)` 创建金额框，传入以最小货币单位表示的 `.value(Some(12500))`（对应 `$125.00`）、`.min(...)`、`.max(...)`、`.currencies([...])` 与 `.quick_add([10, 50, 100])`。",
        "Build with `MoneyInput::new(id, label)` and pass amounts in minor units (`.value(Some(12500))` for `$125.00`), `.min(...)`, `.max(...)`, `.currencies([...])`, and `.quick_add([10, 50, 100])`.",
    ),
    usage_code: r#"use arc_ui::MoneyInput;

MoneyInput::new("invoice-cap", "月度账单上限")
    .default_currency("USD")
    .default_value(Some(25_000)) // $250.00
    .min(1_000)                  // $10.00
    .max(1_000_000)              // $10,000.00
    .quick_add([25, 100, 500])"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<Option<i64>> / Option<i64>",
            default: "None / None",
            description: Bilingual::new(
                "以最小货币单位（如美分 `1250 = $12.50`）表示的受控/非受控金额；`None` 表示空值（显示幽灵 `0.00`）。",
                "Amount in integer minor units (`1250` = `$12.50`); `None` represents an empty field (rendered as ghost `0.00`).",
            ),
        },
        ApiPropDoc {
            name: "currency / default_currency / currencies",
            ty: "Option<SharedString> / SharedString / Vec<SharedString>",
            default: "None / \"USD\" / 8 ISO codes",
            description: Bilingual::new(
                "当前 ISO 4217 币种代码与候选币种列表；单币种时隐藏下拉菜单仅展示静态代码。",
                "Active ISO 4217 code and selectable currency list; passing a single code hides the dropdown menu.",
            ),
        },
        ApiPropDoc {
            name: "min / max / step",
            ty: "Option<i64>",
            default: "None / None / 1 major unit",
            description: Bilingual::new(
                "以最小货币单位表示的上下界与方向键步进量（默认 1 主货币单位，按住 `Shift` 或 `PageUp/PageDown` 为 10 倍）。",
                "Bounds and arrow-key step in minor units (defaults to 1 major unit; `10×` with `Shift` or `PageUp`/`PageDown`).",
            ),
        },
        ApiPropDoc {
            name: "quick_add",
            ty: "Vec<i64>",
            default: "[10, 50, 100]",
            description: Bilingual::new(
                "底部快捷累加胶囊（以主货币单位 major units 指定，传空数组 `[]` 隐藏）。",
                "Quick-add pill buttons in major units below the shell (pass `[]` to hide).",
            ),
        },
        ApiPropDoc {
            name: "description / error",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "底部辅助说明与错误提示（通过 `FieldMessage` 弹簧高度展开）。",
                "Helper caption and error alert rendered via the spring-animated `FieldMessage` slot.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_currency_change",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "金额变更回传 `&MoneyValueEvent`（含 `minor: Option<i64>` 与 `details`——`currency`、`major` 与格式化字符串 `formatted`）；币种变更回传 `&SharedString`。",
                "Value changes emit `&MoneyValueEvent` (`minor: Option<i64>` plus `details` — `currency`, `major`, and the formatted string); currency changes emit `&SharedString`.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "0–9 / . / Backspace",
            action: Bilingual::new(
                "直接编辑金额草稿，自动插入千分位逗号并将未输入的小数分位保持为幽灵占位。",
                "Edits the amount draft with live thousands grouping while keeping unentered cents as ghost placeholders.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown (Shift)",
            action: Bilingual::new(
                "按 1 主单位（按住 `Shift` 为 10 主单位）步进金额；币种菜单打开时在币种列表间移动高亮。",
                "Steps amount by 1 major unit (`10×` with `Shift`), or navigates the currency menu when open.",
            ),
        },
        KeyBindingDoc {
            key: "PageUp / PageDown",
            action: Bilingual::new(
                "按 `10 × step` 大步进增减金额。",
                "Steps the amount by `10 × step`.",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl / ⌘ V",
            action: Bilingual::new(
                "粘贴金额：自动识别 `$1,234.56`、`1.234,56 €` 等组合——结尾分隔符后跟 1–2 位数字视为小数点，其余数字组视为千分位；零小数币种只取整数部分。",
                "Paste an amount: Arc's heuristic treats a final separator followed by 1–2 digits as the decimal and the rest as thousands groups (`$1,234.56` / `1.234,56 €`), keeping only the whole part for zero-decimal currencies.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Escape",
            action: Bilingual::new(
                "`Enter` 补齐小数位定稿（或在币种菜单内确认币种）；`Escape` 关闭币种菜单。",
                "`Enter` settles trailing decimals (or commits the highlighted currency); `Escape` closes the currency menu.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "主控声明 `Role::SpinButton`，币种菜单声明 `Role::ListBox` 与 `Role::ListBoxOption`，每枚快捷胶囊声明 `\"Add <formatted>\"` 无障碍标签。",
            "Shell exposes `Role::SpinButton`, currency menu exposes `Role::ListBox` / `Role::ListBoxOption`, and quick-add pills carry `\"Add <formatted>\"`.",
        ),
        Bilingual::new(
            "减弱动画模式下，数字翻滚、符号宽度弹簧与越界水平冲量均省去位移。",
            "Under `prefers-reduced-motion`, digit rolls, symbol width springs, and limit refusal kicks skip travel.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "幽灵分位与按位值翻滚 (`Glyphs`)：未输入的小数位以 `55% text_muted` 幽灵字符驻留；点击快捷胶囊或方向键步进时，数字自 `dir * 0.45em`、`blur(4px) -> 0` 翻入，而直接打字时瞬切以保证输入零延迟。",
            "Ghost cents & place-value rolls: unentered cents wait as `55% text_muted` ghosts; chip and arrow steps roll digits from `dir * 0.45em` with `4px` blur sharpen while direct typing cuts instantaneously.",
        ),
        Bilingual::new(
            "币种符号变形 (`SymbolSlot`) 与越界拒绝冲量 (`bumpX`)：切换币种（如 `$` → `CHF` → `¥`）时符号槽位宽度沿 `spring.morph` 伸缩；超过 `max` 时触发 `KICK = physical(0.42, 0)` 水平冲量并闪烁 `colors.warning` 范围提示 `1.4s`。",
            "Currency symbol slot morphs width on `spring.morph`; exceeding `max` kicks `bumpX` on `physical(0.42, 0)` and flashes the range note in `colors.warning` for `1.4s`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "大号金额随总字符数在 `30px`、`24px` 与 `19.5px` 之间自动缩字适配，确保高达百亿的长金额也能完整呈现而不产生横向滚动截断。",
        "Display numerals automatically scale down across `30px`, `24px`, and `19.5px` as digit count grows so long amounts never clip or scroll horizontally.",
    )],
    performance: &[Bilingual::new(
        "所有金额计算均在 `i64` 整数最小货币单位上完成，彻底杜绝 IEEE 754 浮点数精度漂移。",
        "All arithmetic runs on `i64` integer minor units, eliminating IEEE 754 floating-point drift.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/money-input/money-input.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/money-input/money-input.tsx` & `.module.css`.",
    )],
};

pub struct MoneyInputStory {
    pledge_minor: Option<i64>,
    pledge_currency: SharedString,
    empty_minor: Option<i64>,
}

impl MoneyInputStory {
    pub fn new() -> Self {
        Self {
            pledge_minor: Some(12_500),
            pledge_currency: "USD".into(),
            empty_minor: None,
        }
    }
}

impl Render for MoneyInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let pledge_minor = self.pledge_minor;
        let pledge_currency = self.pledge_currency.clone();
        let empty_minor = self.empty_minor;

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_start()
            .gap(Spacing::S6)
            .child(
                div().w(px(380.0)).child(
                    MoneyInput::new(
                        "story-money-input-pledge",
                        locale.text("月度算力预算（多币种 + 快捷加额）", "Monthly compute budget (multi-currency + quick add)"),
                    )
                    .description(locale.text(
                        "点击 +$10 / +$50 / +$100 或按 ↑ / ↓ 观察数字翻滚；切换右侧 USD / EUR / JPY / CHF 观察符号前后缀与小数位自适应；超过上限观察水平拒绝回弹与范围闪烁。",
                        "Click +$10 / +$50 / +$100 or ArrowUp/Down to roll digits; switch USD / EUR / JPY / CHF; exceed max to see the refusal kick and range flash.",
                    ))
                    .min(1_000)
                    .max(10_000_000)
                    .value(pledge_minor)
                    .currency(pledge_currency)
                    .quick_add([10, 50, 100])
                    .on_value_change(cx.listener(
                        |this, event: &MoneyValueEvent, _, cx| {
                            this.pledge_minor = event.minor;
                            cx.notify();
                        },
                    ))
                    .on_currency_change(cx.listener(|this, code: &SharedString, _, cx| {
                        this.pledge_currency = code.clone();
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().w(px(340.0)).child(
                    MoneyInput::new(
                        "story-money-input-empty",
                        locale.text("空态幽灵分位示例 (0.00)", "Empty ghost cents example (0.00)"),
                    )
                    .description(locale.text(
                        "空值时整数 0 与小数 .00 以半透明幽灵字符预先占位，点击框内输入数字观察幽灵位逐位点亮。",
                        "When empty, 0.00 waits as faint ghost digits; click and type digits to light them up without layout shift.",
                    ))
                    .value(empty_minor)
                    .default_currency("EUR")
                    .currencies(["EUR", "USD", "GBP"])
                    .quick_add([25, 100])
                    .on_value_change(cx.listener(
                        |this, event: &MoneyValueEvent, _, cx| {
                            this.empty_minor = event.minor;
                            cx.notify();
                        },
                    )),
                ),
            );

        ComponentDocPage::new(&MONEY_INPUT_DOC, preview).into_any_element()
    }
}
