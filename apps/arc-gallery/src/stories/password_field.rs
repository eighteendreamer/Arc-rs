//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `password-field`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{InputState, PasswordField};
use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const PASSWORD_FIELD_DOC: ComponentDoc = ComponentDoc {
    id: "password-field",
    stage: "P2",
    registry_id: "password-field",
    name: Bilingual::new("密码输入框 Password field", "Password field"),
    description: Bilingual::new(
        "带显隐切换的密码输入框：右侧单枚矢量 `EyeMorph` 眼睛图标在切换明文/密文时绘制一条切穿轮廓的对角斜线，而非硬切两枚静态图标。",
        "Masked password input paired with an `EyeMorph` reveal button that draws a diagonal slash across a single eye outline instead of swapping two icons.",
    ),
    preview_code: r#"let secret = cx.new(|cx| {
    InputState::new(window, cx)
        .masked(true)
        .placeholder("输入密码")
});

PasswordField::new("account-password", "账户密码", &secret)
    .description("建议至少 12 位，包含字母与数字。")
    .show_label("显示密码")
    .hide_label("隐藏密码")"#,
    when_to_use: &[Bilingual::new(
        "登录、注册、API 密钥或 Token 等需要默认遮罩且允许临时查看明文的字段。",
        "Login, signup, API keys, or secrets that stay masked by default with an inline reveal toggle.",
    )],
    when_not_to_use: &[Bilingual::new(
        "普通文本或搜索词——应使用 Input 或 Search field。",
        "Ordinary visible text or search queries — use Input or Search field.",
    )],
    usage_intro: Bilingual::new(
        "初始化 `InputState::new(window, cx).masked(true)`，传入 `PasswordField::new(id, label, &state)`，并可按语言定制 `.show_label` / `.hide_label` 无障碍名称。",
        "Create a masked `InputState` with `.masked(true)`, pass it to `PasswordField::new`, and optionally localize `.show_label` / `.hide_label`.",
    ),
    usage_code: r#"use arc_ui::{InputState, PasswordField};

let pw = cx.new(|cx| InputState::new(window, cx).masked(true));
PasswordField::new("pw", "密码", &pw).description("至少 12 个字符")"#,
    api_props: &[
        ApiPropDoc {
            name: "PasswordField::new(id, label, &state)",
            ty: "ElementId, SharedString, &Entity<InputState>",
            default: "必填",
            description: Bilingual::new(
                "元素 ID、标签与已开启 `.masked(true)` 的 `InputState`。",
                "Element ID, visible label, and masked `InputState`.",
            ),
        },
        ApiPropDoc {
            name: ".show_label / .hide_label",
            ty: "SharedString",
            default: "Show / Hide password",
            description: Bilingual::new(
                "眼睛按钮在隐藏/显示状态下的无障碍标签。",
                "Localized accessible label for the visibility toggle button.",
            ),
        },
        ApiPropDoc {
            name: ".description / .error_opt",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "复用的弹簧高度辅助说明与错误提示行。",
                "Shared spring-animated helper and error rows.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab -> Space / Enter",
        action: Bilingual::new(
            "聚焦右侧眼睛按钮后按 Space 或 Enter 切换明文/密文状态。",
            "Activates the EyeMorph toggle button to show or mask the password.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "显隐切换按钮基于 `gpui_kit::base::Button`，随状态动态切换 `Show password` / `Hide password` 无障碍名称。",
        "Reveal toggle uses `gpui_kit::base::Button` and updates its accessible label dynamically between show and hide.",
    )],
    motion: &[
        Bilingual::new(
            "`EyeMorph` 对角斜线按 `motion.duration.standard` + `motion.ease.standard` 沿 `pathLength: 0 <-> 1` 绘制，并带底色镂空描边切穿眼眶轮廓。",
            "`EyeMorph` draws its diagonal slash along `pathLength: 0 <-> 1` over `duration.standard` with a surface cutout stroke.",
        ),
        Bilingual::new(
            "切换按钮按压时按 `motion.spring.snappy` 轻度微缩至 `0.94`；减弱动画模式下斜线即时切显。",
            "Pressing the toggle dips smoothly to `0.94` (`snappy`); reduced motion snaps the slash immediately.",
        ),
    ],
    responsive: &[Bilingual::new(
        "壳体最小高度 44px（`ControlHeights::MD`），右侧 30×30px 眼睛按钮固定不挤压文本区。",
        "44px shell (`ControlHeights::MD`) with a fixed 30×30px inset toggle that never clips input text.",
    )],
    performance: &[Bilingual::new(
        "矢量路径仅在切换明文/密文动画期间请求帧，静止零重绘。",
        "Vector canvas only animates during reveal transitions with zero idle frames.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/password-field/password-field.tsx`；已单测覆盖遮罩初态与点击来回切换。",
        "Upstream reference: `Arc源码/arc-library/registry/components/password-field/password-field.tsx`; unit-tested for mask toggling.",
    )],
};

pub struct PasswordFieldStory {
    password: Entity<InputState>,
    api_token: Entity<InputState>,
}

impl PasswordFieldStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("••••••••••••")
                .default_value("arc-gpui-2026!")
        });
        let api_token = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .default_value("sk-arc-live-9f8e7d6c")
        });
        Self {
            password,
            api_token,
        }
    }
}

impl Render for PasswordFieldStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .max_w(px(380.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        PasswordField::new(
                            "story-password-main",
                            locale.text("账户密码", "Account password"),
                            &self.password,
                        )
                        .description(locale.text(
                            "点击右侧眼睛图标查看矢量斜线切穿变形效果。",
                            "Click the eye icon to preview the EyeMorph slash transition.",
                        ))
                        .show_label(locale.text("显示密码", "Show password"))
                        .hide_label(locale.text("隐藏密码", "Hide password")),
                    )
                    .child(
                        PasswordField::new(
                            "story-password-token",
                            locale.text("API 密钥", "API secret"),
                            &self.api_token,
                        )
                        .show_label(locale.text("显示密钥", "Show secret"))
                        .hide_label(locale.text("隐藏密钥", "Hide secret")),
                    ),
            );

        ComponentDocPage::new(&PASSWORD_FIELD_DOC, preview)
    }
}
