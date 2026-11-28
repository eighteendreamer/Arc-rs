//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `phone-input`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{PhoneInput, PhoneValueEvent};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const PHONE_INPUT_DOC: ComponentDoc = ComponentDoc {
    id: "phone-input",
    stage: "P4",
    registry_id: "phone-input",
    name: Bilingual::new("电话号码输入框 Phone input", "Phone input"),
    description: Bilingual::new(
        "带国家选择器的电话号码输入框，输出 E.164 格式：国家按钮展开为可搜索列表（一个表面在关闭 `17px` 圆角与展开 `22px` 圆角、`340px` 宽度之间沿 `physical(0.4, 0)` 生长 / `physical(0.32, 0)` 收缩弹簧变形，含 `Suggested` / `All countries` 分组与滑行高亮胶囊）；号码随输入按各国格式模式（`#` 为数字位）实时分组，并在已输入部分之后以淡色绘制该国示例号码的剩余形状作为引导；粘贴或自动填充的国际号码（`+44 (0)7911 123456`、`0044 …`）自动选择所属国家；在号码中键入 `+` 会以呼号搜索打开选择器；数字位数与模式容量比对给出 `empty` / `incomplete` / `valid` / `too-long` 校验。",
        "A phone number field with a country picker, value emitted as E.164: the country button grows into a searchable list (one surface springs between the closed `17px` radius and the open `22px` / `340px` panel on `physical(0.4, 0)` grow / `physical(0.32, 0)` shrink springs, with `Suggested` / `All countries` sections and a gliding highlight pill); the number formats as it is typed with a faint guide painting the rest of the country's example shape; pasted international numbers pick their own country; typing `+` opens the picker with a calling-code search; validation reads digit counts against the pattern capacities (`empty` / `incomplete` / `valid` / `too-long`).",
    ),
    preview_code: r#"PhoneInput::new("contact-phone", "联系电话")
    .description("输入数字观察实时分组与形状引导；键入 + 按呼号搜索国家；粘贴 +44 7911 123456 观察自动切换国家。")
    .default_country("US")
    .preferred_countries(["US", "CA", "GB"])
    .value(phone_e164)
    .on_value_change(cx.listener(|this, event: &PhoneValueEvent, _, cx| {
        this.phone_e164 = event.value.clone();
        cx.notify();
    }))
    .on_country_change(cx.listener(|this, iso: &SharedString, _, cx| {
        this.country_iso = iso.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "注册、联系表单、快递地址或账号资料等需要收集国际电话号码的场景——值以 E.164 统一存储，展示按各国习惯分组。",
            "Sign-up, contact, delivery, or profile forms that collect international numbers — values store as E.164 while display follows each country's habits.",
        ),
        Bilingual::new(
            "用户可能跨国家/地区输入，或需要从剪贴板粘贴 `+44 …` / `0044 …` 风格号码并自动识别国家时。",
            "When users may enter numbers from different regions or paste `+44 …` / `0044 …` style numbers that should resolve their own country.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "纯文本备注、内部短号或不需要国家区分的场合——请改用普通 `Input` 或 `NumberField`。",
        "Free-form notes, internal extensions, or locale-less digits — use a plain `Input` or `NumberField` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `PhoneInput::new(id, label)` 创建，传入 E.164 受控值 `.value(String)`、默认国家 `.default_country(\"US\")` 与候选/置顶国家列表；值变更回传 `&PhoneValueEvent`（含 E.164 `value` 与 `details`——国家、格式化文本、状态与 `valid`）。",
        "Build with `PhoneInput::new(id, label)`, pass an E.164 controlled value (`.value(String)`), a default country, and candidate/pinned lists; value changes emit `&PhoneValueEvent` (E.164 `value` plus `details` — country, formatted text, status, and `valid`).",
    ),
    usage_code: r#"use arc_ui::PhoneInput;

PhoneInput::new("support-hotline", "Support hotline")
    .default_country("GB")
    .countries(["GB", "IE", "FR", "DE"])
    .preferred_countries(["GB", "IE"])
    .description("We call you back within one business day.");"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<String> / Option<String>",
            default: "None / None",
            description: Bilingual::new(
                "以 E.164 表示的受控/非受控号码（如 `\"+14155550132\"`）；空字符串清空输入框。",
                "The controlled/uncontrolled number in E.164 (`\"+14155550132\"`); an empty string clears the field.",
            ),
        },
        ApiPropDoc {
            name: "country / default_country",
            ty: "Option<SharedString> / SharedString",
            default: "None / \"US\"",
            description: Bilingual::new(
                "当前/初始 ISO 3166-1 国家代码；粘贴国际号码或从选择器挑选时会更新。",
                "The active/initial ISO 3166-1 code; pasting an international number or picking a country updates it.",
            ),
        },
        ApiPropDoc {
            name: "countries / preferred_countries",
            ty: "Vec<SharedString>",
            default: "全部 46 国 / [\"US\", \"CA\", \"GB\"]",
            description: Bilingual::new(
                "限制选择器的国家集合与置顶到 `Suggested` 分组的代码。",
                "Limits the picker to these ISO codes and pins codes at the top under `Suggested`.",
            ),
        },
        ApiPropDoc {
            name: "validate / error / description",
            ty: "bool / Option<SharedString> / Option<SharedString>",
            default: "true / None / None",
            description: Bilingual::new(
                "数字位数不完整或超长时在未聚焦状态下显示内置提示（`Numbers in <country> have N digits`）；`error` 优先替换。",
                "Shows the built-in digit-count message while unfocused (`Numbers in <country> have N digits`); `error` overrides it.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change / on_country_change",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "每次编辑回传 `&PhoneValueEvent`（E.164 `value` + `details`）与国家变更 `&SharedString`。",
                "Every edit emits `&PhoneValueEvent` (E.164 `value` + `details`) and country changes emit `&SharedString`.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "0–9 / Backspace",
            action: Bilingual::new(
                "追加或删除数字，分隔符按当前国家的格式模式自动打印，超出模式容量的数字被截断。",
                "Appends or deletes digits; separators print per the current country's pattern and digits past the pattern capacity are capped.",
            ),
        },
        KeyBindingDoc {
            key: "+",
            action: Bilingual::new(
                "以呼号搜索模式打开国家选择器。",
                "Opens the country picker seeded with a calling-code search.",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl / ⌘ V",
            action: Bilingual::new(
                "粘贴号码：`+44 …` / `0044 …` 风格自动解析国家；整串数字直接替换，片段追加。",
                "Pastes a number: `+44 …` / `0044 …` styles resolve their own country; whole numbers replace and fragments append.",
            ),
        },
        KeyBindingDoc {
            key: "↑ / ↓ / PageUp / PageDown / Home / End",
            action: Bilingual::new(
                "选择器打开时在国家列表间移动高亮（分页步长 8 行）。",
                "Moves the highlight through the country list when open (page step of 8 rows).",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Escape",
            action: Bilingual::new(
                "`Enter` 确认高亮国家；`Escape` 关闭选择器。",
                "`Enter` picks the highlighted country; `Escape` closes the picker.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "国家触发器声明 `Role::Button` 与 `\"Country, <name> +<dial>\"` 标签，选择面板声明 `Role::ListBox`，每行声明 `Role::ListBoxOption` 与 `\"<name> +<dial>\"` 标签。",
            "The trigger exposes `Role::Button` with a `\"Country, <name> +<dial>\"` label; the panel exposes `Role::ListBox` and rows expose `Role::ListBoxOption` with `\"<name> +<dial>\"` labels.",
        ),
        Bilingual::new(
            "减弱动画模式下，国家面板变形、旗帜滚动与对勾弹出省去位移，仅保留透明度过渡。",
            "Under reduced motion, the panel morph, flag rolls, and check pop skip travel and keep opacity transitions only.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "国家面板变形：一个表面沿 `WIDTH = physical(0.42, 0)` 从触发器宽度弹到 `max(触发器, 340px)`，圆角从 `17px` 沿 `GROW = physical(0.4, 0)` 弹到 `22px`，入场淡入 `fast 160ms` / 退场 `instant 120ms`。",
            "Panel morph: one surface springs from the trigger width to `max(trigger, 340px)` on `WIDTH = physical(0.42, 0)` and its corners from `17px` to `22px` on `GROW = physical(0.4, 0)`; enter fades `fast 160ms`, exit `instant 120ms`.",
        ),
        Bilingual::new(
            "旗帜滚动与对勾：切换国家时旗帜与呼号沿 `GLIDE = physical(0.28, 0)` 朝列表移动方向滚动 ±0.6em 并带 2–8px 模糊锐化；号码完整时 `success` 对勾沿 `spring.snappy` 从 0.6 弹到 1。",
            "Flag roll & check: switching countries rolls the flag and dial toward the list move by ±0.6em on `GLIDE = physical(0.28, 0)` with a soft blur sharpen; a complete number pops the `success` check from 0.6 to 1 on `spring.snappy`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "国家面板宽度以触发器实际宽度为下限（呼号较长的国家触发器更宽），上限 `340px`；列表视口最高 `280px` 滚动。",
        "The panel is at least as wide as the trigger (longer dial codes widen it) up to `340px`; the list scrolls in a `280px` viewport.",
    )],
    performance: &[Bilingual::new(
        "国家表为 46 项 `const` 静态数据，格式化与解析均为纯字符串/数字运算，无元数据依赖与网络下载。",
        "The country table is 46 `const` entries; formatting and parsing are pure string/digit work with no metadata download.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/phone-input/phone-input.tsx` 与 `.module.css`；已知差异见 `crates/arc-ui/src/inputs/phone_input.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/phone-input/phone-input.tsx` & `.module.css`; known deviations in the `crates/arc-ui/src/inputs/phone_input.rs` header.",
    )],
};

pub struct PhoneInputStory {
    phone_e164: String,
    country_iso: SharedString,
}

impl PhoneInputStory {
    pub fn new() -> Self {
        Self {
            phone_e164: String::new(),
            country_iso: "US".into(),
        }
    }
}

impl Render for PhoneInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let phone_e164 = self.phone_e164.clone();
        let country_iso = self.country_iso.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_start()
            .gap(Spacing::S6)
            .child(
                div().w(px(380.0)).child(
                    PhoneInput::new(
                        "story-phone-input-main",
                        locale.text("联系电话（国家选择器 + 形状引导）", "Phone number (country picker + shape guide)"),
                    )
                    .description(locale.text(
                        "输入数字观察实时分组与淡色引导；键入 + 按呼号搜索；粘贴 +447911123456 观察自动切换国家与旗帜滚动。",
                        "Type digits to see live grouping and the faint guide; press + to search by calling code; paste +447911123456 to watch the country switch and flag roll.",
                    ))
                    .value(phone_e164)
                    .country(country_iso)
                    .preferred_countries(["US", "CA", "GB"])
                    .on_value_change(cx.listener(|this, event: &PhoneValueEvent, _, cx| {
                        this.phone_e164 = event.value.clone();
                        cx.notify();
                    }))
                    .on_country_change(cx.listener(|this, iso: &SharedString, _, cx| {
                        this.country_iso = iso.clone();
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().w(px(340.0)).child(
                    PhoneInput::new(
                        "story-phone-input-limited",
                        locale.text("受限国家集（GB / IE / FR / DE）", "Limited pool (GB / IE / FR / DE)"),
                    )
                    .description(locale.text(
                        "候选国家限制为西欧四国；默认英国，带 trunk 前缀 0 的本地写法（07911 123456）同样可输入。",
                        "The picker is limited to four Western-European countries; defaults to the UK, and trunk-prefixed local writing (07911 123456) works too.",
                    ))
                    .default_country("GB")
                    .countries(["GB", "IE", "FR", "DE"])
                    .preferred_countries(["GB", "IE"]),
                ),
            );

        ComponentDocPage::new(&PHONE_INPUT_DOC, preview).into_any_element()
    }
}
