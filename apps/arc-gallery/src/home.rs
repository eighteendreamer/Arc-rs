//! Gallery 本地设计：参考 TKCode.Arc / ArcGallery 的产品首页信息层级，未移植其业务代码。
//! 所有交互复用 arc-ui，主题与动效继续走共享令牌；不把实验能力包装成正式产品。
//!
//! 首页首屏是独立视觉区：原生光瀑背景（见 `lightfall`）+ 大字号排版；
//! 下方区块按滚动位置逐段淡入，进入画廊后才切回组件外壳。

use std::time::Instant;

use arc_motion::CubicBezier;
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, CopyButton, ElasticSlider, Switch};
use gpui_kit::{
    Bounds, Context, Hsla, IntoElement, ParentElement, Pixels, ScrollEvent, Styled,
    TestSupportExt as _, Window, assets::IconName, base::StyledExt as _, canvas, div, point,
    prelude::*, px, rgb,
};

use crate::{
    app::GalleryApp,
    lightfall::hero_canvas,
    stories::{SidebarGroup, StoryId},
};

pub const REPOSITORY: &str = "https://github.com/eighteendreamer/Arc-rs";
pub const RELEASE: &str = "https://github.com/eighteendreamer/Arc-rs/releases/tag/v0.3.0";
/// 项目赞助方官网（含推荐参数），公告栏与页脚统一跳转这里。
pub const SPONSOR: &str = "https://layso.ai/?aff=bLWw";
/// 已发布到 crates.io 的 SDK 版本：安装命令必须指向真实可用的版本，
/// 与 Gallery 自身版本（0.3.0）解耦。
pub const SDK_VERSION: &str = "0.2.0";
/// 首页随滚动入场的区块数量：统计、能力、演示、分类、安装、页脚。
pub const HOME_SECTIONS: usize = 6;

/// 单个区块的入场状态：探针在 prepaint 阶段触发一次，随后按时间缓动。
#[derive(Clone, Default)]
pub(crate) struct RevealCell {
    entered: std::cell::Cell<bool>,
    started: std::cell::Cell<Option<Instant>>,
}

impl RevealCell {
    /// 入场动效时长（秒）。
    const SETTLE: f32 = 0.70;
    /// 板块顶部进入视口此比例高度时开始显现。
    const TRIGGER: f32 = 0.92;

    /// 当前透明度/位移进度；未进入视口为 0，减弱动画直接为 1。
    pub(crate) fn progress(&self, reduced: bool) -> f32 {
        if reduced {
            return 1.0;
        }
        let Some(started) = self.started.get() else {
            return 0.0;
        };
        reveal_ease((started.elapsed().as_secs_f32() / Self::SETTLE).clamp(0.0, 1.0))
    }

    /// 是否已经触发过入场（仅回归测试观察探针是否真的运行）。
    #[cfg(test)]
    pub(crate) fn entered(&self) -> bool {
        self.entered.get()
    }
}

fn reveal_ease(t: f32) -> f32 {
    // 比标准 enter 曲线更缓的起步：前半段仍能看到明显淡入，而不是一帧到位。
    CubicBezier::new(0.22, 0.70, 0.28, 1.0).sample(t)
}

pub fn install_command() -> String {
    format!("cargo add arc-gpui@{SDK_VERSION}")
}

/// 只统计真正的注册表条目，首页不算一个组件。
pub fn catalog_counts() -> (usize, usize) {
    let blocks = StoryId::ALL
        .iter()
        .filter(|s| s.sidebar_group() == SidebarGroup::Blocks)
        .count();
    (StoryId::ALL.len() - blocks, blocks)
}

impl GalleryApp {
    fn home_link(
        &self,
        id: impl Into<gpui_kit::ElementId>,
        label: &'static str,
        story: StoryId,
        primary: bool,
        cx: &Context<Self>,
    ) -> Button {
        Button::new(id)
            .label(label)
            .variant(if primary {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            })
            .icon_end(IconName::ArrowRight)
            .on_click(cx.listener(move |app, _, window, cx| {
                app.enter_gallery(story, window, cx);
            }))
    }

