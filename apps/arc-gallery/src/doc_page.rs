//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reusable `uiarc.dev`-style component documentation page shell for `arc-gallery`.
//!
//! Renders all 15 sections consistently in `zh-CN` and `en-US`:
//! 1. 名称 (Name)
//! 2. 介绍 (Description)
//! 3. 预览 (Preview) & 4. 代码 (Code) — interactive Preview / Code tab showcase
//! 5. 何时使用 (When to use)
//! 6. 何时不使用 (When not to use)
//! 7. 安装 (Installation — Cargo CLI & Cargo.toml commands for `arc-gpui` / individual crate)
//! 8. 用途 (Usage)
//! 9. API 参考 (API Reference)
//! 10. 键盘交互 (Keyboard interaction)
//! 11. 可达性 (Accessibility)
//! 12. 运动 (Motion)
//! 13. 响应行为 (Responsive behavior)
//! 14. 性能 (Performance)
//! 15. 人工智能笔记 (AI notes)

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography};
use gpui_kit::{
    AnyElement, App, BorderStyle, ClipboardItem, Corners, Edges, ElementId, IntoElement,
    ParentElement, RenderOnce, ScrollEvent, ScrollHandle, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, canvas, div, point, prelude::*, px, quad,
    size,
};

/// Bilingual static copy pair (`zh-CN` / `en-US`).
#[derive(Clone, Copy, Debug)]
pub struct Bilingual {
    pub zh: &'static str,
    pub en: &'static str,
}

impl Bilingual {
    pub const fn new(zh: &'static str, en: &'static str) -> Self {
        Self { zh, en }
    }

    pub const fn get(self, locale: Locale) -> &'static str {
        locale.text(self.zh, self.en)
    }
}

/// One row in the component `API 参考 / API Reference` table.
#[derive(Clone, Copy, Debug)]
pub struct ApiPropDoc {
    pub name: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
    pub description: Bilingual,
}

/// One row in the component `键盘交互 / Keyboard interaction` table.
#[derive(Clone, Copy, Debug)]
pub struct KeyBindingDoc {
    pub key: &'static str,
    pub action: Bilingual,
}

/// Complete `uiarc.dev`-parity metadata for one component page in `arc-gallery`.
#[derive(Clone, Copy, Debug)]
pub struct ComponentDoc {
    pub id: &'static str,
    pub stage: &'static str,
    pub registry_id: &'static str,
    pub name: Bilingual,
    pub description: Bilingual,
    pub preview_code: &'static str,
    pub when_to_use: &'static [Bilingual],
    pub when_not_to_use: &'static [Bilingual],
    pub usage_intro: Bilingual,
    pub usage_code: &'static str,
    pub api_props: &'static [ApiPropDoc],
    pub keyboard: &'static [KeyBindingDoc],
    pub accessibility: &'static [Bilingual],
    pub motion: &'static [Bilingual],
    pub responsive: &'static [Bilingual],
    pub performance: &'static [Bilingual],
    pub ai_notes: &'static [Bilingual],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum InstallTab {
    #[default]
    Cli,
    CargoToml,
}

#[derive(Clone, Default)]
struct DocPageState {
    show_code: bool,
    install_tab: InstallTab,
    copied_preview: bool,
    copied_install: bool,
    copied_usage: bool,
    preview_code_scroll: ScrollHandle,
    install_code_scroll: ScrollHandle,
    usage_code_scroll: ScrollHandle,
}

