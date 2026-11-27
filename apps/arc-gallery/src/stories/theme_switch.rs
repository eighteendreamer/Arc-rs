//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 #8–11 `theme-switch` (all 4 variants).

use arc_tokens::{
    ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, ThemeMode, Typography,
};
use arc_ui::{ThemeSwitch, ThemeSwitchVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const THEME_SWITCH_DOC: ComponentDoc = ComponentDoc {
    id: "theme-switch",
    stage: "P2",
    registry_id: "theme-switch (+ eclipse / split / rise)",
    name: Bilingual::new("主题切换器 Theme switch", "Theme switcher"),
    description: Bilingual::new(
        "将 `theme-switch`、`theme-switch-eclipse`、`theme-switch-split` 与 `theme-switch-rise` 4 个变体统一为单一组件：基于 `Button` + `IconMorph`（太阳 ↔ 新月），按变体方向微移图标。",
        "Unifies all 4 Arc theme-switch registry entries (`reveal`, `eclipse`, `split`, `rise`) on top of `Button` + `IconMorph` sun/moon morphing.",
    ),
    preview_code: r#"ThemeSwitch::new("theme-eclipse")
    .theme(self.mode)
    .variant(ThemeSwitchVariant::Eclipse)
    .on_theme_change(cx.listener(|this, (next, _variant), _, cx| {
        this.mode = *next;
        install_arc_theme(*next, this.accent, cx);
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "顶栏、设置页或侧边栏中专用于浅色/深色主题切换的触发按钮。",
        "Header, sidebar, or settings triggers dedicated to toggling Light and Dark themes.",
    )],
    when_not_to_use: &[
        Bilingual::new(
            "需要包含「浅色 / 深色 / 跟随系统」三选一——应使用 Segmented control。",
            "Three-way Light / Dark / System choices — use Segmented control.",
        ),
        Bilingual::new(
            "普通布尔偏好项——应使用 Switch。",
            "Generic on/off preferences — use Switch.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `.variant(ThemeSwitchVariant::{Reveal, Eclipse, Split, Rise})` 选择 4 种过渡风格；回调同时传出目标 `ThemeMode` 与当前 `ThemeSwitchVariant`。",
        "Select one of the 4 variants (`Reveal`, `Eclipse`, `Split`, `Rise`). The callback reports both the next `ThemeMode` and active `ThemeSwitchVariant`.",
    ),
    usage_code: r#"use arc_tokens::ThemeMode;
use arc_ui::{ThemeSwitch, ThemeSwitchVariant};

ThemeSwitch::new("app-theme")
    .theme(ThemeMode::Light)
    .variant(ThemeSwitchVariant::Rise)
    .icon_only(true)
    .on_theme_change(cx.listener(|this, (next, variant), _, cx| {
        this.apply_theme(*next, *variant, cx);
    }))"#,
    api_props: &[
        ApiPropDoc {
            name: ".theme(ThemeMode)",
            ty: "Light | Dark",
            default: "Light",
            description: Bilingual::new("当前主题模式。", "Current light/dark theme mode."),
        },
        ApiPropDoc {
            name: ".variant(ThemeSwitchVariant)",
            ty: "Reveal | Eclipse | Split | Rise",
            default: "Reveal",
            description: Bilingual::new(
                "对应方案 P2 #8–11 四个变体，分别控制太阳/新月图标的微移方向与过渡标识。",
                "Selects among the 4 P2 #8–11 variants controlling icon nudge direction and transition type.",
            ),
        },
        ApiPropDoc {
            name: ".icon_only(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "紧凑图标按钮模式（适合工具栏角落）。",
                "Compact icon-only button for toolbars.",
            ),
        },
        ApiPropDoc {
            name: ".label(text)",
            ty: "Option<SharedString>",
            default: "切换主题 / Switch theme",
            description: Bilingual::new(
                "自定义按钮文案与无障碍名称。",
                "Optional custom label and accessible name.",
            ),
        },
        ApiPropDoc {
            name: ".on_theme_change(fn)",
            ty: "Fn(&(ThemeMode, ThemeSwitchVariant), ...)",
            default: "None",
            description: Bilingual::new(
                "点击切换主题时回调下一模式与变体。",
                "Invoked with the next mode and variant on click.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Enter / Space",
        action: Bilingual::new(
            "在浅色与深色模式间切换并驱动太阳/新月变形。",
            "Toggles Light/Dark mode and morphs the sun/moon icon.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "底层复用 `arc_ui::Button`（`gpui_kit::base::Button`），自动随当前模式生成「切换至深色/浅色模式」读屏标签。",
        "Built on `arc_ui::Button` with automatic localized screen-reader labels describing the target theme.",
    )],
    motion: &[Bilingual::new(
        "内部复用 `IconMorphName::Theme`（圆盘缩放 + 8 道光芒旋转收敛 + 新月弧线），同时按变体叠加弹簧微移：`Reveal` 缩放 `1.08×`、`Eclipse` `-2px`、`Split` `+1px`、`Rise` 上浮 `-2px`。",
        "Reuses `IconMorphName::Theme` plus variant-specific spring nudges: `Reveal` `1.08×`, `Eclipse` `-2px`, `Split` `+1px`, `Rise` `-2px`.",
    )],
    responsive: &[Bilingual::new(
        "同时支持带文案标准按钮与紧凑纯图标按钮，完美适配顶栏与侧栏空间。",
        "Supports both labelled and compact icon-only sizes for headers and sidebars.",
    )],
    performance: &[Bilingual::new(
        "纯矢量 `IconMorph` + `Button` 组合，无多余位图资源与静止唤醒。",
        "Pure vector `IconMorph` + `Button` composition with zero idle animation frames.",
    )],
    ai_notes: &[Bilingual::new(
        "按 `arc-rust-plan.md` §5 P2 备注，4 个 `theme-switch*` 条目合并为一个组件 + `ThemeSwitchVariant` 枚举，避免重复四份代码。",
        "Per `arc-rust-plan.md` §5 P2, all 4 `theme-switch*` entries are consolidated into one component + `ThemeSwitchVariant`.",
    )],
};

pub struct ThemeSwitchStory {
    /// One independent demo state per variant, so clicking a pill only flips that pill instead of
    /// switching every variant in the row at once.
    modes: [ThemeMode; 4],
    last_variant: ThemeSwitchVariant,
}

impl ThemeSwitchStory {
    pub fn new() -> Self {
        Self {
            modes: [ThemeMode::Light; 4],
            last_variant: ThemeSwitchVariant::Reveal,
        }
    }

    fn mode_of(&self, variant: ThemeSwitchVariant) -> ThemeMode {
        self.modes[variant_index(variant)]
    }
}

fn variant_index(variant: ThemeSwitchVariant) -> usize {
    match variant {
        ThemeSwitchVariant::Reveal => 0,
        ThemeSwitchVariant::Eclipse => 1,
        ThemeSwitchVariant::Split => 2,
        ThemeSwitchVariant::Rise => 3,
    }
}

impl Render for ThemeSwitchStory {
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
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .children(ThemeSwitchVariant::ALL.into_iter().map(|variant| {
                        let label = match variant {
                            ThemeSwitchVariant::Reveal => locale.text("光晕 Reveal", "Reveal"),
                            ThemeSwitchVariant::Eclipse => locale.text("日蚀 Eclipse", "Eclipse"),
                            ThemeSwitchVariant::Split => locale.text("分幕 Split", "Split"),
                            ThemeSwitchVariant::Rise => locale.text("升幕 Rise", "Rise"),
                        };
                        ThemeSwitch::new(format!("story-ts-{}", variant.registry_id()))
                            .theme(self.mode_of(variant))
                            .variant(variant)
                            .label(label)
                            .on_theme_change(cx.listener(
                                |this, (next, var): &(ThemeMode, ThemeSwitchVariant), _, cx| {
                                    this.modes[variant_index(*var)] = *next;
                                    this.last_variant = *var;
                                    cx.notify();
                                },
                            ))
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        ThemeSwitch::new("story-ts-icon-only")
                            .theme(self.mode_of(self.last_variant))
                            .variant(self.last_variant)
                            .icon_only(true)
                            .on_theme_change(cx.listener(
                                |this, (next, var): &(ThemeMode, ThemeSwitchVariant), _, cx| {
                                    this.modes[variant_index(*var)] = *next;
                                    this.last_variant = *var;
                                    cx.notify();
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!(
                                "{}: {:?} · {}",
                                locale.text("演示态 / 变体", "Demo Mode / Variant"),
                                self.mode_of(self.last_variant),
                                self.last_variant.registry_id()
                            )),
                    ),
            );

        ComponentDocPage::new(&THEME_SWITCH_DOC, preview)
    }
}
