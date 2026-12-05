//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 #8–11 `theme-switch` (all 4 variants).

use arc_motion::{
    CubicBezier, is_reduced_motion, motion_now,
    transform::{RevealMask, reveal_regions},
};
use arc_tokens::{
    ActiveArcLocale as _, ActiveArcTheme as _, ArcColors, Spacing, ThemeMode,
    ThemeSwitchTokens as T, Typography, install_arc_theme,
};
use arc_ui::{ThemeSwitch, ThemeSwitchVariant};
use gpui_kit::{
    App, Bounds, ContentMask, Context, IntoElement, ParentElement, Pixels, Render, Styled,
    TextAlign, TextRun, Window, bounds, canvas, div, fill, point, px, size,
};
use std::{cell::RefCell, rc::Rc};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const THEME_SWITCH_DOC: ComponentDoc = ComponentDoc {
    id: "theme-switch",
    stage: "P2",
    registry_id: "theme-switch (+ eclipse / split / rise)",
    name: Bilingual::new("主题切换器 Theme switch", "Theme switcher"),
    description: Bilingual::new(
        "四款同外观主题按钮，区别在宿主页面过渡：扩散、日蚀横扫、中央分幕与底部升幕。下方原生场景演示四种揭幕；独立图标为无揭幕直接切换对照。",
        "Four identical theme buttons with host-owned radial, eclipse, split and rise transitions. The native scene below previews each reveal; the standalone icon toggles directly.",
    ),
    preview_code: r#"ThemeSwitch::new("theme-eclipse")
    .theme(cx.arc_theme().mode)
    .variant(ThemeSwitchVariant::Eclipse)
    .on_theme_change(cx.listener(|this, (next, variant), window, cx| {
        // 宿主保存旧场景，并按 variant 驱动 reveal_regions 裁剪。
        // 只调用 install_arc_theme 会直接换色，不会自动生成页面揭幕。
        this.begin_theme_reveal(*next, *variant, window, cx);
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
                "选择宿主揭幕方式；上游图标微移仅作辅助，组件本身不截图或揭幕整窗。",
                "Selects the host reveal preset; the upstream icon nudge is secondary. The button does not snapshot or reveal the window.",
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
        "太阳/月亮按上游交叉旋转缩放，减弱动画仅短淡入并移除微移。宿主局部场景以 considered 时长揭幕（本地设计），不等同于浏览器整页快照；其余画廊区域直接换色。",
        "Sun/moon crossfade, rotate and scale as upstream; reduced motion removes geometry. The host scene uses a local considered-duration reveal, not browser full-page snapshots; gallery chrome switches directly.",
    )],
    responsive: &[Bilingual::new(
        "同时支持带文案标准按钮与紧凑纯图标按钮，完美适配顶栏与侧栏空间。",
        "Supports both labelled and compact icon-only sizes for headers and sidebars.",
    )],
    performance: &[Bilingual::new(
        "按钮复用 Sun/Moon SVG；局部示例仅在揭幕期间按扫描带裁剪重绘，静止时单次绘制，不调用系统截图。",
        "Sun/Moon SVG buttons; the local scene repaints clipped bands only during a reveal, with one scene paint at rest and no OS capture.",
    )],
    ai_notes: &[Bilingual::new(
        "按 `arc-rust-plan.md` §5 P2 备注，4 个 `theme-switch*` 条目合并为一个组件 + `ThemeSwitchVariant` 枚举，避免重复四份代码。",
        "Per `arc-rust-plan.md` §5 P2, all 4 `theme-switch*` entries are consolidated into one component + `ThemeSwitchVariant`.",
    )],
};

fn paint_scene(
    b: Bounds<Pixels>,
    c: ArcColors,
    title: &str,
    subtitle: &str,
    window: &mut Window,
    cx: &mut App,
) {
    window.paint_quad(fill(b, c.background));
    let rect =
        |x: f32, y: f32, w: f32, h: f32| bounds(b.origin + point(px(x), px(y)), size(px(w), px(h)));
    let w = b.size.width.as_f32();
    window.paint_quad(fill(rect(0.0, 0.0, w, 40.0), c.surface_raised));
    window.paint_quad(fill(rect(0.0, 40.0, w, 1.0), c.border));
    for (text, x, y, font, color) in [
        (title, 16.0, 10.0, Typography::TEXT_SM, c.foreground),
        (subtitle, 16.0, 52.0, Typography::TEXT_XS, c.text_muted),
    ] {
        let text: gpui_kit::SharedString = text.to_owned().into();
        let line = window.text_system().shape_line(
            text.clone(),
            font,
            &[TextRun {
                len: text.len(),
                font: window.text_style().font(),
                color,
                ..Default::default()
            }],
            None,
        );
        let _ = line.paint(
            b.origin + point(px(x), px(y)),
            Spacing::S5,
            TextAlign::Left,
            None,
            window,
            cx,
        );
    }
    let gap = Spacing::S3.as_f32();
    let card_w = (w - 2.0 * Spacing::S4.as_f32() - gap) * 0.5;
    for (i, ratio) in [0.68, 0.42].into_iter().enumerate() {
        let x = Spacing::S4.as_f32() + i as f32 * (card_w + gap);
        window.paint_quad(fill(rect(x, 80.0, card_w, 60.0), c.surface_raised));
        window.paint_quad(fill(
            rect(x + 12.0, 94.0, card_w * ratio, 6.0),
            c.foreground,
        ));
        window.paint_quad(fill(
            rect(x + 12.0, 110.0, card_w - 24.0, 4.0),
            c.border_strong,
        ));
        window.paint_quad(fill(rect(x + 12.0, 122.0, card_w * 0.45, 4.0), c.border));
    }
}

pub struct ThemeSwitchStory {
    last_variant: ThemeSwitchVariant,
    scene_from: ThemeMode,
    scene_to: ThemeMode,
    started_at: f64,
    origin: gpui_kit::Point<Pixels>,
    scene_bounds: Rc<RefCell<Bounds<Pixels>>>,
}

impl ThemeSwitchStory {
    pub fn new() -> Self {
        Self {
            last_variant: ThemeSwitchVariant::Reveal,
            scene_from: ThemeMode::Light,
            scene_to: ThemeMode::Light,
            started_at: f64::NEG_INFINITY,
            origin: point(px(0.0), px(0.0)),
            scene_bounds: Rc::new(RefCell::new(Bounds::default())),
        }
    }

    fn begin_theme_reveal(
        &mut self,
        next: ThemeMode,
        variant: ThemeSwitchVariant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.scene_from = cx.arc_theme().mode;
        self.scene_to = next;
        self.started_at = motion_now(cx);
        let b = *self.scene_bounds.borrow();
        let mouse = window.mouse_position();
        self.origin = point(
            (mouse.x - b.left()).clamp(px(0.0), b.size.width),
            (mouse.y - b.top()).clamp(px(0.0), b.size.height),
        );
        let accent = cx.arc_theme().accent;
        install_arc_theme(next, accent, cx);
        self.last_variant = variant;
        cx.notify();
    }
}

impl Render for ThemeSwitchStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let mode = cx.arc_theme().mode;
        let motion = cx.arc_theme().motion;
        let reduced = is_reduced_motion(cx);
        let now = motion_now(cx);
        let raw = ((now - self.started_at) / motion.duration.considered.as_secs_f64())
            .clamp(0.0, 1.0) as f32;
        let progress = if reduced {
            1.0
        } else {
            CubicBezier::from_spec(motion.ease.in_out).sample(raw)
        };
        if raw < 1.0 && !reduced {
            window.request_animation_frame();
        }
        if raw >= 1.0 || reduced {
            self.scene_from = mode;
            self.scene_to = mode;
        }
        let from = ArcColors::resolve(self.scene_from, cx.arc_theme().accent);
        let to = ArcColors::resolve(self.scene_to, cx.arc_theme().accent);
        let variant = self.last_variant;
        let origin = self.origin;
        let scene_measure = self.scene_bounds.clone();
        let title = locale.text("外观工作台", "Appearance studio");
        let subtitle = locale.text("同一页面 · 两套主题", "One scene · two themes");
        let scene = canvas(
            move |b, _, _| {
                *scene_measure.borrow_mut() = b;
                b
            },
            move |b, _, window, cx| {
                if progress >= 1.0 {
                    paint_scene(b, to, title, subtitle, window, cx);
                    return;
                }
                paint_scene(b, from, title, subtitle, window, cx);
                let kind = match variant {
                    ThemeSwitchVariant::Reveal => RevealMask::Radial {
                        origin: b.origin + origin,
                    },
                    ThemeSwitchVariant::Eclipse => RevealMask::Sweep,
                    ThemeSwitchVariant::Split => RevealMask::Split,
                    ThemeSwitchVariant::Rise => RevealMask::Rise,
                };
                for region in reveal_regions(b, kind, progress, T::MASK_BAND) {
                    window.with_content_mask(Some(ContentMask { bounds: region }), |window| {
                        paint_scene(b, to, title, subtitle, window, cx)
                    });
                }
            },
        )
        .w_full()
        .h(T::SCENE_HEIGHT);

        // 直接落在固定预览框里：再套一层卡片会变成“框里还有框”，
        // 也会把两行开关挤到卡片右侧。
        let preview = div()
            .flex()
            .flex_col()
            .items_center()
            .w_full().max_w(T::SCENE_WIDTH)
            .gap(Spacing::S3)
            .child(scene)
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
                            .theme(mode)
                            .variant(variant)
                            .label(label)
                            .on_theme_change(cx.listener(
                                |this, (next, var): &(ThemeMode, ThemeSwitchVariant), window, cx| {
                                    this.begin_theme_reveal(*next, *var, window, cx);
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
                            .theme(mode)
                            .variant(ThemeSwitchVariant::Reveal)
                            .icon_only(true)
                            .on_theme_change(cx.listener(
                                |this, (next, _): &(ThemeMode, ThemeSwitchVariant), _, cx| {
                                    let accent = cx.arc_theme().accent;
                                    install_arc_theme(*next, accent, cx);
                                    this.scene_from = *next;
                                    this.scene_to = *next;
                                    this.started_at = f64::NEG_INFINITY;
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
                                locale.text("直接切换（无揭幕） · 当前预览", "Direct toggle (no reveal) · preview"),
                                mode,
                                self.last_variant.registry_id()
                            )),
                    ),
            )
            .child(div().text_size(Typography::TEXT_XS).text_color(colors.text_muted)
                .child(locale.text("局部场景揭幕：扩散 / 横扫 / 中央展开 / 底部升起；画廊其余区域直接换色。", "Local scene: radial / sweep / split / rise; gallery chrome switches directly.")));

        ComponentDocPage::new(&THEME_SWITCH_DOC, preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use arc_tokens::{Accent, Locale, install_arc_theme, set_locale};
    use gpui_kit::{TestAppContext, test::TestWindowExt as _};

    #[gpui_kit::test]
    fn theme_switch_variants_start_scene_but_direct_icon_does_not(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::EnUs, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| ThemeSwitchStory::new());
        cx.simulate_resize(size(px(900.0), px(900.0)));
        for variant in ThemeSwitchVariant::ALL {
            cx.update(|window, cx| {
                window.render_frame(cx);
                window.render_frame(cx);
                let old = cx.arc_theme().mode;
                window.click(format!("story-ts-{}", variant.registry_id()), cx);
                window.render_frame(cx);
                assert_eq!(view.read(cx).last_variant, variant);
                assert_eq!(view.read(cx).scene_from, old);
                assert_ne!(view.read(cx).scene_to, old);
                assert!(view.read(cx).started_at.is_finite());
                let b = *view.read(cx).scene_bounds.borrow();
                let frame = window.find("doc-preview-frame-theme-switch").bounds();
                assert!(b.top() >= frame.top() && b.bottom() <= frame.bottom());
                window.click("story-ts-icon-only", cx);
                window.render_frame(cx);
                assert_eq!(view.read(cx).scene_from, view.read(cx).scene_to);
                assert!(!view.read(cx).started_at.is_finite());
                let icon = window.find("story-ts-icon-only").bounds();
                assert_eq!(icon.size.width, T::ICON_BUTTON);
                assert_eq!(icon.size.height, T::ICON_BUTTON);
            });
        }
    }

    #[gpui_kit::test]
    fn theme_switch_scene_respects_slow_motion_and_settles(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_motion::set_time_scale(0.25, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| ThemeSwitchStory::new());
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.click("story-ts-theme-switch-rise", cx);
            window.render_frame(cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(600));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).scene_from, ThemeMode::Light);
            assert_eq!(view.read(cx).scene_to, ThemeMode::Dark);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).scene_from, ThemeMode::Dark);
            assert_eq!(view.read(cx).scene_to, ThemeMode::Dark);
        });
    }

    #[gpui_kit::test]
    fn theme_switch_reduced_motion_skips_scene_reveal(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| ThemeSwitchStory::new());
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            window.click("story-ts-theme-switch-rise", cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).scene_from, ThemeMode::Dark);
            assert_eq!(view.read(cx).scene_to, ThemeMode::Dark);
        });
    }
}