/// 根据组件元数据生成对应的安装命令（统一入口 `arc-gpui` + 按需子包）。
fn install_snippets(doc: &ComponentDoc, locale: Locale) -> (&'static str, String, String) {
    let (label, mut cli, mut toml) = match doc.id {
        "flow-canvas" => {
            let cli = match locale {
                Locale::ZhCn => {
                    "# 推荐：统一入口包（默认包含节点工作流画布）\ncargo add arc-gpui\n\n# 或仅安装工作流画布与图内核\ncargo add arc-flow arc-flow-core"
                        .to_string()
                }
                Locale::EnUs => {
                    "# Recommended: all-in-one facade crate (includes flow canvas by default)\ncargo add arc-gpui\n\n# Or install the flow canvas & graph kernel directly\ncargo add arc-flow arc-flow-core"
                        .to_string()
                }
            };
            let toml = match locale {
                Locale::ZhCn => {
                    "# 推荐：单包一键引入（含 UI 组件、令牌、动效与工作流画布）\n[dependencies]\narc-gpui = \"0.1\"\n\n# 或按需仅引入工作流子包\n# arc-flow = \"0.1\"\n# arc-flow-core = \"0.1\""
                        .to_string()
                }
                Locale::EnUs => {
                    "# Recommended: all-in-one facade (UI, tokens, motion & flow canvas)\n[dependencies]\narc-gpui = \"0.1\"\n\n# Or depend on the flow crates directly\n# arc-flow = \"0.1\"\n# arc-flow-core = \"0.1\""
                        .to_string()
                }
            };
            ("arc-gpui / arc-flow", cli, toml)
        }
        "p0-motion" => {
            let cli = match locale {
                Locale::ZhCn => {
                    "# 推荐：统一入口包（包含动效引擎与全部 UI 组件）\ncargo add arc-gpui\n\n# 或仅安装动效引擎与设计令牌\ncargo add arc-motion arc-tokens"
                        .to_string()
                }
                Locale::EnUs => {
                    "# Recommended: all-in-one facade crate (motion + UI + tokens)\ncargo add arc-gpui\n\n# Or install motion primitives & design tokens only\ncargo add arc-motion arc-tokens"
                        .to_string()
                }
            };
            let toml = match locale {
                Locale::ZhCn => {
                    "# 推荐：单包一键引入\n[dependencies]\narc-gpui = \"0.1\"\n\n# 或按需仅引入物理动效与设计令牌\n# arc-motion = \"0.1\"\n# arc-tokens = \"0.1\""
                        .to_string()
                }
                Locale::EnUs => {
                    "# Recommended: all-in-one facade\n[dependencies]\narc-gpui = \"0.1\"\n\n# Or depend on motion & tokens directly\n# arc-motion = \"0.1\"\n# arc-tokens = \"0.1\""
                        .to_string()
                }
            };
            ("arc-gpui / arc-motion", cli, toml)
        }
        _ => {
            let cli = match locale {
                Locale::ZhCn => format!(
                    "# 推荐：统一入口包（含 {} 及全部 120+ 组件与画布）\ncargo add arc-gpui\n\n# 或仅安装 UI 组件库（已重导出 tokens 与 motion）\ncargo add arc-ui",
                    doc.registry_id
                ),
                Locale::EnUs => format!(
                    "# Recommended: all-in-one facade (includes {} & all 120+ components)\ncargo add arc-gpui\n\n# Or install the UI component crate directly (re-exports tokens & motion)\ncargo add arc-ui",
                    doc.registry_id
                ),
            };
            let toml = match locale {
                Locale::ZhCn => format!(
                    "# 推荐：单包一键引入（含 {}）\n[dependencies]\narc-gpui = \"0.1\"\n\n# 或仅引入 UI 组件库（无需工作流画布时更轻量）\n# arc-ui = \"0.1\"",
                    doc.registry_id
                ),
                Locale::EnUs => format!(
                    "# Recommended: all-in-one facade (includes {})\n[dependencies]\narc-gpui = \"0.1\"\n\n# Or install arc-ui directly without the flow canvas\n# arc-ui = \"0.1\"",
                    doc.registry_id
                ),
            };
            ("arc-gpui / arc-ui", cli, toml)
        }
    };
    // 安装片段指向已发布的 SDK 版本（与 Gallery 应用版本解耦），避免发行包提示不存在的版本。
    cli = cli
        .lines()
        .map(|line| {
            if let Some(packages) = line.strip_prefix("cargo add ") {
                format!(
                    "cargo add {}",
                    packages
                        .split_whitespace()
                        .map(|package| format!("{package}@{}", crate::home::SDK_VERSION))
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    toml = toml.replace("\"0.1\"", &format!("\"{}\"", crate::home::SDK_VERSION));
    (label, cli, toml)
}

#[cfg(test)]
mod installation_tests {
    use super::*;

    const DOC: ComponentDoc = ComponentDoc {
        id: "command-palette",
        stage: "P7",
        registry_id: "command-palette",
        name: Bilingual::new("命令面板", "Command palette"),
        description: Bilingual::new("", ""),
        preview_code: "",
        when_to_use: &[],
        when_not_to_use: &[],
        usage_intro: Bilingual::new("", ""),
        usage_code: "",
        api_props: &[],
        keyboard: &[],
        accessibility: &[],
        motion: &[],
        responsive: &[],
        performance: &[],
        ai_notes: &[],
    };

    #[test]
    fn release_installation_matches_published_sdk_version_in_both_locales() {
        for locale in [Locale::ZhCn, Locale::EnUs] {
            for id in [
                "command-palette",
                "notification-center",
                "flow-canvas",
                "p0-motion",
            ] {
                let doc = ComponentDoc { id, ..DOC };
                let (_, cli, toml) = install_snippets(&doc, locale);
                assert!(cli.contains(&format!("cargo add arc-gpui@{}", crate::home::SDK_VERSION)));
                assert!(toml.contains(&format!("arc-gpui = \"{}\"", crate::home::SDK_VERSION)));
                assert!(!cli.contains("--path"));
                assert!(!toml.contains("0.1\""));
            }
        }
    }
}

/// Gallery 本地展示策略，不改变 SDK 组件的尺寸或窗口级浮层语义。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewSize {
    Standard,
    Large,
    Canvas,
}

impl PreviewSize {
    pub fn height(self) -> gpui_kit::Pixels {
        px(match self {
            Self::Standard => 360.0,
            Self::Large => 560.0,
            Self::Canvas => 720.0,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewAlign {
    Center,
    Start,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewScroll {
    Both,
    Vertical,
}

#[derive(Clone, Copy, Debug)]
pub struct PreviewConfig {
    pub size: PreviewSize,
    pub vertical: PreviewAlign,
    pub horizontal: PreviewAlign,
    pub scroll: PreviewScroll,
}

impl Default for PreviewConfig {
    fn default() -> Self {
        Self {
            size: PreviewSize::Standard,
            vertical: PreviewAlign::Center,
            horizontal: PreviewAlign::Center,
            scroll: PreviewScroll::Both,
        }
    }
}

impl PreviewConfig {
    /// 分类只影响 Gallery 展示；弹出层/模态层仍由组件自身挂到窗口。
    fn for_doc(doc: &ComponentDoc) -> Self {
        let size = match doc.id {
            "flow-canvas" | "graph-canvas" => PreviewSize::Canvas,
            "calendar"
            | "date-range-picker"
            | "rich-text-editor"
            | "resizable-panels"
            | "scroll-area"
            | "tree-view"
            | "tree-table"
            | "sortable-data-table"
            | "chat-thread"
            | "comment-thread"
            | "timeline"
            | "card-stack"
            | "image-compare"
            | "carousel"
            | "command-palette"
            | "onboarding-checklist"
            | "cookie-consent"
            | "in-view-title"
            | "text-reveal"
            | "elastic-slider"
            | "fold-text"
            | "folder-float"
            | "accordion-gallery"
            | "music-player"
            | "option-wheel"
            | "reflective-card"
            | "branched-menu"
            | "stroke-text"
            | "button" => PreviewSize::Large,
            _ if doc.stage == "P7" || doc.id.ends_with("-chart") => PreviewSize::Large,
            _ => PreviewSize::Standard,
        };
        // 弹性滑块只有三条控件，撑不满 Large，垂直居中比贴顶稳定。
        let centered = size == PreviewSize::Standard
            || doc.id == "elastic-slider"
            || doc.id == "stroke-text"
            || doc.id == "fold-text"
            || doc.id == "folder-float"
            || doc.id == "music-player"
            || doc.id == "option-wheel"
            || doc.id == "reflective-card"
            || doc.id == "branched-menu"
            || doc.id == "accordion-gallery";
        Self {
            size,
            vertical: if centered {
                PreviewAlign::Center
            } else {
                PreviewAlign::Start
            },
            horizontal: if matches!(
                doc.id,
                "flow-canvas" | "graph-canvas" | "rich-text-editor" | "in-view-title"
            ) {
                PreviewAlign::Start
            } else {
                PreviewAlign::Center
            },
            scroll: if doc.id == "in-view-title" {
                PreviewScroll::Vertical
            } else {
                PreviewScroll::Both
            },
        }
    }
}

/// 固定预览区只裁剪普通内容；SDK 的 deferred 浮层继续在窗口层绘制和命中。
#[derive(IntoElement)]
struct PreviewFrame {
    id: ElementId,
    config: PreviewConfig,
    content: AnyElement,
}

impl RenderOnce for PreviewFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let frame_id = self.id.clone();
        let scroll_id = ElementId::NamedChild(frame_id.clone().into(), "scroll".into());
        let content_id = ElementId::NamedChild(frame_id.clone().into(), "content".into());
        let scroll = window.use_keyed_state(
            ElementId::NamedChild(frame_id.clone().into(), "scroll-state".into()),
            cx,
            |_, _| ScrollHandle::new(),
        );
        let scroll = scroll.read(cx).clone();
        // 固定区域保留 padding 与边框；高内容自然增高，以内部滚动访问，不缩放或压扁。
        let height = self.config.size.height();
        let content_height = (height - Spacing::S5 * 2.0 - px(2.0)).max(px(0.0));
        // 预览框自己接管滚轮：内层还能滚就吃掉这次滚轮，避免整页文档被一起拖走；
        // 滚到边界后不再拦截，让滚动链回到文档页。
        let wheel_handler =
            arc_motion::scroll_chain_handler(&scroll, self.config.scroll == PreviewScroll::Both);
        // 滚动提示条画在绘制阶段：只有布局结束后才知道内容到底溢出了多少，
        // 放在 render 里读只能拿到上一帧（首帧永远没有滚动条）。
        let bar_scroll = scroll.clone();
        let bar_color = colors.border_strong;
        let scrollbar = canvas(
            |_, _, _| {},
            move |rect, _, window, _| {
                let max = bar_scroll.max_offset();
                let viewport = rect.size.height;
                if max.y <= px(0.0) || viewport <= px(0.0) {
                    return;
                }
                let visible = (viewport / (viewport + max.y)).clamp(0.0, 1.0);
                let thumb_height = (viewport * visible).max(px(28.0));
                let travel = (viewport - thumb_height).max(px(0.0));
                let progress = (-bar_scroll.offset().y / max.y).clamp(0.0, 1.0);
                window.paint_quad(quad(
                    gpui_kit::Bounds {
                        origin: point(rect.origin.x, rect.origin.y + travel * progress),
                        size: size(rect.size.width, thumb_height),
                    },
                    Corners::all(px(1.5)),
                    bar_color,
                    Edges::all(px(0.0)),
                    bar_color,
                    BorderStyle::Solid,
                ));
            },
        )
        .absolute()
        .top(Spacing::S5)
        .right(px(3.0))
        .w(px(3.0))
        .h(content_height);
        div()
            .id(frame_id)
            .test_support()
            .relative()
            .w_full()
            .min_w_0()
            .h(height)
            .flex_none()
            .rounded(Radii::PANEL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_raised)
            .child(
                div()
                    .id(scroll_id)
                    .test_support()
                    .size_full()
                    .rounded(Radii::PANEL)
                    .track_scroll(&scroll)
                    .when(self.config.scroll == PreviewScroll::Both, |s| {
                        s.overflow_scroll()
                    })
                    .when(self.config.scroll == PreviewScroll::Vertical, |s| {
                        s.overflow_y_scroll()
                    })
                    .on_scroll(wheel_handler)
                    .p(Spacing::S5)
                    .child(
                        div()
                            .id(content_id)
                            .test_support()
                            .w_full()
                            .min_w_0()
                            .min_h(content_height)
                            .flex()
                            .flex_col()
                            // 内容高于可视区时不能再纵向居中：居中会把上半截顶到
                            // 滚动起点之外，滚到底也找不回来。
                            .when(self.config.vertical == PreviewAlign::Center, |s| {
                                s.justify_center()
                            })
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .flex_none()
                                    .flex()
                                    .flex_col()
                                    .when(self.config.horizontal == PreviewAlign::Center, |s| {
                                        s.items_center()
                                    })
                                    .child(self.content),
                            ),
                    ),
            )
            .child(scrollbar)
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use arc_tokens::{Accent, ThemeMode, install_arc_theme};
    use gpui_kit::{
        Context, InputEvent, Render, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, size,
        test::{TestEventExt as _, TestWindowExt as _},
    };

    struct OverflowHost;

    impl Render for OverflowHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(PreviewFrame {
                    id: "overflow-preview".into(),
                    config: PreviewConfig::default(),
                    content: div()
                        .h(px(720.0))
                        .flex_none()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(div().child("顶部"))
                        .child(
                            div()
                                .id("overflow-bottom")
                                .test_support()
                                .h(px(30.0))
                                .child("底部"),
                        )
                        .into_any_element(),
                })
                .child(
                    div()
                        .id("after-preview")
                        .test_support()
                        .h(px(30.0))
                        .child("后续文档"),
                )
        }
    }

    struct NestedScrollHost {
        document: ScrollHandle,
        list: ScrollHandle,
    }

    impl Render for NestedScrollHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .id("nested-document")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.document)
                .child(PreviewFrame {
                    id: "nested-preview".into(),
                    config: PreviewConfig::default(),
                    content: div()
                        .id("nested-list")
                        .test_support()
                        .w_full()
                        .h(px(180.0))
                        .overflow_y_scroll()
                        .track_scroll(&self.list)
                        .on_scroll(arc_motion::scroll_chain_handler(&self.list, false))
                        .child(div().h(px(900.0)).flex_none())
                        .into_any_element(),
                })
                .child(div().h(px(1600.0)).flex_none())
        }
    }

    #[gpui_kit::test]
    fn nested_preview_scroll_consumes_wheel_until_child_boundary(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let document = ScrollHandle::new();
        let list = ScrollHandle::new();
        let (_, window) = cx.add_window_view(|_, _| NestedScrollHost {
            document: document.clone(),
            list: list.clone(),
        });
        window.simulate_resize(size(px(700.0), px(800.0)));
        window.update(|w, cx| {
            w.render_frame(cx);
            let position = w.find("nested-list").bounds().center();
            w.pointer_move(position, None, cx);
            for delta in [-60.0, -2000.0, -60.0] {
                let before = list.offset();
                w.dispatch_event(
                    ScrollEvent {
                        position,
                        delta: ScrollDelta::Pixels(point(px(0.0), px(delta))),
                        modifiers: Default::default(),
                        touch_phase: TouchPhase::Moved,
                        source: Default::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
                w.render_frame(cx);
                if delta != -60.0 || before.y == px(0.0) {
                    assert_eq!(
                        document.offset().y,
                        px(0.0),
                        "内层移动（含到边界的那次）不能同时滚动文档"
                    );
                    assert!(list.offset().y < before.y);
                } else {
                    assert!(document.offset().y < px(0.0), "已在边界才交还文档");
                }
            }
            let document_before = document.offset();
            let position = w.find("nested-list").bounds().center();
            w.pointer_move(position, None, cx);
            for (index, delta) in [30.0, 2000.0, 30.0].into_iter().enumerate() {
                w.dispatch_event(
                    ScrollEvent {
                        position,
                        delta: ScrollDelta::Pixels(point(px(0.0), px(delta))),
                        modifiers: Default::default(),
                        touch_phase: TouchPhase::Moved,
                        source: Default::default(),
                    }
                    .to_platform_input(),
                    cx,
                );
                w.render_frame(cx);
                if index < 2 {
                    assert_eq!(
                        document.offset(),
                        document_before,
                        "向上滚动及到顶那次不能带走文档"
                    );
                } else {
                    assert!(
                        document.offset().y > document_before.y,
                        "已在顶部才交还向上滚动"
                    );
                }
            }
        });
    }

    #[gpui_kit::test]
    fn fixed_preview_scrolls_tall_content_without_moving_document(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (_, cx) = cx.add_window_view(|_, _| OverflowHost);
        cx.simulate_resize(size(px(420.0), px(800.0)));
        cx.update(|w, cx| {
            w.render_frame(cx);
            let frame = w.find("overflow-preview").bounds();
            let after = w.find("after-preview").bounds();
            let bottom = w.find("overflow-bottom").bounds();
            assert_eq!(frame.size.height, px(360.0));
            assert!(bottom.top() > frame.bottom());
            w.pointer_move(frame.center(), None, cx);
            w.dispatch_event(
                ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(-600.0))),
                    modifiers: Default::default(),
                    touch_phase: TouchPhase::Moved,
                    source: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            w.render_frame(cx);
            let scrolled_bottom = w.find("overflow-bottom").bounds();
            assert!(scrolled_bottom.bottom() <= frame.bottom());
            assert!(scrolled_bottom.top() >= frame.top());
            assert_eq!(w.find("overflow-preview").bounds(), frame);
            assert_eq!(w.find("after-preview").bounds(), after);
        });
    }
}

/// Reusable `uiarc.dev`-style documentation page element wrapping any live component preview.
#[derive(IntoElement)]
pub struct ComponentDocPage {
    doc: &'static ComponentDoc,
    preview: AnyElement,
    preview_config: Option<PreviewConfig>,
    preview_controls: Option<AnyElement>,
    preview_panel: Option<AnyElement>,
}

impl ComponentDocPage {
    pub fn new(doc: &'static ComponentDoc, preview: impl IntoElement) -> Self {
        Self {
            doc,
            preview: preview.into_any_element(),
            preview_config: Some(PreviewConfig::for_doc(doc)),
            preview_controls: None,
            preview_panel: None,
        }
    }

    /// 默认所有文档页使用分类预览策略，页面可以显式覆盖展示配置。
    pub fn preview_frame(mut self, config: PreviewConfig) -> Self {
        self.preview_config = Some(config);
        self
    }

    /// 演示控制位于预览区外，使用 Story 的同一份状态驱动内部组件。
    pub fn preview_controls(mut self, controls: impl IntoElement) -> Self {
        self.preview_controls = Some(controls.into_any_element());
        self
    }

    /// 参数面板放在展示框下方：配置多行时不把预览挤出首屏（参照 uiarc.dev 的 Customize）。
    pub fn preview_panel(mut self, panel: impl IntoElement) -> Self {
        self.preview_panel = Some(panel.into_any_element());
        self
    }

    fn section_heading(title: &'static str, colors: arc_tokens::ArcColors) -> AnyElement {
        div()
            .text_size(Typography::TEXT_BASE)
            .font_semibold()
            .text_color(colors.foreground)
            .child(title)
            .into_any_element()
    }

    fn bullet_list(
        items: &'static [Bilingual],
        locale: Locale,
        marker: &'static str,
        marker_color: gpui_kit::Hsla,
        colors: arc_tokens::ArcColors,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(Spacing::S2)
            .children(items.iter().map(|item| {
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap(Spacing::S2)
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_secondary)
                    .child(div().flex_none().text_color(marker_color).child(marker))
                    .child(div().flex_1().min_w_0().child(item.get(locale)))
            }))
            .into_any_element()
    }

    fn code_block(
        code: impl Into<String>,
        lang_label: &'static str,
        copy_id: ElementId,
        scroll_handle: ScrollHandle,
        copied: bool,
        presentation: (Locale, arc_tokens::ArcColors),
        on_copy: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AnyElement {
        let (locale, colors) = presentation;
        let code = code.into();
        let copy_payload = code.clone();
        let hover_bg = colors.surface;
        let scroll_id = ElementId::NamedChild(copy_id.clone().into(), "code-scroll".into());
        let scroll_handle_on_scroll = scroll_handle.clone();
        div()
            .flex()
            .flex_col()
            .rounded(Radii::CONTROL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_muted)
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(Spacing::S4)
                    .py(Spacing::S2)
                    .border_b_1()
                    .border_color(colors.border_subtle)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(lang_label),
                    )
                    .child(
                        div()
                            .id(copy_id)
                            .test_support()
                            .px(Spacing::S2)
                            .py(px(2.0))
                            .rounded(Radii::PILL)
                            .border_1()
                            .border_color(if copied { colors.accent } else { colors.border })
                            .bg(if copied {
                                colors.accent_subtle
                            } else {
                                colors.surface_raised
                            })
                            .hover(move |s| s.bg(hover_bg))
                            .text_size(Typography::TEXT_XS)
                            .text_color(if copied {
                                colors.accent_strong
                            } else {
                                colors.text_secondary
                            })
                            .cursor_pointer()
                            .on_click(move |_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    copy_payload.clone(),
                                ));
                                on_copy(window, cx);
                            })
                            .child(if copied {
                                locale.text("已复制", "Copied")
                            } else {
                                locale.text("复制代码", "Copy")
                            }),
                    ),
            )
            .child(
                div()
                    .id(scroll_id)
                    .w_full()
                    .track_scroll(&scroll_handle)
                    .overflow_x_scroll()
                    .on_scroll(move |event: &ScrollEvent, window, cx| {
                        if event.modifiers.shift {
                            let delta = event.delta.pixel_delta(window.line_height());
                            let dx = if delta.x != px(0.0) { delta.x } else { delta.y };
                            if dx != px(0.0) {
                                let offset = scroll_handle_on_scroll.offset();
                                let max_offset = scroll_handle_on_scroll.max_offset();
                                let min_x = (-max_offset.x).min(px(0.0));
                                let next_x = (offset.x + dx).clamp(min_x, px(0.0));
                                scroll_handle_on_scroll.set_offset(point(next_x, offset.y));
                            }
                            cx.stop_propagation();
                            window.refresh();
                        }
                    })
                    .p(Spacing::S4)
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.foreground)
                    .children(code.lines().map(|line| {
                        div().whitespace_nowrap().child(if line.is_empty() {
                            SharedString::from(" ")
                        } else {
                            SharedString::from(line.to_string())
                        })
                    })),
            )
            .into_any_element()
    }
}

