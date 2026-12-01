//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `cookie-consent`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, CookieCategory, CookieConsent,
    CookieConsentAction, CookieConsentLabels, CookieConsentPosition, CookieConsentValue,
    clear_cookie_consent,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const COOKIE_CONSENT_DOC: ComponentDoc = ComponentDoc {
    id: "cookie-consent",
    stage: "P5",
    registry_id: "cookie-consent",
    name: Bilingual::new("隐私与 Cookie 授权 Cookie consent", "Cookie consent"),
    description: Bilingual::new(
        "在同一张浮动卡片表面上平滑形变切换三种形态的隐私授权组件：初始以底部横条（`Bar`，最大宽度 `660px`，圆角 `22px`）平等呈现「自定义」、「全部拒绝」与「全部接受」按钮；点击自定义后沿 `0.46s` 无过冲弹簧展开为分类偏好面板（`Panel`，最大宽度 `420px`，圆角 `26px`），必需类别锁定为「始终开启」，可选类别默认关闭并配以 `Switch` 开关；保存选择后以更轻快的 `0.38s` 弹簧收拢为角落 `44x44px` 圆形重开悬浮按钮（`Chip`），用户随时可重新打开修改偏好。",
        "A single floating surface that morphs smoothly across three shapes: starts as a bottom consent bar (`Bar`, max `660px`, `22px` radius) giving Reject all and Accept all equal prominence, expands on a `0.46s` critically damped spring into a per-category preferences panel (`Panel`, max `420px`, `26px` radius) where required categories stay Always on and optional categories start off, and folds on a `0.38s` spring into a `44x44px` corner reopen button (`Chip`) once saved.",
    ),
    preview_code: r#"CookieConsent::new("privacy-consent")
    .storage_key("arc-cookie-consent")
    .version("1")
    .position(CookieConsentPosition::Bottom)
    .show_reopen_button(true)"#,
    when_to_use: &[
        Bilingual::new(
            "桌面/混合应用或文档站点的隐私与遥测授权提示，需要清晰区分必需项与可选遥测/偏好设置，并在保存后保留低调的角落重开入口。",
            "Privacy and telemetry consent flows that distinguish strictly necessary storage from optional preferences/analytics and keep a quiet corner button to revisit choices.",
        ),
        Bilingual::new(
            "需要遵循 GDPR / 公平选择规范（“全部拒绝”与“全部接受”视觉权重一致、所有非必需开关默认关闭、策略版本升级 `version` 后自动重新询问）的场景。",
            "Compliance-first consent where refusing is as prominent as accepting, non-essential toggles default off, and bumping `version` re-prompts cleanly.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "阻塞全屏操作的高危二次确认请使用 `Dialog` 或 `ConfirmMorph`；一般性活动通知横幅请使用 `AnnouncementBar`。",
        "Use `Dialog` or `ConfirmMorph` for destructive confirmations, and `AnnouncementBar` for general top-of-page announcements.",
    )],
    usage_intro: Bilingual::new(
        "通过 `CookieConsent::new(id)` 创建默认包含 4 类标准分组的授权卡片，可自定义 `.categories(...)`、`.labels(...)`、`.position(CookieConsentPosition::Bottom | BottomLeft | BottomRight)` 以及 `.storage_key(...)` + `.version(\"1\")` 版本化存储。",
        "Start with `CookieConsent::new(id)` using the built-in 4 categories, or supply custom `.categories(...)`, `.labels(...)`, `.position(...)`, and versioned `.storage_key(...)` / `.version(...)` persistence.",
    ),
    usage_code: r#"use arc_ui::{CookieCategory, CookieConsent, CookieConsentPosition};

CookieConsent::new("app-privacy")
    .storage_key("arc-privacy-v1")
    .version("1")
    .position(CookieConsentPosition::Bottom)
    .categories([
        CookieCategory::new("necessary", "Strictly necessary").required(true),
        CookieCategory::new("preferences", "Preferences"),
        CookieCategory::new("analytics", "Analytics"),
    ])
    .on_change(|value, action, _window, _cx| {
        // Persist telemetry preference based on `value` & `action`
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "categories",
            ty: "Vec<CookieCategory>",
            default: "4 defaults",
            description: Bilingual::new(
                "Cookie / 遥测分类列表；标记 `.required(true)` 的项恒为开启且不渲染关闭开关。",
                "Consent categories; items marked `.required(true)` stay locked on with an Always on label.",
            ),
        },
        ApiPropDoc {
            name: "position / reopen_side",
            ty: "CookieConsentPosition / Option<CookieConsentSide>",
            default: "Bottom / auto",
            description: Bilingual::new(
                "横条停靠位置（居中、左下或右下）以及保存后 `44px` 悬浮重开圆钮的停靠侧。",
                "Docking alignment for the bar (`Bottom`, `BottomLeft`, `BottomRight`) and corner edge for the `44px` reopen chip.",
            ),
        },
        ApiPropDoc {
            name: "storage_key / version",
            ty: "Option<SharedString> / SharedString",
            default: "None / \"1\"",
            description: Bilingual::new(
                "按 `(storage_key, version)` 持久化记住用户选择；当隐私条款升级修改 `version` 时自动重新弹出询问。",
                "Persists choices per `(storage_key, version)`; changing `version` invalidates prior consent and prompts again.",
            ),
        },
        ApiPropDoc {
            name: "show_reopen_button",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "用户完成选择后是否在底部角落保留 `44x44px` 悬浮设置圆钮，方便随时更改授权。",
                "Keeps a `44x44px` floating corner button after a choice is saved so users can reopen preferences.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Fn(&Option<CookieConsentValue>, CookieConsentAction, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "用户点击「全部接受」「全部拒绝」「保存选择」或重置时触发，返回完整分类开关映射与动作枚举。",
                "Fires on `AcceptAll`, `RejectAll`, `Save`, or `Reset` with the updated category map and action kind.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Escape",
        action: Bilingual::new(
            "当偏好设置面板展开时，按 `Escape` 不保存直接收拢回之前的横条或悬浮圆钮。",
            "Closes the open preferences panel without saving, returning to the bar or corner reopen chip.",
        ),
    }],
    accessibility: &[
        Bilingual::new(
            "浮动容器带有 `Role::Dialog` 语义，非必需类别默认全部为 `false`，且“全部拒绝”与“全部接受”按钮共享同级 `Secondary` 视觉权重，避免暗黑模式诱导（Dark Pattern）。",
            "Surface exposes `Role::Dialog`; optional categories start off by default, and Reject all / Accept all share equal `Secondary` weight to avoid dark patterns.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 时，宽度与圆角直接切换至目标形态而跳过弹簧形变过渡。",
            "Honors `prefers-reduced-motion` by snapping surface width and corner radius directly without spring morphing.",
        ),
    ],
    motion: &[Bilingual::new(
        "单表面非对称弹簧形变：面积增大（如 `Chip -> Panel`）采用 `0.46s` 临界阻尼弹簧（`bounce = 0`），面积缩小（如 `Bar/Panel -> Chip`）采用更紧凑的 `0.38s` 临界阻尼弹簧，圆角在 `22px`、`26px` 与 `22px`（整圆）间连续插值。",
        "Asymmetric critically damped single-surface morph: growing transitions (`Chip -> Panel`) run on a `0.46s` bounce-0 spring while shrinking transitions (`Panel/Bar -> Chip`) run on a brisker `0.38s` spring, continuously interpolating width and corner radius.",
    )],
    responsive: &[Bilingual::new(
        "通过 `cookie_consent_surface_metrics` 自动将横条宽度限制在 `min(container, 660px)`、面板限制在 `min(container, 420px)`，且操作按钮区支持窄宽度自动折行。",
        "`cookie_consent_surface_metrics` clamps the bar to `min(container, 660px)` and panel to `min(container, 420px)`, with wrapping action rows for compact widths.",
    )],
    performance: &[Bilingual::new(
        "仅在 `Bar ↔ Panel ↔ Chip` 三态形变弹簧运动期间驱动渲染帧，静止状态下零额外绘制开销。",
        "Drives animation frames strictly during `Bar ↔ Panel ↔ Chip` spring transitions; zero overhead at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `cookie-consent.tsx`：导出 `default_cookie_categories`、`cookie_consent_baseline`、`cookie_consent_surface_metrics` 以及 `read_cookie_consent` / `write_cookie_consent` / `clear_cookie_consent` 版本化存储 API。",
        "Faithful port of `cookie-consent.tsx`, exporting `default_cookie_categories`, `cookie_consent_baseline`, `cookie_consent_surface_metrics`, and versioned storage helpers.",
    )],
};