    /// 区块随滚动入场：探针在首次进入视口时触发一次 0.62s 缓动，
    /// 即使快速滚动也能看到淡入与上移，而不是跟着滚动条瞬间跳变。
    fn reveal_section(
        &self,
        index: usize,
        cx: &Context<Self>,
        content: impl IntoElement,
    ) -> gpui_kit::AnyElement {
        let reduced = cx.reduce_motion();
        let cell = self.home_reveal[index].clone();
        let progress = cell.progress(reduced);
        let weak = cx.entity().downgrade();
        let probe = cell.clone();
        div()
            .relative()
            .w_full()
            .child(
                div()
                    .relative()
                    .top(px(26.0 * (1.0 - progress)))
                    .opacity(progress)
                    .child(content),
            )
            .child(
                canvas(
                    move |bounds: Bounds<Pixels>, window, cx| {
                        let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                        let trigger = f32::from(viewport.size.height) * RevealCell::TRIGGER;
                        let top = f32::from(bounds.origin.y);
                        let bottom = top + f32::from(bounds.size.height);
                        // 已经在视口内、或已经滚过去的区块都算“进入”。
                        if !probe.entered.get() && !reduced && bottom > 0.0 && top < trigger {
                            probe.entered.set(true);
                            probe.started.set(Some(Instant::now()));
                            if let Some(view) = weak.upgrade() {
                                view.update(cx, |_, cx| cx.notify());
                            }
                        }
                        if let Some(started) = probe.started.get()
                            && !reduced
                            && started.elapsed().as_secs_f32() < RevealCell::SETTLE
                        {
                            // 动画期间持续出帧：request_animation_frame 负责重绘，
                            // notify 保证视图每帧重新采样进度。
                            window.request_animation_frame();
                            if let Some(view) = weak.upgrade() {
                                view.update(cx, |_, cx| cx.notify());
                            }
                        }
                    },
                    |_, _, _, _| (),
                )
                .absolute()
                .top_0()
                .left_0()
                .size(px(1.0)),
            )
            .into_any_element()
    }

