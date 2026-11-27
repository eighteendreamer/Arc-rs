//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P1 `switch`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::Switch;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, TestSupportExt as _, Window, div,
    prelude::*,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const SWITCH_DOC: ComponentDoc = ComponentDoc {
    id: "switch",
    stage: "P1",
    registry_id: "switch",
    name: Bilingual::new("开关 Switch", "Switch"),
    description: Bilingual::new(
        "内置临界阻尼弹簧滑行（0.30s）、长按拇指伸长（+5px）与代码切换形变的即时布尔开关。",
        "A binary toggle whose thumb stretches while pressed and travels across the track on a critically damped spring.",
    ),
    preview_code: r#"Switch::new("wifi-switch")
    .label("Wi-Fi（受控模式）")
    .checked(self.wifi)
    .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
        this.wifi = *next;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "切换后立即生效的系统或应用偏好设置（如 Wi-Fi、通知推送、自动更新）。",
            "Settings that take effect immediately when flipped, such as Wi-Fi, notifications, or auto-updates.",
        ),
        Bilingual::new(
            "设置列表中每一行都代表一个独立的开/关布尔选项时。",
            "Settings rows where each item represents an independent on/off preference.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "需要等待表单统一提交才生效的选择——应使用 Checkbox。",
            "Choices that wait for a form submit button — use a Checkbox instead.",
        ),
        Bilingual::new(
            "在多个具名选项之间切换（如 浅色/深色/跟随系统）——应使用 Segmented control 或 Theme switch。",
            "Choosing between multiple named options — use a Segmented control or Theme switch.",
        ),
    ],
    usage_intro: Bilingual::new(
        "同时支持受控（`.checked(...)` + `.on_checked_change(...)`）与非受控（`.default_checked(...)`）两种模式；传入 `.label(...)` 会自动作为无障碍名称。",
        "Supports both controlled (`.checked(...)` + `.on_checked_change(...)`) and uncontrolled (`.default_checked(...)`) modes; `.label(...)` doubles as the default accessible name.",
    ),
    usage_code: r#"use arc_ui::Switch;

// 受控模式 (Controlled)
Switch::new("auto-updates")
    .label("Automatic Updates")
    .checked(self.auto_updates)
    .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
        this.auto_updates = *next;
        cx.notify();
    }))