pub struct CookieConsentStory {
    position: CookieConsentPosition,
    saved_value: Option<CookieConsentValue>,
    preferences_open: bool,
    last_action: SharedString,
    epoch: usize,
}

impl CookieConsentStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            position: CookieConsentPosition::Bottom,
            saved_value: None,
            preferences_open: false,
            last_action: "Pending".into(),
            epoch: 0,
        }
    }

    fn render_playground(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Div {
        let theme = cx.arc_theme();
        let colors = theme.colors;
        let locale = cx.arc_locale();
        let is_zh = locale == Locale::ZhCn;

        let categories = if is_zh {
            vec![
                CookieCategory::new("necessary", "严格必需（Strictly necessary）")
                    .description("用于登录态、安全校验与核心会话，应用运行所必需。")
                    .required(true),
                CookieCategory::new("preferences", "偏好设置（Preferences）")
                    .description("记住您的主题配色、语言区域与组件画廊显示偏好。"),
                CookieCategory::new("analytics", "聚合分析（Analytics）")
                    .description("仅以匿名聚合方式统计页面访问量，帮助优化性能。"),
                CookieCategory::new("marketing", "活动与推荐（Marketing）")
                    .description("评估产品发布活动效果并展示相关更新公告。"),
            ]
        } else {
            arc_ui::default_cookie_categories()
        };

        let labels = if is_zh {
            CookieConsentLabels {
                message: "我们使用必要 Cookie 保障应用稳定运行。经您同意后，还将使用可选 Cookie 记住偏好设置并改进体验。".into(),
                customize: "自定义".into(),
                accept_all: "全部接受".into(),
                reject_all: "全部拒绝".into(),
                save: "保存选择".into(),
                preferences_title: "Cookie 与隐私偏好".into(),
                preferences_description: "自由选择允许启用的可选 Cookie 类别，您可随时从右下/左下角按钮重新调整。".into(),
                always_on: "始终开启".into(),
                policy_label: Some("隐私政策".into()),
            }
        } else {
            CookieConsentLabels {
                policy_label: Some("Privacy policy".into()),
                ..CookieConsentLabels::default()
            }
        };

        let consent_summary = match &self.saved_value {
            None => locale
                .text("尚未做出选择（显示横条）", "Undecided (Bar shown)")
                .to_string(),
            Some(map) => {
                let enabled: Vec<&str> = map
                    .iter()
                    .filter_map(|(k, v)| if *v { Some(k.as_ref()) } else { None })
                    .collect();
                format!("Allowed: {} ({})", enabled.len(), enabled.join(", "))
            }
        };

        let entity_change = cx.entity().clone();
        let entity_policy = cx.entity().clone();
        let consent_widget = CookieConsent::new(format!("story-cookie-consent-{}", self.epoch))
            .storage_key("story-cookie-consent-demo")
            .version("1")
            .categories(categories)
            .labels(labels)
            .value(self.saved_value.clone())
            .preferences_open(self.preferences_open)
            .position(self.position)
            .container_width_hint(760.0)
            .on_change(
                move |value: &Option<CookieConsentValue>,
                      action: CookieConsentAction,
                      _window,
                      cx| {
                    let next_val = value.clone();
                    entity_change.update(cx, |this, cx| {
                        this.saved_value = next_val;
                        this.preferences_open = false;
                        this.last_action = match action {
                            CookieConsentAction::AcceptAll => "AcceptAll",
                            CookieConsentAction::RejectAll => "RejectAll",
                            CookieConsentAction::Save => "Save",
                            CookieConsentAction::Reset => "Reset",
                        }
                        .into();
                        cx.notify();
                    });
                },
            )
            .on_preferences_open_change(cx.listener(|this, open: &bool, _window, cx| {
                this.preferences_open = *open;
                cx.notify();
            }))
            .on_policy_click(move |_window, cx| {
                entity_policy.update(cx, |this, cx| {
                    this.last_action = "Policy clicked".into();
                    cx.notify();
                });
            });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(
                div()
                    .w_full()
                    .p(Spacing::S4)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-cc-pos-center")
                                    .label(locale.text("底部居中", "Bottom"))
                                    .size(ButtonSize::Sm)
                                    .variant(if self.position == CookieConsentPosition::Bottom {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.position = CookieConsentPosition::Bottom;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-cc-pos-left")
                                    .label(locale.text("左下角", "Bottom-left"))
                                    .size(ButtonSize::Sm)
                                    .variant(
                                        if self.position == CookieConsentPosition::BottomLeft {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.position = CookieConsentPosition::BottomLeft;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-cc-pos-right")
                                    .label(locale.text("右下角", "Bottom-right"))
                                    .size(ButtonSize::Sm)
                                    .variant(
                                        if self.position == CookieConsentPosition::BottomRight {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.position = CookieConsentPosition::BottomRight;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-cc-reset")
                                    .label(locale.text("重置授权状态", "Reset Consent"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        clear_cookie_consent("story-cookie-consent-demo");
                                        this.saved_value = None;
                                        this.preferences_open = false;
                                        this.last_action = "Reset".into();
                                        this.epoch += 1;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new("story-cc-action-badge", self.last_action.clone())
                                    .tone(BadgeTone::Info),
                            ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .min_h(px(440.0))
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(Spacing::S6)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S1)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .text_color(colors.text_secondary)
                                    .child(consent_summary),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(locale.text(
                                        "提示：点击「自定义」观察单表面向 420px 偏好面板弹簧展开；保存后折叠为角落 44px 圆形设置按钮，再次点击即可重开。",
                                        "Tip: Click Customize to watch the single surface spring into the 420px panel, then save to fold it into the 44px corner reopen chip.",
                                    )),
                            ),
                    )
                    .child(consent_widget),
            )
    }
}

impl Render for CookieConsentStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let playground = self.render_playground(window, cx);
        ComponentDocPage::new(&COOKIE_CONSENT_DOC, playground)
    }
}
