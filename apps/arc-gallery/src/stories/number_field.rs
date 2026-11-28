//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `number-field`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{NumberField, NumberFieldSize};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const NUMBER_FIELD_DOC: ComponentDoc = ComponentDoc {
    id: "number-field",
    stage: "P4",
    registry_id: "number-field",
    name: Bilingual::new("步进数字输入框 Number field", "Number field"),
    description: Bilingual::new(
        "配备按位值对齐（`i0`, `i1`, …）里程表滚轮的有界数字步进框：点击 `-` / `+` 或按方向键步进时，每个十进制位沿 `spring.snappy` 独立转动；开启 `.scrub(true)` 后可水平拖拽顶部标签搓动数值（每 `6px` 步进 1 步，越界施加 `10px` 渐近橡胶阻力）；在触及 `min` / `max` 边界处继续按压时，数值产生向边界吃力冲出的 `bumpY` 弹簧回弹（连续 `700ms` 内按压逐次累加 `22%` 幅度），被拒按钮执行 `320ms` 水平抖动，并在标签右侧浮现 `1.5s` 的 `\"Min ...\"` / `\"Max ...\"` 提示。",
        "Bounded numeric stepper with place-value odometer wheels (`i0`, `i1`, …): stepping turns each digit column on `spring.snappy`; `.scrub(true)` lets users drag the label horizontally (`6px` per step with `10px` asymptotic rubber-band resistance past limits); pressing into `min` or `max` kicks `bumpY` toward the limit (compounding `+22%` per rapid push), shakes the refused stepper icon over `320ms`, and reveals a directional `\"Min/Max\"` note for `1.5s`.",
    ),
    preview_code: r#"NumberField::new("seats-number-field", "团队席位数")
    .description("支持左右拖拽顶部标签搓动数值，或在达到 1 / 12 边界时继续点击观察吃力回弹与抖动。")
    .min(1.0)
    .max(12.0)
    .step(1.0)
    .scrub(true)
    .value(seats)
    .suffix_fn(|n| if (n - 1.0).abs() < 1e-6 { " seat".into() } else { " seats".into() })
    .on_value_change(cx.listener(|this, next: &f64, _, cx| {
        this.seats = *next;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "有明确上下界与步进粒度的定量参数（如席位数量、并发线程数、重试次数、字号或缩放比例）。",
            "Bounded numeric parameters with a natural step increment (seat counts, concurrency workers, retry limits, font size).",
        ),
        Bilingual::new(
            "希望同时提供微调按钮（`-` / `+`）、键盘大步进（`Shift + Arrow` / `PageUp`）以及标签横向搓动（`scrub`）的紧凑控件。",
            "When users benefit from both precise `-` / `+` steppers and fast horizontal label scrubbing.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "无需步进的编码型数字（如邮政编码、验证码、信用卡号或电话号码）——请改用 `Input`、`OtpInput` 或 `PhoneInput`。",
            "Identifier numbers that are never stepped up or down (postal codes, OTP codes, phone numbers) — use `Input`, `OtpInput`, or `PhoneInput`.",
        ),
        Bilingual::new(
            "只关注粗略相对比例、不需要精确数值读数的调节——请改用 `Slider` 或 `ElasticSlider`。",
            "Approximate ratio adjustments where exact digits matter less than visual proportion — use `Slider` or `ElasticSlider`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `NumberField::new(id, label)` 创建数字步进框，链式配置 `.min(...)`、`.max(...)`、`.step(...)`、`.scrub(true)` 与 `.size(NumberFieldSize::Sm | Md | Lg)`；前后缀既支持固定字符串 `.prefix(\"$\")`，也支持随数值动态变化的单复数闭包 `.suffix_fn(|n| ...)`。",
        "Build with `NumberField::new(id, label)` and configure `.min(...)`, `.max(...)`, `.step(...)`, `.scrub(true)`, and `.size(NumberFieldSize::Sm | Md | Lg)`. Affixes accept static strings or value-driven closures (`.suffix_fn(|n| ...)`).",
    ),
    usage_code: r#"use arc_ui::{NumberField, NumberFieldSize};

NumberField::new("retry-backoff", "退避间隔")
    .min(0.25)
    .max(5.0)
    .step(0.25)
    .default_value(1.5)
    .scrub(true)
    .suffix(" s")
    .size(NumberFieldSize::Md)"#,
    api_props: &[
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "顶部标签文字；开启 `.scrub(true)` 时兼具水平拖拽搓动手柄。",
                "Field label above the control; acts as a horizontal scrub handle when `.scrub(true)` is enabled.",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<f64> / f64",
            default: "None / 0.0",
            description: Bilingual::new(
                "受控当前数值或非受控初始数值。",
                "Controlled current number or uncontrolled initial number.",
            ),
        },
        ApiPropDoc {
            name: "min / max / step / large_step",
            ty: "f64",
            default: "0.0 / 1e9 / 1.0 / 10*step",
            description: Bilingual::new(
                "数值上下界、单步增量与 `Shift + Arrow` / `PageUp` / `PageDown` 大步进增量。",
                "Lower/upper bounds, single step increment, and large step increment.",
            ),
        },
        ApiPropDoc {
            name: "prefix / suffix (.prefix_fn / .suffix_fn)",
            ty: "Option<NumberFieldAffix>",
            default: "None",
            description: Bilingual::new(
                "静态或随数值动态计算的前后缀（按字符位置独立赋予入场过渡，例如 `\" seat\"` → `\" seats\"` 仅动画新增的 `'s'`）。",
                "Static or dynamic prefix/suffix keyed by character index so plural changes only animate the added letter.",
            ),
        },
        ApiPropDoc {
            name: "scrub",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "允许按住顶部标签左右拖拽调节数值（每 `6px` 步进 1 步，越界施加 `10px` 渐近橡胶阻力）。",
                "Enables horizontal pointer scrubbing on the label (`6px` per step with `10px` rubber-band overscroll).",
            ),
        },
        ApiPropDoc {
            name: "size",
            ty: "NumberFieldSize (Sm | Md | Lg)",
            default: "NumberFieldSize::Md",
            description: Bilingual::new(
                "三档尺寸：`Sm` (`36px` 高 / `164px` 宽)、`Md` (`44px` 高 / `196px` 宽)、`Lg` (`52px` 高 / `228px` 宽)。",
                "Three size presets: `Sm` (`36×164px`), `Md` (`44×196px`), and `Lg` (`52×228px`).",
            ),
        },
        ApiPropDoc {
            name: "limit_hint",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "触及 `min` 或 `max` 时是否在顶栏右侧显示 `1.5s` 的边界提示。",
                "Shows a directional `\"Min ...\"` / `\"Max ...\"` note beside the label for `1.5s` when hitting a limit.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown (Shift)",
            action: Bilingual::new(
                "按 `step`（按住 `Shift` 时按 `large_step`）增减数值；在边界处继续按键触发边界吃力回弹。",
                "Increments or decrements by `step` (`large_step` with `Shift`), straining at limits.",
            ),
        },
        KeyBindingDoc {
            key: "PageUp / PageDown",
            action: Bilingual::new(
                "按 `large_step`（默认 `10 * step`）大幅增减。",
                "Steps by `large_step` (defaults to `10 * step`).",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "直接跳至 `min` 或 `max` 边界。",
                "Jumps directly to `min` or `max`.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "主控声明 `Role::SpinButton`，左右步进按钮分别声明 `\"Decrease <label>\"` 与 `\"Increase <label>\"` 无障碍标签。",
            "Control exposes `Role::SpinButton` while stepper buttons carry `\"Decrease <label>\"` and `\"Increase <label>\"`.",
        ),
        Bilingual::new(
            "减弱动画模式下，数字滚轮直接跳变，边界吃力回弹与按钮抖动替换为简短的警告色高亮。",
            "Under `prefers-reduced-motion`, digit wheels jump directly and limit strain replaces travel/shake with a brief warning tint.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "按位值里程表滚轮 (`Wheel`)：整数位从个位 (`i0`) 向高位反向编号，因此 `9 → 10` 时个位原地翻转而十位平滑滑入；每个数字轮沿 `spring.snappy` 转动并以 `1 - |offset|^1.5 * 1.1` 柔和衰减边缘。",
            "Place-value odometer wheels (`i0`, `i1`, …): integer columns are keyed by place value so `9 → 10` keeps the ones column anchored while the tens column opens.",
        ),
        Bilingual::new(
            "边界吃力冲量 (`bumpY`)、按钮拒绝抖动与拖拽橡胶阻尼 (`scrubX`)：触顶/触底按压时数值沿变化方向冲出（`700ms` 内连续按压累加 `+22%` 幅度，上限 4 次）并弹回，被拒按钮图标执行 `[0, -2.5, 2.5, -1.5, 1, 0]` (`320ms`) 抖动；标签拖拽越界时按 `10px` 渐近橡胶公式拉伸。",
            "Limit strain & scrub rubber-band: hitting a limit kicks `bumpY` (compounding `+22%` per rapid push), shakes the refused stepper icon over `320ms`, and raises the limit note; label scrubbing resists past limits with a `10px` asymptote.",
        ),
    ],
    responsive: &[Bilingual::new(
        "提供 `Sm (164px)`、`Md (196px)`、`Lg (228px)` 三档预设宽度，也可通过 `.width(px(...))` 自定义宽度；顶栏标题行与外框严格等宽对齐。",
        "Provides `Sm (164px)`, `Md (196px)`, and `Lg (228px)` default widths or custom `.width(px(...))`, keeping the header row aligned with the stepper shell.",
    )],
    performance: &[Bilingual::new(
        "仅渲染当前数字轮窗口内 `alpha > 0.01` 的相邻数字（每列最多 2 个可见数字），并在静止后立即停止动画帧请求。",
        "Paints only the 1–2 visible glyphs per odometer column (`alpha > 0.01`) and stops requesting frames once springs settle.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/number-field/number-field.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/number-field/number-field.tsx` & `.module.css`.",
    )],
};

