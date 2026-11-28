//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `password-strength`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{PasswordStrength, PasswordStrengthLevels};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const PW_DOC: ComponentDoc = ComponentDoc {
    id: "password-strength",
    stage: "P4",
    registry_id: "password-strength",
    name: Bilingual::new("密码强度 Password strength", "Password strength"),
    description: Bilingual::new(
        "创建密码时实时显示强度的字段：四段强度计随等级填充并变色调，强度词随强度升降（升入/降入 + 模糊锐化）；内置规则（12 字符、大小写、数字、符号）以错峰波次逐个打勾（每条 `spring.snappy` + 35ms 错峰），未满足的规则旁显示滚动的剩余计数；显示密码的切换是一只被斜线划过的眼睛（单图标形变而非双图标替换）；评分全部在本地完成——按满足规则的比例分四步，短于 8 个码点时锁定在第一步。",
        "A new-password field that shows strength while typing: four meter segments fill and change tone with the level, and the strength word rises when strength improves and drops when it falls (`standard` 0.24s with a blur sharpen); the built-in rules (12 chars, mixed case, number, symbol) check off with a staggered wave (each on `spring.snappy`, 35ms stagger), and unmet rules show a rolling remaining count; the show-password toggle is one eye that a slash draws across (a single morphing icon instead of two swapped ones); scoring runs on-device — one step per share of rules met, held at the first step below 8 code points.",
    ),
    preview_code: r#"PasswordStrength::new("new-password", "New password")
    .short_length(8)
    .levels(PasswordStrengthLevels::default())
    .on_value_change(cx.listener(|this, (value, met, ids): &(SharedString, usize, Vec<SharedString>), _, cx| {
        this.password = value.clone();
        this.strength_met = *met;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "注册或修改密码时——规则就地打勾让用户一次改对。",
            "Creating or changing a password — in-place rule checks let users fix it in one pass.",
        ),
        Bilingual::new(
            "需要纯本地评分（不上传任何内容）时。",
            "When scoring must stay on-device (nothing is sent anywhere).",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "登录时不需要强度计——用普通密码框。",
        "Sign-in does not need a meter — use a plain password field.",
    )],
    usage_intro: Bilingual::new(
        "通过 `PasswordStrength::new(id, label)` 创建；`.value(SharedString)` 受控；`on_value_change` 回传 `(value, met_count, met_ids)`。",
        "Build with `PasswordStrength::new(id, label)`; `.value(SharedString)` controls it; `on_value_change` emits `(value, met_count, met_ids)`.",
    ),
    usage_code: r#"use arc_ui::{PasswordStrength, password_strength_default_rules};

PasswordStrength::new("signup-password", "Password")
    .rules(password_strength_default_rules())
    .short_length(10)
    .error("Passwords must differ from the last three.")"#,
    api_props: &[
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SharedString> / SharedString",
            default: "None / \"\"",
            description: Bilingual::new(
                "受控/非受控密码文本。",
                "The controlled/uncontrolled password text.",
            ),
        },
        ApiPropDoc {
            name: "rules",
            ty: "Vec<PasswordRule>",
            default: "内置 4 条规则",
            description: Bilingual::new(
                "校验规则（id / label / test / remaining）；强度为满足比例。",
                "The rules (id / label / test / remaining); strength is the met share.",
            ),
        },
        ApiPropDoc {
            name: "short_length",
            ty: "usize",
            default: "8",
            description: Bilingual::new(
                "低于该码点数时强度计锁定在第一步。",
                "Below this many code points the meter holds at step 1.",
            ),
        },
        ApiPropDoc {
            name: "levels",
            ty: "PasswordStrengthLevels",
            default: "Weak / Fair / Good / Strong",
            description: Bilingual::new(
                "强度词（每步一个），可覆盖以翻译。",
                "The strength words (one per step), overridable for translation.",
            ),
        },
        ApiPropDoc {
            name: "error / on_value_change",
            ty: "Option<SharedString> / Callback",
            default: "None / None",
            description: Bilingual::new(
                "字段错误文案与每次变化回传 `(value, met, ids)`。",
                "The field error copy and the per-change `(value, met, ids)` emission.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "0–9 / 字符 / Backspace",
            action: Bilingual::new(
                "编辑密码；强度计与规则列表实时更新。",
                "Edits the password; the meter and rules update live.",
            ),
        },
        KeyBindingDoc {
            key: "切换显示",
            action: Bilingual::new(
                "在掩码与明文之间切换（单眼睛图标，斜线划过）。",
                "Toggles mask/plaintext (one eye icon with a drawn slash).",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "强度计各段带 id；每条规则声明 `Role::ListItem` 与 \"<label>, met/not met\" 标签。",
            "Meter segments carry ids; each rule exposes `Role::ListItem` with a \"<label>, met/not met\" label.",
        ),
        Bilingual::new(
            "减弱动画模式下对勾与色块瞬移、滚动计数直接落位。",
            "Under reduced motion, ticks and tints land instantly and rolling counts settle in place.",
        ),
    ],
    motion: &[Bilingual::new(
        "强度词升入/降入（±0.3em + 模糊锐化）；新满足的规则沿 `spring.snappy` 弹出色块并绘制对勾（35ms 错峰）；未满足规则的剩余计数按位数滚动（10→9 时十位收窄）。",
        "The strength word rises/drops (±0.3em with a blur sharpen); newly met rules pop their tint and draw a tick on `spring.snappy` (35ms stagger); unmet rules roll their remaining count by place value (the tens column narrows away at 10→9).",
    )],
    responsive: &[Bilingual::new(
        "字段与强度计占满可用宽度（或 `.width(...)` 固定）；规则列表自动换行。",
        "The field and meter fill the available width (or a fixed `.width(...)`); the rules list wraps.",
    )],
    performance: &[Bilingual::new(
        "评分在每次输入时本地重算（无网络）；密码编辑走共享 `Input` 的真实光标。",
        "Scoring recomputes locally per keystroke (no network); the password edits through the shared `Input`'s real caret.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/password-strength/password-strength.tsx`；已知差异见 `crates/arc-ui/src/inputs/password_strength.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/password-strength/password-strength.tsx`; known deviations in the `crates/arc-ui/src/inputs/password_strength.rs` header.",
    )],
};

pub struct PasswordStrengthStory {
    password: SharedString,
    met: usize,
}

impl PasswordStrengthStory {
    pub fn new() -> Self {
        Self {
            password: "".into(),
            met: 0,
        }
    }
}

impl Render for PasswordStrengthStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let password = self.password.clone();
        let met = self.met;

        let preview = div().w_full().flex().flex_col().gap(Spacing::S6).child(
            div().w(px(420.0)).child(
                PasswordStrength::new(
                    "story-password-strength",
                    locale.text(
                        "新密码（规则逐个打勾）",
                        "New password (rules check off one by one)",
                    ),
                )
                .short_length(8)
                .levels(PasswordStrengthLevels::default())
                .on_value_change({
                    let this_cell = std::rc::Rc::new(std::cell::RefCell::new((password, met)));
                    move |(value, met, _ids): &(SharedString, usize, Vec<SharedString>),
                          _window,
                          _cx| {
                        *this_cell.borrow_mut() = (value.clone(), *met);
                    }
                }),
            ),
        );

        ComponentDocPage::new(&PW_DOC, preview).into_any_element()
    }
}
