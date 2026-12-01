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
    AnyElement, App, ClipboardItem, ElementId, IntoElement, ParentElement, RenderOnce, ScrollEvent,
    ScrollHandle, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _, div,
    point, prelude::*, px,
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

/// Reusable `uiarc.dev`-style documentation page element wrapping any live component preview.
#[derive(IntoElement)]
pub struct ComponentDocPage {
    doc: &'static ComponentDoc,
    preview: AnyElement,
}

impl ComponentDocPage {
    pub fn new(doc: &'static ComponentDoc, preview: impl IntoElement) -> Self {
        Self {
            doc,
            preview: preview.into_any_element(),
        }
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
                        self.preview
                    }),
            )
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