impl RenderOnce for ComponentDocPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let doc = self.doc;

        let state_id = ElementId::Name(SharedString::from(format!("doc-page-state-{}", doc.id)));
        let state = window.use_keyed_state(state_id, cx, |_, _| DocPageState::default());
        let snap = state.read(cx).clone();

        let preview_tab_id =
            ElementId::Name(SharedString::from(format!("doc-tab-preview-{}", doc.id)));
        let code_tab_id = ElementId::Name(SharedString::from(format!("doc-tab-code-{}", doc.id)));
        let install_cli_tab_id =
            ElementId::Name(SharedString::from(format!("doc-install-cli-{}", doc.id)));
        let install_toml_tab_id =
            ElementId::Name(SharedString::from(format!("doc-install-toml-{}", doc.id)));
        let copy_preview_id =
            ElementId::Name(SharedString::from(format!("doc-copy-preview-{}", doc.id)));
        let copy_install_id =
            ElementId::Name(SharedString::from(format!("doc-copy-install-{}", doc.id)));
        let copy_usage_id =
            ElementId::Name(SharedString::from(format!("doc-copy-usage-{}", doc.id)));

        let state_preview = state.clone();
        let state_code = state.clone();
        let state_install_cli = state.clone();
        let state_install_toml = state.clone();
        let state_copy_preview = state.clone();
        let state_copy_install = state.clone();
        let state_copy_usage = state.clone();
        let tab_hover = colors.surface_muted;
        let (install_pkg_badge, install_cli_cmd, install_toml_cmd) = install_snippets(doc, locale);

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            // 1. 名称 (Name) + 2. 介绍 (Description)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_2XL)
                                    .font_semibold()
                                    .text_color(colors.foreground)
                                    .child(doc.name.get(locale)),
                            )
                            .child(
                                div()
                                    .px(Spacing::S2)
                                    .py(px(2.0))
                                    .rounded(Radii::PILL)
                                    .border_1()
                                    .border_color(colors.border)
                                    .bg(colors.surface_muted)
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(format!("{} · {}", doc.stage, doc.registry_id)),
                            ),
                    )
                    .child(
                        div()
                            .max_w(px(660.0))
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(doc.description.get(locale)),
                    ),
            )
            // 3. 预览 (Preview) & 4. 代码 (Code)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(Spacing::S1)
                                    .p(px(3.0))
                                    .rounded(Radii::CONTROL)
                                    .border_1()
                                    .border_color(colors.border)
                                    .bg(colors.surface_muted)
                                    .child(
                                        div()
                                            .id(preview_tab_id)
                                            .test_support()
                                            .px(Spacing::S3)
                                            .py(Spacing::S1)
                                            .rounded(px(6.0))
                                            .bg(if !snap.show_code {
                                                colors.surface
                                            } else {
                                                gpui_kit::Hsla::transparent_black()
                                            })
                                            .when(snap.show_code, |this| {
                                                this.hover(move |s| s.bg(tab_hover))
                                            })
                                            .text_size(Typography::TEXT_XS)
                                            .font_semibold()
                                            .text_color(if !snap.show_code {
                                                colors.foreground
                                            } else {
                                                colors.text_muted
                                            })
                                            .cursor_pointer()
                                            .on_click(move |_, window, cx| {
                                                state_preview.update(cx, |s, _| {
                                                    s.show_code = false;
                                                    s.copied_preview = false;
                                                });
                                                window.refresh();
                                            })
                                            .child(locale.text("预览", "Preview")),
                                    )
                                    .child(
                                        div()
                                            .id(code_tab_id)
                                            .test_support()
                                            .px(Spacing::S3)
                                            .py(Spacing::S1)
                                            .rounded(px(6.0))
                                            .bg(if snap.show_code {
                                                colors.surface
                                            } else {
                                                gpui_kit::Hsla::transparent_black()
                                            })
                                            .when(!snap.show_code, |this| {
                                                this.hover(move |s| s.bg(tab_hover))
                                            })
                                            .text_size(Typography::TEXT_XS)
                                            .font_semibold()
                                            .text_color(if snap.show_code {
                                                colors.foreground
                                            } else {
                                                colors.text_muted
                                            })
                                            .cursor_pointer()
                                            .on_click(move |_, window, cx| {
                                                state_code.update(cx, |s, _| {
                                                    s.show_code = true;
                                                });
                                                window.refresh();
                                            })
                                            .child(locale.text("代码", "Code")),
                                    ),
                            ),
                    )
                    .child(if snap.show_code {
                        Self::code_block(
                            doc.preview_code,
                            "Rust · GPUI Kit",
                            copy_preview_id,
                            snap.preview_code_scroll.clone(),
                            snap.copied_preview,
                            (locale, colors),
                            move |window, cx| {
                                state_copy_preview.update(cx, |s, _| {
                                    s.copied_preview = true;
                                });
                                window.refresh();
                            },
                        )
                    } else {
                        let preview = match self.preview_config {
                            Some(config) => PreviewFrame {
                                id: format!("doc-preview-frame-{}", doc.id).into(),
                                config,
                                content: self.preview,
                            }
                            .into_any_element(),
                            None => self.preview,
                        };
                        match self.preview_controls {
                            Some(controls) => div()
                                .w_full()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(Spacing::S3)
                                // 演示控制有明确归属：一条浅色工具条 + “演示”标签，
                                // 而不是漂在标签页和展示框之间的一行无主文字。
                                .child(
                                    div()
                                        .id(ElementId::Name(
                                            format!("doc-preview-controls-{}", doc.id).into(),
                                        ))
                                        .test_support()
                                        .w_full()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(Spacing::S2)
                                        .px(Spacing::S3)
                                        .py(px(6.0))
                                        .rounded(Radii::CONTROL)
                                        .bg(colors.surface_muted)
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(5.0))
                                                .pr(Spacing::S2)
                                                .text_size(Typography::TEXT_XS)
                                                .text_color(colors.text_muted)
                                                .child(
                                                    div()
                                                        .size(px(5.0))
                                                        .rounded(Radii::PILL)
                                                        .bg(colors.accent_strong),
                                                )
                                                .child(locale.text("演示", "Demo")),
                                        )
                                        .child(
                                            div()
                                                .w(px(1.0))
                                                .h(px(14.0))
                                                .bg(colors.border)
                                                .flex_none(),
                                        )
                                        .child(controls),
                                )
                                .child(preview)
                                .into_any_element(),
                            None => preview,
                        }
                    }),
            )
            .when_some(self.preview_panel, |el, panel| el.child(panel))
            // 5. 何时使用 (When to use) & 6. 何时不使用 (When not to use)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(280.0))
                            .p(Spacing::S5)
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_raised)
                            .flex()
                            .flex_col()
                            .gap(Spacing::S3)
                            .child(Self::section_heading(
                                locale.text("何时使用", "When to use"),
                                colors,
                            ))
                            .child(Self::bullet_list(
                                doc.when_to_use,
                                locale,
                                "✓",
                                colors.accent_strong,
                                colors,
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(280.0))
                            .p(Spacing::S5)
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_raised)
                            .flex()
                            .flex_col()
                            .gap(Spacing::S3)
                            .child(Self::section_heading(
                                locale.text("何时不使用", "When not to use"),
                                colors,
                            ))
                            .child(Self::bullet_list(
                                doc.when_not_to_use,
                                locale,
                                "✕",
                                colors.text_muted,
                                colors,
                            )),
                    ),
            )
            // 7. 安装 (Installation — Cargo CLI & Cargo.toml commands)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(Spacing::S3)
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(Spacing::S2)
                                    .child(Self::section_heading(
                                        locale.text("安装", "Installation"),
                                        colors,
                                    ))
                                    .child(
                                        div()
                                            .px(Spacing::S2)
                                            .py(px(2.0))
                                            .rounded(Radii::PILL)
                                            .border_1()
                                            .border_color(colors.border)
                                            .bg(colors.surface_muted)
                                            .text_size(Typography::TEXT_XS)
                                            .text_color(colors.text_muted)
                                            .child(install_pkg_badge),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(Spacing::S1)
                                    .p(px(3.0))
                                    .rounded(Radii::CONTROL)
                                    .border_1()
                                    .border_color(colors.border)
                                    .bg(colors.surface_muted)
                                    .child(
                                        div()
                                            .id(install_cli_tab_id)
                                            .test_support()
                                            .px(Spacing::S3)
                                            .py(Spacing::S1)
                                            .rounded(px(6.0))
                                            .bg(if snap.install_tab == InstallTab::Cli {
                                                colors.surface
                                            } else {
                                                gpui_kit::Hsla::transparent_black()
                                            })
                                            .when(snap.install_tab != InstallTab::Cli, |this| {
                                                this.hover(move |s| s.bg(tab_hover))
                                            })
                                            .text_size(Typography::TEXT_XS)
                                            .font_semibold()
                                            .text_color(if snap.install_tab == InstallTab::Cli {
                                                colors.foreground
                                            } else {
                                                colors.text_muted
                                            })
                                            .cursor_pointer()
                                            .on_click(move |_, window, cx| {
                                                state_install_cli.update(cx, |s, _| {
                                                    s.install_tab = InstallTab::Cli;
                                                    s.copied_install = false;
                                                });
                                                window.refresh();
                                            })
                                            .child("Cargo CLI"),
                                    )
                                    .child(
                                        div()
                                            .id(install_toml_tab_id)
                                            .test_support()
                                            .px(Spacing::S3)
                                            .py(Spacing::S1)
                                            .rounded(px(6.0))
                                            .bg(if snap.install_tab == InstallTab::CargoToml {
                                                colors.surface
                                            } else {
                                                gpui_kit::Hsla::transparent_black()
                                            })
                                            .when(
                                                snap.install_tab != InstallTab::CargoToml,
                                                |this| this.hover(move |s| s.bg(tab_hover)),
                                            )
                                            .text_size(Typography::TEXT_XS)
                                            .font_semibold()
                                            .text_color(
                                                if snap.install_tab == InstallTab::CargoToml {
                                                    colors.foreground
                                                } else {
                                                    colors.text_muted
                                                },
                                            )
                                            .cursor_pointer()
                                            .on_click(move |_, window, cx| {
                                                state_install_toml.update(cx, |s, _| {
                                                    s.install_tab = InstallTab::CargoToml;
                                                    s.copied_install = false;
                                                });
                                                window.refresh();
                                            })
                                            .child("Cargo.toml"),
                                    ),
                            ),
                    )
                    .child(Self::code_block(
                        if snap.install_tab == InstallTab::Cli {
                            install_cli_cmd
                        } else {
                            install_toml_cmd
                        },
                        if snap.install_tab == InstallTab::Cli {
                            "Shell · Cargo"
                        } else {
                            "Cargo.toml"
                        },
                        copy_install_id,
                        snap.install_code_scroll.clone(),
                        snap.copied_install,
                        (locale, colors),
                        move |window, cx| {
                            state_copy_install.update(cx, |s, _| {
                                s.copied_install = true;
                            });
                            window.refresh();
                        },
                    )),
            )
            // 8. 用途 (Usage)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(Self::section_heading(locale.text("用途", "Usage"), colors))
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(doc.usage_intro.get(locale)),
                    )
                    .child(Self::code_block(
                        doc.usage_code,
                        "Rust · GPUI Kit",
                        copy_usage_id,
                        snap.usage_code_scroll.clone(),
                        snap.copied_usage,
                        (locale, colors),
                        move |window, cx| {
                            state_copy_usage.update(cx, |s, _| {
                                s.copied_usage = true;
                            });
                            window.refresh();
                        },
                    )),
            )
            // 9. API 参考 (API Reference)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(Self::section_heading(
                        locale.text("API 参考", "API Reference"),
                        colors,
                    ))
                    .child(
                        div()
                            .w_full()
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_raised)
                            .overflow_hidden()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(Spacing::S3)
                                    .px(Spacing::S4)
                                    .py(Spacing::S2)
                                    .bg(colors.surface_muted)
                                    .border_b_1()
                                    .border_color(colors.border)
                                    .text_size(Typography::TEXT_XS)
                                    .font_semibold()
                                    .text_color(colors.text_muted)
                                    .child(
                                        div()
                                            .w(px(140.0))
                                            .flex_none()
                                            .child(locale.text("属性 / 方法", "Prop")),
                                    )
                                    .child(
                                        div()
                                            .w(px(160.0))
                                            .flex_none()
                                            .child(locale.text("类型", "Type")),
                                    )
                                    .child(
                                        div()
                                            .w(px(80.0))
                                            .flex_none()
                                            .child(locale.text("默认值", "Default")),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(locale.text("说明", "Description")),
                                    ),
                            )
                            .children(doc.api_props.iter().enumerate().map(|(idx, prop)| {
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_start()
                                    .gap(Spacing::S3)
                                    .px(Spacing::S4)
                                    .py(Spacing::S3)
                                    .when(idx + 1 < doc.api_props.len(), |this| {
                                        this.border_b_1().border_color(colors.border_subtle)
                                    })
                                    .text_size(Typography::TEXT_XS)
                                    .child(
                                        div()
                                            .w(px(140.0))
                                            .flex_none()
                                            .font_semibold()
                                            .text_color(colors.accent_strong)
                                            .child(prop.name),
                                    )
                                    .child(
                                        div()
                                            .w(px(160.0))
                                            .flex_none()
                                            .text_color(colors.text_muted)
                                            .child(prop.ty),
                                    )
                                    .child(
                                        div()
                                            .w(px(80.0))
                                            .flex_none()
                                            .text_color(colors.text_muted)
                                            .child(prop.default),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_color(colors.text_secondary)
                                            .child(prop.description.get(locale)),
                                    )
                            })),
                    ),
            )
            // 10. 键盘交互 (Keyboard interaction)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(Self::section_heading(
                        locale.text("键盘交互", "Keyboard interaction"),
                        colors,
                    ))
                    .child(
                        div()
                            .w_full()
                            .rounded(Radii::PANEL)
                            .border_1()
                            .border_color(colors.border)
                            .bg(colors.surface_raised)
                            .overflow_hidden()
                            .children(doc.keyboard.iter().enumerate().map(|(idx, kb)| {
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(Spacing::S4)
                                    .px(Spacing::S4)
                                    .py(Spacing::S3)
                                    .when(idx + 1 < doc.keyboard.len(), |this| {
                                        this.border_b_1().border_color(colors.border_subtle)
                                    })
                                    .child(
                                        div()
                                            .min_w(px(120.0))
                                            .flex_none()
                                            .flex()
                                            .items_center()
                                            .child(
                                                div()
                                                    .px(Spacing::S2)
                                                    .py(px(2.0))
                                                    .rounded(px(6.0))
                                                    .border_1()
                                                    .border_color(colors.border)
                                                    .bg(colors.surface_muted)
                                                    .text_size(Typography::TEXT_XS)
                                                    .font_semibold()
                                                    .text_color(colors.foreground)
                                                    .child(kb.key),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(Typography::TEXT_SM)
                                            .text_color(colors.text_secondary)
                                            .child(kb.action.get(locale)),
                                    )
                            })),
                    ),
            )
            // 11. 可达性 (Accessibility)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .child(Self::section_heading(
                        locale.text("可达性", "Accessibility"),
                        colors,
                    ))
                    .child(Self::bullet_list(
                        doc.accessibility,
                        locale,
                        "•",
                        colors.accent_strong,
                        colors,
                    )),
            )
            // 12. 运动 (Motion)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .child(Self::section_heading(locale.text("运动", "Motion"), colors))
                    .child(Self::bullet_list(
                        doc.motion,
                        locale,
                        "•",
                        colors.accent_strong,
                        colors,
                    )),
            )
            // 13. 响应行为 (Responsive behavior)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .child(Self::section_heading(
                        locale.text("响应行为", "Responsive behavior"),
                        colors,
                    ))
                    .child(Self::bullet_list(
                        doc.responsive,
                        locale,
                        "•",
                        colors.accent_strong,
                        colors,
                    )),
            )
            // 14. 性能 (Performance)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .child(Self::section_heading(
                        locale.text("性能", "Performance"),
                        colors,
                    ))
                    .child(Self::bullet_list(
                        doc.performance,
                        locale,
                        "•",
                        colors.accent_strong,
                        colors,
                    )),
            )
            // 15. 人工智能笔记 (AI notes)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_muted)
                    .child(Self::section_heading(
                        locale.text("人工智能笔记", "AI notes"),
                        colors,
                    ))
                    .child(Self::bullet_list(
                        doc.ai_notes,
                        locale,
                        "◆",
                        colors.accent_strong,
                        colors,
                    )),
            )
    }
}