// 非受控模式 (Uncontrolled)
Switch::new("remember-me")
    .label("Remember device")
    .default_checked(true)"#,
    api_props: &[
        ApiPropDoc {
            name: "Switch::new(id)",
            ty: "impl Into<ElementId>",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID，同时作为动画通道与内部状态键前缀。",
                "Stable element ID used as key prefix for animation channels and uncontrolled state.",
            ),
        },
        ApiPropDoc {
            name: ".checked(bool)",
            ty: "Option<bool>",
            default: "None",
            description: Bilingual::new(
                "受控开启状态；省略时进入非受控模式。",
                "Controlled checked state; omit to run uncontrolled.",
            ),
        },
        ApiPropDoc {
            name: ".default_checked(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "非受控模式下的初始开启状态。",
                "Initial state when running in uncontrolled mode.",
            ),
        },
        ApiPropDoc {
            name: ".label(text)",
            ty: "impl Into<SharedString>",
            default: "None",
            description: Bilingual::new(
                "轨道右侧显示的可见文本标签，同时充当默认 `aria-label`。",
                "Visible label rendered beside the track; also used as default `aria-label`.",
            ),
        },
        ApiPropDoc {
            name: ".accessibility_label(text)",
            ty: "impl Into<SharedString>",
            default: "None",
            description: Bilingual::new(
                "显式覆盖无障碍朗读名称（适合无可见文本的纯开关场景）。",
                "Explicit accessible name overriding `label` (useful for icon-only switches).",
            ),
        },
        ApiPropDoc {
            name: ".disabled(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "禁用交互，降低透明度并阻止点击/键盘切换。",
                "Disables pointer and keyboard interaction with dimmed styling.",
            ),
        },
        ApiPropDoc {
            name: ".on_checked_change(fn)",
            ty: "Fn(&bool, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "每次切换状态时触发，直接兼容 `cx.listener(...)`。",
                "Called on every toggle; directly compatible with `cx.listener(...)`.",
            ),
        },
        ApiPropDoc {
            name: ".tab_index / .tab_stop / .track_focus",
            ty: "isize / bool / &FocusHandle",
            default: "0 / true / None",
            description: Bilingual::new(
                "透传至 `gpui_kit::base::Switch` 的焦点顺序与外部 FocusHandle。",
                "Forwarded to `gpui_kit::base::Switch` for tab order and external focus tracking.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "将焦点移入或移出开关控件。",
                "Moves keyboard focus to or from the switch.",
            ),
        },
        KeyBindingDoc {
            key: "Space / Enter",
            action: Bilingual::new(
                "切换开关的开启/关闭状态。",
                "Toggles the switch between on and off.",
            ),
        },
        KeyBindingDoc {
            key: "按住 Space",
            action: Bilingual::new(
                "按住期间拇指沿对侧方向伸长 +5px，松开后弹回并完成切换。",
                "Stretches the thumb +5px toward the opposite side while held; releases into the glide.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "底层复用 `gpui_kit::base::Switch`，暴露标准 `Role::Switch` 与 `aria_toggled` 状态，避免自造语义。",
            "Built on `gpui_kit::base::Switch`, exposing native `Role::Switch` and `aria_toggled` state.",
        ),
        Bilingual::new(
            "设置 `.label(...)` 时自动注入可访问名称；纯开关场景请务必通过 `.accessibility_label(...)` 补充朗读标签。",
            "Automatically uses `.label(...)` as the accessible name; always pass `.accessibility_label(...)` when label-less.",
        ),
        Bilingual::new(
            "禁用态同步上报 AccessKit `disabled` 属性，且不响应指针按压伸长与键盘激活。",
            "Disabled state propagates to AccessKit and suppresses both press stretch and keyboard activation.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "拇指水平位移采用临界阻尼滑行弹簧 `SpringSpec::visual(0.30, 0.0)`（零过冲），保证干脆利落。",
            "Thumb horizontal travel uses a critically damped glide spring (`visualDuration: 0.30s, bounce: 0`).",
        ),
        Bilingual::new(
            "按住指针或 Space 时拇指以 `motion.spring.snappy` 沿远端锚点伸长 `+5px`；松开后 250ms 内抑制重复拉伸。",
            "Held press stretches the thumb `+5px` via `motion.spring.snappy` anchored to the far edge, suppressing double-stretch for 250ms after release.",
        ),
        Bilingual::new(
            "外部代码直接变更 `checked` 时触发 `scaleX: [1.0, 1.16, 1.0]`（340ms）质量形变脉冲。",
            "Programmatic `checked` flips play a 340ms `scaleX: [1.0, 1.16, 1.0]` mass-stretch pulse.",
        ),
        Bilingual::new(
            "开启减弱动画（Reduce Motion）时，拇指即时落位，取消按压伸长与质量形变。",
            "Under Reduce Motion, the thumb snaps immediately with stretch and mass-pulse disabled.",
        ),
    ],
    responsive: &[
        Bilingual::new(
            "采用 `.self_start()` 内联自适配宽度，右侧空白区域不会误抢占点击事件。",
            "Uses `.self_start()` inline sizing so empty row space to the right never steals pointer clicks.",
        ),
        Bilingual::new(
            "最小点击高度遵循 `ControlHeights::SM`（36px）且包含整个文本标签，兼顾桌面鼠标与触控点击精度。",
            "Maintains `ControlHeights::SM` (36px) touch height including the full label hit area.",
        ),
        Bilingual::new(
            "全部色值与圆角通过 `arc-tokens` 令牌在浅色/深色与 8 种强调色下自动保持对比度（深色中性态自动反色拇指）。",
            "Colors and contrast automatically adapt across Light/Dark modes and all 8 accents (including inverted Dark Neutral thumb).",
        ),
    ],
    performance: &[
        Bilingual::new(
            "纯 GPUI 矩形元素与通道级弹簧求解，无 DOM 观测器或多余离屏纹理开销。",
            "Pure GPUI quads and per-channel spring evaluation with zero layout observers or offscreen textures.",
        ),
        Bilingual::new(
            "弹簧收敛后立即停止请求 `request_animation_frame()`，静止时 CPU/GPU 占用为 0%。",
            "Stops requesting animation frames immediately upon spring settle — 0% idle CPU/GPU cost.",
        ),
    ],
    ai_notes: &[
        Bilingual::new(
            "所有样式必须来自 `cx.arc_theme().colors` 与 `arc-tokens`，禁止在业务侧覆写轨道或拇指硬编码色值。",
            "Keep all colors sourced from `cx.arc_theme().colors` / `arc-tokens`; never hardcode track or thumb colors.",
        ),
        Bilingual::new(
            "若在 `cx.listener` 中更新受控状态，请记得调用 `cx.notify()` 以触发下一帧重绘与弹簧启动。",
            "When updating controlled state inside `cx.listener`, always call `cx.notify()` to trigger re-render and spring launch.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/switch/switch.tsx`；动画曲线误差经单测校验 < 1%。",
            "Upstream reference: `Arc源码/arc-library/registry/components/switch/switch.tsx`; curve error verified < 1% in unit tests.",
        ),
    ],
};