    pub(crate) fn render_home(&self, window: &Window, cx: &Context<Self>) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;
        let locale = self.locale;
        // 首页是全宽产品页，正文两侧只留常规内边距；窄屏时降为单列。
        let room = (f32::from(window.viewport_size().width) - 48.0).max(0.0);
        let columns = if room >= 760.0 {
            3
        } else if room >= 480.0 {
            2
        } else {
            1
        };
        let (components, blocks) = catalog_counts();
        let panel = || {
            div()
                .min_w_0()
                .p(Spacing::S6)
                .rounded(Radii::SURFACE)
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
        };
        let text = |s: &'static str| {
            div()
                .text_size(Typography::TEXT_SM)
                .text_color(colors.text_secondary)
                .child(s)
        };
        let section_title = |eyebrow: &'static str, title: &'static str| {
            div()
                .flex()
                .flex_col()
                .gap(Spacing::S3)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(Spacing::S2)
                        .child(div().h(px(1.0)).w(px(22.0)).bg(colors.border))
                        .child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_muted)
                                .child(eyebrow),
                        ),
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_2XL)
                        .font_semibold()
                        .child(title),
                )
        };

        // 首屏是整页唯一的视觉主张：深色光瀑背景托住大标题，而非普通卡片。
        let hero_height = if room < 480.0 {
            400.0
        } else if room < 760.0 {
            440.0
        } else {
            480.0
        };
        let on_dark = rgb(0xF4F8FF);
        let on_dark_soft = Hsla {
            a: 0.74,
            ..rgb(0xD9E6FA).into()
        };
        let on_dark_faint = Hsla {
            a: 0.46,
            ..rgb(0xC6D7EF).into()
        };
        let glass = Hsla {
            a: 0.10,
            ..rgb(0xFFFFFF).into()
        };
        let cta = |id: &'static str, label: &'static str, story: StoryId, primary: bool| {
            div()
                .id(id)
                .test_support()
                .flex()
                .items_center()
                .justify_center()
                .gap(Spacing::S2)
                .h(px(42.0))
                .px(px(18.0))
                .rounded(Radii::CONTROL)
                .text_size(Typography::TEXT_SM)
                .font_semibold()
                .cursor_pointer()
                .when(primary, |s| {
                    s.bg(rgb(0xF6F9FF))
                        .text_color(rgb(0x0B1220))
                        .hover(|h| h.bg(rgb(0xFFFFFF)))
                })
                .when(!primary, |s| {
                    s.bg(glass)
                        .border_1()
                        .border_color(Hsla {
                            a: 0.26,
                            ..rgb(0xFFFFFF).into()
                        })
                        .text_color(on_dark)
                        .hover(|h| {
                            h.bg(Hsla {
                                a: 0.18,
                                ..rgb(0xFFFFFF).into()
                            })
                        })
                })
                .child(label)
                .child("→")
                .on_click(cx.listener(move |app, _, window, cx| {
                    app.enter_gallery(story, window, cx);
                }))
        };

        let hero = div()
            .id("home-hero")
            .test_support()
            .w_full()
            .flex_none()
            .h(px(hero_height))
            .relative()
            .overflow_hidden()
            .bg(rgb(0x070B14))
            .child(
                div()
                    .id("home-hero-lightfall")
                    .test_support()
                    .absolute()
                    .inset_0()
                    .child(hero_canvas(
                        self.home_lightfall.clone(),
                        cx.reduce_motion(),
                    )),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .max_w(px(1120.0))
                    .mx_auto()
                    .h_full()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .p(if room < 640.0 {
                        Spacing::S6
                    } else {
                        Spacing::S10
                    })
                    .px(Spacing::S6)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(div().size(px(6.0)).rounded(px(3.0)).bg(rgb(0x8FC0FF)))
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(on_dark_faint)
                                    .child(format!(
                                        "ARC-RS / NATIVE UI / v{}",
                                        env!("CARGO_PKG_VERSION")
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S5)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(Spacing::S2)
                                    .font_semibold()
                                    .text_size(if room < 640.0 {
                                        Typography::TEXT_3XL
                                    } else {
                                        Typography::TEXT_4XL
                                    })
                                    .text_color(on_dark)
                                    .child(locale.text("让原生界面，", "Native interfaces."))
                                    .child(
                                        div()
                                            .text_color(rgb(0x9CC4FF))
                                            .child(locale.text("自然发生。", "Naturally in motion.")),
                                    ),
                            )
                            .child(
                                div()
                                    .max_w(px(560.0))
                                    .text_size(Typography::TEXT_BASE)
                                    .text_color(on_dark_soft)
                                    .child(locale.text(
                                        "用 Rust 与 GPUI 构建有质感的桌面应用。从一束光到一张画布，统一的设计令牌、弹簧动效与交互细节，让想法更快成为界面。",
                                        "Build considered desktop experiences with Rust and GPUI. From a shaft of light to a full canvas, shared tokens, spring motion, and thoughtful details bring ideas to life.",
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(Spacing::S3)
                                    .child(cta(
                                        "home-explore",
                                        locale.text("开始探索组件", "Explore components"),
                                        StoryId::Button,
                                        true,
                                    ))
                                    .child(cta(
                                        "home-motion",
                                        locale.text("体验共享动效", "Explore motion"),
                                        StoryId::P0Motion,
                                        false,
                                    ))
                                    .child(
                                        div()
                                            .id("home-source")
                                            .test_support()
                                            .cursor_pointer()
                                            .px(Spacing::S2)
                                            .text_size(Typography::TEXT_SM)
                                            .text_color(on_dark_soft)
                                            .hover(|h| h.text_color(rgb(0xFFFFFF)))
                                            .child("GitHub ↗")
                                            .on_click(|_, _, cx| cx.open_url(REPOSITORY)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap(Spacing::S3)
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(on_dark_faint)
                                    .child(locale.text("Rust 原生渲染", "Native Rust rendering"))
                                    .child("·")
                                    .child(locale.text("共享动效引擎", "Shared motion engine"))
                                    .child("·")
                                    .child(locale.text("MIT 开源", "MIT licensed")),
                            ),
                    )
                    .when(room >= 640.0, |s| {
                        s.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_end()
                                .text_size(Typography::TEXT_XS)
                                .text_color(on_dark_faint)
                                .child(locale.text("向下滚动 ↓", "Scroll ↓")),
                        )
                    }),
            );

        let stats = div()
            .id("home-statistics")
            .test_support()
            .w_full()
            .grid()
            .grid_cols(if columns == 1 { 2 } else { 4 })
            .gap(Spacing::S4)
            .children(
                [
                    (
                        components.to_string(),
                        locale.text("组件与基础能力", "Components & foundations"),
                    ),
                    (blocks.to_string(), locale.text("页面区块", "Page blocks")),
                    (
                        SidebarGroup::ALL.len().to_string(),
                        locale.text("功能分类", "Functional categories"),
                    ),
                    (
                        "2".to_owned(),
                        locale.text("内置语言", "Built-in languages"),
                    ),
                ]
                .into_iter()
                .map(|(value, label)| {
                    panel()
                        .flex()
                        .flex_col()
                        .gap(Spacing::S3)
                        .border_color(colors.border_subtle)
                        .hover(|h| h.border_color(colors.border))
                        .child(div().h(px(2.0)).w(px(18.0)).bg(colors.accent_strong))
                        .child(
                            div()
                                .text_size(Typography::TEXT_3XL)
                                .font_semibold()
                                .child(value),
                        )
                        .child(text(label))
                }),
            );

        let capabilities = div()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(section_title(
                "01 / BUILDING BLOCKS",
                locale.text("从细节，到完整体验", "From details to experiences"),
            ))
            .child(
                div()
                    .grid()
                    .grid_cols(columns)
                    .gap(Spacing::S4)
                    .children(
                        [
                            (StoryId::Button, locale.text("原生组件", "Native components"), locale.text("按钮、表单、浮层与数据展示。统一的焦点、键盘和主题行为。", "Buttons, forms, overlays, and data displays with shared focus, keyboard, and theme behavior.")),
                            (StoryId::FlowCanvas, locale.text("可编辑工作流", "Editable workflows"), locale.text("拖拽、连线、缩放与撤销，把节点组织成真正可操作的工作流。", "Drag, connect, zoom, and undo in an interactive node workflow.")),
                            (StoryId::GraphCanvas, locale.text("知识图谱", "Knowledge graphs"), locale.text("探索节点与关系，用平移、拖动与高亮梳理关联信息。", "Explore connected information through panning, dragging, and highlighting.")),
                            (StoryId::P0Motion, locale.text("共享动效", "Shared motion"), locale.text("弹簧、形变与入退场共用一套引擎，支持慢放与减弱动画。", "One engine for springs, morphs, and presence, with slow motion and reduced motion.")),
                            (StoryId::NotificationCenter, locale.text("页面级区块", "Page-level blocks"), locale.text("通知中心、上传、空状态与页面头部，让组件组合成完整场景。", "Notifications, uploads, empty states, and headers compose into richer screens.")),
                            (StoryId::Viewport3d, locale.text("实验性三维", "Experimental 3D"), locale.text("OBJ、多网格、相机与拾取。当前采用离屏回读，仍在迭代。", "OBJ, multiple meshes, cameras, and picking. Offscreen readback; still experimental.")),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (story, title, description))| {
                            panel()
                                .flex()
                                .flex_col()
                                .gap(Spacing::S4)
                                .border_color(colors.border_subtle)
                                .hover(|h| h.border_color(colors.border))
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_muted)
                                        .child(format!(
                                            "0{} / {}",
                                            i + 1,
                                            story.id().trim_start_matches("story-")
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_LG)
                                        .font_semibold()
                                        .child(title),
                                )
                                .child(text(description))
                                .child(
                                    self.home_link(
                                        ("home-capability", i),
                                        locale.text("打开示例", "Open example"),
                                        story,
                                        false,
                                        cx,
                                    )
                                    .size(ButtonSize::Sm),
                                )
                        }),
                    ),
            );

        let playground = panel()
            .id("home-playground")
            .test_support()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(section_title(
                "02 / FEEL THE DIFFERENCE",
                locale.text("不是截图，试着交互", "Not a screenshot. Try it."),
            ))
            .child(
                div()
                    .grid()
                    .grid_cols(if columns == 1 { 1 } else { 2 })
                    .gap(Spacing::S6)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S3)
                            .child(text(locale.text(
                                "共用的主题与交互，而不是首页专属的仿制品。",
                                "The same components and themes used throughout the gallery.",
                            )))
                            .child(
                                Switch::new("home-demo-switch")
                                    .default_checked(true)
                                    .label(locale.text("原生交互", "Native interaction")),
                            )
                            .child(
                                CopyButton::new("home-copy-install", install_command())
                                    .label(locale.text("复制安装命令", "Copy install command")),
                            ),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S3)
                            .child(text(locale.text(
                                "拖动滑块，感受弹性反馈",
                                "Drag the slider to feel the spring",
                            )))
                            .child(
                                ElasticSlider::new(
                                    "home-demo-slider",
                                    locale.text("弹性滑块", "Elastic slider"),
                                )
                                .default_value(64.0),
                            ),
                    ),
            );

        let categories = div()
            .id("home-categories")
            .test_support()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(section_title(
                "03 / THE CATALOG",
                locale.text("找到下一块拼图", "Find your next building block"),
            ))
            .child(
                div().grid().grid_cols(columns).gap(Spacing::S3).children(
                    SidebarGroup::ALL
                        .iter()
                        .copied()
                        .enumerate()
                        .map(|(i, group)| {
                            let entries: Vec<_> = StoryId::ALL
                                .iter()
                                .copied()
                                .filter(|s| s.sidebar_group() == group)
                                .collect();
                            let first = entries[0];
                            panel()
                                .p(Spacing::S4)
                                .flex()
                                .flex_col()
                                .gap(Spacing::S3)
                                .border_color(colors.border_subtle)
                                .hover(|h| h.border_color(colors.border))
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_muted)
                                        .child(format!(
                                            "{} {}",
                                            entries.len(),
                                            locale.text("个入口", "entries")
                                        )),
                                )
                                .child(
                                    self.home_link(
                                        ("home-category", i),
                                        group.label(locale),
                                        first,
                                        false,
                                        cx,
                                    )
                                    .size(ButtonSize::Sm),
                                )
                        }),
                ),
            );

        let install = panel()
            .id("home-installation")
            .test_support()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(section_title(
                "04 / GET STARTED",
                locale.text("一行命令，开始构建", "One command. Start building."),
            ))
            .child(text(locale.text(
                "统一入口默认包含 UI、工作流与知识图谱。实验性 3D 按需单独引入。",
                "The facade includes UI, workflows, and graphs. Experimental 3D is installed separately.",
            )))
            .children(
                [
                    ("arc-gpui", locale.text("推荐 · 统一入口", "Recommended · facade")),
                    ("arc-ui", locale.text("仅 UI 组件", "UI components only")),
                    (
                        "arc-graphics3d",
                        locale.text("可选 · 实验性 3D", "Optional · experimental 3D"),
                    ),
                ]
                .into_iter()
                .enumerate()
                .map(|(i, (package, label))| {
                    let command = format!("cargo add {package}@{SDK_VERSION}");
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(Spacing::S3)
                        .p(Spacing::S4)
                        .bg(colors.surface_muted)
                        .rounded(Radii::CONTROL)
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(Spacing::S2)
                                .child(text(label))
                                .child(
                                    div().text_size(Typography::TEXT_SM).child(command.clone()),
                                ),
                        )
                        .child(
                            CopyButton::new(("home-copy-package", i), command)
                                .label(locale.text("复制", "Copy")),
                        )
                }),
            )
            .child(text(locale.text(
                "保持所有 Arc-rs 包版本一致；GPUI Kit 固定为 0.11.0。",
                "Keep Arc-rs package versions aligned; GPUI Kit is pinned to 0.11.0.",
            )));

        let footer = div()
            .pt(Spacing::S6)
            .border_t_1()
            .border_color(colors.border)
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .text_size(Typography::TEXT_BASE)
                    .font_semibold()
                    .child("Arc-rs"),
            )
            .child(text(locale.text(
                "为桌面而生，持续迭代。MIT 开源。",
                "Built for desktop. Evolving in the open. MIT licensed.",
            )))
            .child(text(locale.text(
                "当前二进制：Windows x86_64。跨平台实机与 120Hz 性能尚未全部验收。",
                "Binaries: Windows x86_64. Cross-platform hardware and 120Hz validation remain incomplete.",
            )))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Spacing::S3)
                    .child(
                        Button::new("home-release")
                            .variant(ButtonVariant::Secondary)
                            .label(locale.text("下载 v0.3.0 ↗", "Download v0.3.0 ↗"))
                            .on_click(|_, _, cx| cx.open_url(RELEASE)),
                    )
                    .child(self.home_link(
                        "home-announcement-doc",
                        locale.text("查看公告栏组件", "Announcement component"),
                        StoryId::AnnouncementBar,
                        false,
                        cx,
                    ))
                    .child(
                        Button::new("home-sponsor")
                            .variant(ButtonVariant::Ghost)
                            .label(locale.text("由 LaySoai 赞助 ↗", "Sponsored by LaySoai ↗"))
                            .on_click(|_, _, cx| cx.open_url(SPONSOR)),
                    ),
            );

        div()
            .id("gallery-home-content")
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            // 首屏光瀑铺满窗口宽度，其余内容收在 1120px 正文宽度内。
            .child(hero)
            .child(
                div()
                    .w_full()
                    .max_w(px(1120.0))
                    .mx_auto()
                    .px(Spacing::S6)
                    .pt(Spacing::S10)
                    .pb(Spacing::S12)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S10)
                    .child(self.reveal_section(0, cx, stats))
                    .child(self.reveal_section(1, cx, capabilities))
                    .child(self.reveal_section(2, cx, playground))
                    .child(self.reveal_section(3, cx, categories))
                    .child(self.reveal_section(4, cx, install))
                    .child(self.reveal_section(5, cx, footer)),
            )
            .into_any_element()
    }

    /// 首页是独立的产品壳层：只有公共公告栏与全宽内容，没有首页顶栏。
    /// 组件侧栏、快捷搜索、调试工具条与参数面板都不在这里，进入画廊后才出现。
    pub(crate) fn render_home_shell(
        &self,
        announcement: arc_ui::AnnouncementBar,
        page_progress: f32,
        _window: &Window,
        cx: &Context<Self>,
    ) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;

        div()
            .id("gallery-home-root")
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(
                div()
                    .id("gallery-announcement-region")
                    .test_support()
                    .flex_none()
                    .child(announcement),
            )
            .child(
                div()
                    .id("gallery-home-scroll")
                    .test_support()
                    .flex_1()
                    .min_h_0()
                    .track_scroll(&self.stage_scroll_handle)
                    .overflow_scroll()
                    // 滚动时重算各区块入场进度。
                    .on_scroll(cx.listener(|_, _: &ScrollEvent, _, cx| cx.notify()))
                    .child(
                        div()
                            .id("gallery-page-transition")
                            .test_support()
                            .relative()
                            .top(Spacing::S3 * (1.0 - page_progress))
                            .opacity(page_progress)
                            .child(div().min_w_full().child(self.render_home(_window, cx))),
                    ),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn home_statistics_and_installation_use_real_catalog_and_version() {
        let (components, blocks) = catalog_counts();
        assert_eq!(components + blocks, StoryId::ALL.len());
        assert_eq!(blocks, 7);
        assert!(!StoryId::ALL.contains(&StoryId::Home));
        assert_eq!(
            install_command(),
            format!("cargo add arc-gpui@{SDK_VERSION}")
        );
        assert_eq!(SDK_VERSION, "0.2.0", "安装命令必须指向已上线的 SDK 版本");
        for group in SidebarGroup::ALL {
            assert!(StoryId::ALL.iter().any(|s| s.sidebar_group() == *group));
        }
    }

    #[test]
    fn sponsor_link_points_at_layso_referral() {
        assert_eq!(SPONSOR, "https://layso.ai/?aff=bLWw");
        assert_eq!(HOME_SECTIONS, 6);
    }

    #[test]
    fn reveal_ease_starts_hidden_and_settles_visible() {
        assert!(reveal_ease(0.0) <= 0.001);
        assert!((reveal_ease(1.0) - 1.0).abs() < 1e-4);
        // 前段起步快但不过冲：中段已过半，末段收敛到 1。
        assert!(reveal_ease(0.5) > 0.5);
        assert!(reveal_ease(0.5) < 1.0);
        let mut last = 0.0;
        for step in 0..=20 {
            let value = reveal_ease(step as f32 / 20.0);
            assert!(value >= last, "缓动必须单调递增");
            last = value;
        }
    }

    #[test]
    fn reveal_cell_waits_for_entry_then_animates_over_settle_time() {
        let cell = RevealCell::default();
        assert_eq!(cell.progress(false), 0.0, "未进入视口必须隐藏");
        assert_eq!(cell.progress(true), 1.0, "减弱动画直接显示");

        cell.entered.set(true);
        cell.started
            .set(Instant::now().checked_sub(std::time::Duration::from_millis(310)));
        let mid = cell.progress(false);
        assert!(mid > 0.3 && mid < 1.0, "过渡中段应有中间进度: {mid}");

        cell.started
            .set(Instant::now().checked_sub(std::time::Duration::from_millis(900)));
        assert!(
            (cell.progress(false) - 1.0).abs() < 1e-4,
            "结束后应完全显示"
        );
    }
}