pub struct NumberFieldStory {
    seats: f64,
    price: f64,
    scale_lg: f64,
}

impl NumberFieldStory {
    pub fn new() -> Self {
        Self {
            seats: 3.0,
            price: 24.50,
            scale_lg: 100.0,
        }
    }
}

impl Render for NumberFieldStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let seats = self.seats;
        let price = self.price;
        let scale_lg = self.scale_lg;

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_start()
            .gap(Spacing::S6)
            .child(
                NumberField::new(
                    "story-number-field-seats",
                    locale.text("团队席位（可拖拽标签）", "Team seats (drag label)"),
                )
                .description(locale.text(
                    "左右拖拽标题可搓动数值；在 1 或 12 边界处继续点击观察吃力冲量、按钮抖动与 Max/Min 提示。",
                    "Drag the label sideways to scrub; click past 1 or 12 to see limit strain, icon shake, and limit note.",
                ))
                .min(1.0)
                .max(12.0)
                .step(1.0)
                .scrub(true)
                .value(seats)
                .suffix_fn(move |n| {
                    if (n - 1.0).abs() < 1e-6 {
                        SharedString::from(locale.text(" 席", " seat"))
                    } else {
                        SharedString::from(locale.text(" 席", " seats"))
                    }
                })
                .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                    this.seats = *next;
                    cx.notify();
                })),
            )
            .child(
                NumberField::new(
                    "story-number-field-price",
                    locale.text("单价步进 (Sm · 0.50)", "Unit price (Sm · 0.50)"),
                )
                .description(locale.text(
                    "Sm 尺寸 + 两位小数 + 前缀 $",
                    "Sm size with 2 decimals and $ prefix",
                ))
                .size(NumberFieldSize::Sm)
                .min(0.0)
                .max(99.0)
                .step(0.50)
                .decimals(2)
                .prefix("$")
                .scrub(true)
                .value(price)
                .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                    this.price = *next;
                    cx.notify();
                })),
            )
            .child(
                NumberField::new(
                    "story-number-field-scale",
                    locale.text("渲染缩放 (Lg · 5%)", "Render scale (Lg · 5%)"),
                )
                .description(locale.text(
                    "Lg 尺寸 + 50%..200% 范围",
                    "Lg size with 50%..200% range",
                ))
                .size(NumberFieldSize::Lg)
                .min(50.0)
                .max(200.0)
                .step(5.0)
                .large_step(25.0)
                .suffix("%")
                .scrub(true)
                .value(scale_lg)
                .on_value_change(cx.listener(|this, next: &f64, _, cx| {
                    this.scale_lg = *next;
                    cx.notify();
                })),
            );

        ComponentDocPage::new(&NUMBER_FIELD_DOC, preview).into_any_element()
    }
}