pub struct SwitchStory {
    wifi: bool,
    auto_updates: bool,
}

impl SwitchStory {
    pub fn new() -> Self {
        Self {
            wifi: false,
            auto_updates: true,
        }
    }
}

impl Render for SwitchStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let hover_bg = colors.surface_muted;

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
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(Spacing::S2)
                    .child(
                        Switch::new("story-switch-wifi")
                            .label(locale.text("Wi-Fi（受控模式）", "Wi-Fi (Controlled)"))
                            .checked(self.wifi)
                            .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
                                this.wifi = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("story-switch-updates")
                            .label(
                                locale
                                    .text("自动更新（受控模式）", "Automatic Updates (Controlled)"),
                            )
                            .checked(self.auto_updates)
                            .on_checked_change(cx.listener(|this, next: &bool, _, cx| {
                                this.auto_updates = *next;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("story-switch-uncontrolled")
                            .label(locale.text(
                                "非受控模式（default_checked = true）",
                                "Uncontrolled (default_checked = true)",
                            ))
                            .default_checked(true),
                    )
                    .child(
                        Switch::new("story-switch-disabled-off")
                            .label(locale.text("禁用（关闭）", "Disabled (Off)"))
                            .checked(false)
                            .disabled(true),
                    )
                    .child(
                        Switch::new("story-switch-disabled-on")
                            .label(locale.text("禁用（开启）", "Disabled (On)"))
                            .checked(true)
                            .disabled(true),
                    ),
            )
            .child(
                div()
                    .pt(Spacing::S2)
                    .border_t_1()
                    .border_color(colors.border_subtle)
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .id("story-switch-programmatic")
                            .test_support()
                            .px(Spacing::S4)
                            .py(Spacing::S2)
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface)
                            .hover(move |s| s.bg(hover_bg))
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.foreground)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.wifi = !this.wifi;
                                cx.notify();
                            }))
                            .child(locale.text(
                                "代码切换 Wi-Fi（观察 scaleX 质量拉伸）",
                                "Toggle Wi-Fi Programmatically (shows scaleX stretch)",
                            )),
                    ),
            );

        ComponentDocPage::new(&SWITCH_DOC, preview)
    }
}
