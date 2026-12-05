//! FoldText：React Bits 的折纸文字，移植为原生 GPUI（逐顶点透视投影，无 WebView）。
//! 预览框固定，参数面板在框下；改动即时重建预览。

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    FoldEase, FoldHinge, FoldSplit, FoldStaggerFrom, FoldStyle, FoldText, FoldTextConfig,
    FoldTrigger, Input, InputState, ScrubInput, Select, SelectOption, Switch,
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement, Render, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const FOLD_TEXT_DOC: ComponentDoc = ComponentDoc {
    id: "fold-text",
    stage: "P2",
    registry_id: "fold-text",
    name: Bilingual::new("折纸文字 Fold text", "Fold text"),
    description: Bilingual::new(
        "把每个字当成一张纸，绕一条边翻下来。透视是真的按逐顶点投影算的，所以折叠中途会近大远小、翻过背面。适合发布页标题、章节开场这类只需要一次的开场动作。",
        "Treats each glyph as a sheet of paper hinged on one edge. The perspective is projected per vertex, so panels really grow nearer mid-fold. Reserved for release headlines and chapter openers that unfold once.",
    ),
    preview_code: r#"FoldText::new("wordmark", "Launch with clarity")
    .config(FoldTextConfig {
        fold_style: FoldStyle::Paper,
        hinge: FoldHinge::Top,
        fold_angle: 92.0,
        duration: 0.65,
        ..Default::default()
    })
    .replay(revision)"#,
    when_to_use: &[Bilingual::new(
        "首屏标题、章节序号、发布页主视觉——需要一次「展开」的仪式感，且之后不再重复。",
        "Hero headlines, chapter numbers or a release splash: one ceremonial unfold that never repeats.",
    )],
    when_not_to_use: &[Bilingual::new(
        "正文、列表项、按钮文案；也不要放在会持续滚动或频繁重排的容器里——每次重播都会把视线拉走。",
        "Body copy, list rows or button labels — and never inside a container that keeps scrolling or re-laying-out.",
    )],
    usage_intro: Bilingual::new(
        "组件按 `Instant` 推进并按片请求帧，播完即停。`split_by` 决定面板粒度（字/词/行），`stagger_from` 决定级联起点，`hinge` 决定绕哪条边翻。字体轮廓在后台解析，解析期间保留布局高度。",
        "Progress runs off `Instant` and requests frames per panel, stopping when done. `split_by` sets the panel grain, `stagger_from` the cascade origin, `hinge` the folding edge. Outlines resolve on a background thread while the box keeps its height.",
    ),
    usage_code: r#"use arc_ui::{FoldText, FoldTextConfig};

FoldText::new("wordmark", "Launch with clarity")
    .config(FoldTextConfig::default())
    .replay(self.revision)"#,
    api_props: &[
        ApiPropDoc {
            name: "FoldText::new(id, text)",
            ty: "impl Into<ElementId> / impl Into<SharedString>",
            default: "—",
            description: Bilingual::new(
                "文案按 `\\n` 折行；单行超过 160 字会被截断。",
                "Copy breaks on `\\n`; lines longer than 160 chars are truncated.",
            ),
        },
        ApiPropDoc {
            name: ".config(FoldTextConfig)",
            ty: "FoldTextConfig",
            default: "见下表",
            description: Bilingual::new(
                "折法、分段、铰链、时序、透视与字体的完整配置。",
                "Full configuration for style, split, hinge, timing, perspective and type.",
            ),
        },
        ApiPropDoc {
            name: "config.fold_style",
            ty: "FoldStyle",
            default: "Paper",
            description: Bilingual::new(
                "`Paper` 整片翻开；`Blinds` 上下两片各转、错开 0.24s；`Flip` 翻整半圈并在中途抬起。",
                "`Paper` swings one panel; `Blinds` turns two slats 0.24s apart; `Flip` turns a full half circle, lifting mid-way.",
            ),
        },
        ApiPropDoc {
            name: "config.split_by",
            ty: "FoldSplit",
            default: "Char",
            description: Bilingual::new(
                "按字符、词或行切分面板；行模式一行一块。",
                "Panel grain: character, word or line.",
            ),
        },
        ApiPropDoc {
            name: "config.hinge",
            ty: "FoldHinge",
            default: "Top",
            description: Bilingual::new(
                "绕上/下/左/右哪条边折；同时决定 `blinds` 的轴向。",
                "Which edge folds; also picks the axis for `blinds`.",
            ),
        },
        ApiPropDoc {
            name: "config.fold_angle / perspective",
            ty: "f32 / f32",
            default: "92 / 700",
            description: Bilingual::new(
                "起始折叠角度（超过 90° 从背面翻过来）与相机距离，越小越夸张。",
                "Start angle (past 90° comes over from behind) and camera distance; smaller looks deeper.",
            ),
        },
        ApiPropDoc {
            name: "config.duration / stagger / stagger_from",
            ty: "f64 / f64 / FoldStaggerFrom",
            default: "0.65 / 0.045 / Start",
            description: Bilingual::new(
                "单片时长、相邻面板延迟、级联起点（起点/中心/末端/两端/随机）。",
                "Per-panel time, delay between panels, and where the cascade starts.",
            ),
        },
        ApiPropDoc {
            name: "config.crease_shading",
            ty: "f32",
            default: "0.55",
            description: Bilingual::new(
                "折起时折痕的暗度（0–1）；沿折叠方向分三条带叠加。",
                "How dark the crease gets while folded (0–1), layered in three bands along the fold.",
            ),
        },
        ApiPropDoc {
            name: "config.hover_refold / refold_radius / refold_angle",
            ty: "bool / f32 / f32",
            default: "false / 140 / 45",
            description: Bilingual::new(
                "指针靠近时让附近的面板局部折起，离开后缓回；半径与角度控制范围与幅度。",
                "Panels near the pointer fold partly away and ease back; radius and angle bound the effect.",
            ),
        },
        ApiPropDoc {
            name: "config.trigger",
            ty: "FoldTrigger",
            default: "Mount",
            description: Bilingual::new(
                "何时展开：挂载、悬停、首次入视口，或按 `loop_delay` 循环折回再展开。",
                "When to unfold: mount, hover, first in view, or loop with `loop_delay`.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "外层是 `Role::Image` 并以完整文案作为无障碍名称；绘制出的分片对辅助技术不可见，读屏只读一次完整句子。",
        "The wrapper is `Role::Image` labelled with the whole string; the drawn panels are invisible to assistive tech, so the sentence is announced once.",
    )],
    motion: &[Bilingual::new(
        "每片 0.65s 展开，`stagger` 逐片延迟；`loop` 下摊平保持 1.4s 后按 0.75 倍时长折回。减弱动画直接呈现摊平终态。",
        "Each panel takes 0.65s with a per-panel `stagger`; `loop` holds flat for 1.4s then folds back over 0.75× the time. Reduced motion shows the flat end state.",
    )],
    responsive: &[Bilingual::new(
        "整块按容器等比缩放并居中；容器变窄时整体缩小，不换行、不裁切。",
        "The whole block scales uniformly to the container and stays centred — no wrapping or clipping.",
    )],
    performance: &[Bilingual::new(
        "排版按「文案+分段+字体」缓存（上限 32 套）；动画期每帧只做顶点投影与路径填充，静止后不再请求帧。",
        "Layouts are cached per copy, grain and type (32 entries); each animated frame only projects vertices and fills paths, and idle rests request nothing.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：React Bits `FoldText`（CSS 3D + GSAP）。GPUI 没有 `perspective` / `transform-origin` / `backface-visibility`，本地改为拿真实字形轮廓逐顶点绕铰链轴旋转再做透视投影，折痕用内容遮罩分三条带叠加；`blinds` 的两片用多边形水平裁剪切分，保证合起来严丝合缝。",
        "Upstream: React Bits `FoldText` (CSS 3D + GSAP). GPUI has no `perspective`, `transform-origin` or `backface-visibility`, so the outline is rotated per vertex about the hinge and projected; crease shading is three masked bands over the glyph, and `blinds` slats come from polygon clipping so the halves meet exactly.",
    )],
};

/// 预设只改折法相关字段，保留当前字体设置。
const PRESETS: &[(&str, &str, &str)] = &[
    ("paper", "纸张翻页 Paper", "Paper"),
    ("blinds", "百叶窗 Blinds", "Blinds"),
    ("flip", "翻面 Flip", "Flip"),
    ("word", "逐词展开 By word", "By word"),
];

fn preset_config(preset: &str, base: &FoldTextConfig) -> FoldTextConfig {
    let mut next = FoldTextConfig {
        font_family: base.font_family.clone(),
        font_size: base.font_size,
        font_weight: base.font_weight,
        letter_spacing: base.letter_spacing,
        hover_refold: base.hover_refold,
        ..FoldTextConfig::default()
    };
    match preset {
        "blinds" => {
            next.fold_style = FoldStyle::Blinds;
            next.fold_angle = 96.0;
            next.stagger = 0.06;
        }
        "flip" => {
            next.fold_style = FoldStyle::Flip;
            next.duration = 0.8;
            next.stagger = 0.05;
        }
        "word" => {
            next.split_by = FoldSplit::Word;
            next.duration = 0.7;
            next.stagger = 0.09;
            next.stagger_from = FoldStaggerFrom::Start;
        }
        _ => {}
    }
    next
}

pub struct FoldTextStory {
    text: Entity<InputState>,
    config: FoldTextConfig,
    preset: &'static str,
    replay: u64,
}

impl FoldTextStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Launch with clarity")
                .default_value("Launch with clarity")
        });
        cx.observe(&text, |_, _, cx| cx.notify()).detach();
        Self {
            text,
            // 库里默认关闭（与参考一致），演示页开着方便直接看到效果。
            config: FoldTextConfig {
                hover_refold: true,
                ..FoldTextConfig::default()
            },
            preset: "paper",
            replay: 0,
        }
    }

    fn edited(&mut self) {
        self.preset = "custom";
    }
}

fn cell(
    label: SharedString,
    control: impl IntoElement,
    colors: arc_tokens::ArcColors,
) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .mb(Spacing::S2)
                .text_size(Typography::TEXT_SM)
                .font_medium()
                .text_color(colors.foreground)
                .child(label),
        )
        .child(control)
        .into_any_element()
}

/// 自带标签的控件只分配列宽；`min_w_0` 防止内部 `w_full` 把整行撑成单列。
fn slot(control: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(control).into_any_element()
}

impl Render for FoldTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let text = self.text.read(cx).value();

        // 原生截图验收：固定采样时刻，避免和帧调度抢位置。
        let sample = if cfg!(debug_assertions) {
            std::env::var("ARC_GALLERY_FOLD_SAMPLE")
                .ok()
                .and_then(|value| value.parse::<f64>().ok())
        } else {
            None
        };
        // 验收用：可临时切换折法，不必手点下拉框。
        let mut config = self.config.clone();
        if cfg!(debug_assertions)
            && let Ok(style) = std::env::var("ARC_GALLERY_FOLD_STYLE")
        {
            config.fold_style = match style.as_str() {
                "blinds" => FoldStyle::Blinds,
                "flip" => FoldStyle::Flip,
                _ => FoldStyle::Paper,
            };
        }
        let mut wordmark = FoldText::new("fold-text-wordmark", text.clone())
            .config(config)
            .replay(self.replay);
        if let Some(seconds) = sample {
            wordmark = wordmark.elapsed(seconds);
        }
        let preview = div()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(wordmark);

        let flip = self.config.fold_style == FoldStyle::Flip;
        let looping = self.config.trigger == FoldTrigger::Loop;

        let preset = Select::new("story-fold-preset", locale.text("预设", "Preset"))
            .options(
                PRESETS
                    .iter()
                    .map(|(value, zh, en)| SelectOption::new(*value, locale.text(zh, en)))
                    .chain(std::iter::once(
                        SelectOption::new("custom", locale.text("自定义", "Custom")).disabled(true),
                    )),
            )
            .value(self.preset)
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.preset = match value.as_ref() {
                    "blinds" => "blinds",
                    "flip" => "flip",
                    "word" => "word",
                    _ => "paper",
                };
                this.config = preset_config(this.preset, &this.config);
                this.replay += 1;
                cx.notify();
            }));

        let trigger = Select::new("story-fold-trigger", locale.text("触发", "Trigger"))
            .options([
                SelectOption::new("mount", locale.text("挂载即播", "On mount")),
                SelectOption::new("hover", locale.text("悬停播放", "On hover")),
                SelectOption::new("scroll", locale.text("入视口", "In view")),
                SelectOption::new("loop", locale.text("循环", "Loop")),
            ])
            .value(match self.config.trigger {
                FoldTrigger::Mount => "mount",
                FoldTrigger::Hover => "hover",
                FoldTrigger::Scroll => "scroll",
                FoldTrigger::Loop => "loop",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.trigger = match value.as_ref() {
                    "hover" => FoldTrigger::Hover,
                    "scroll" => FoldTrigger::Scroll,
                    "loop" => FoldTrigger::Loop,
                    _ => FoldTrigger::Mount,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let style = Select::new("story-fold-style", locale.text("折法", "Style"))
            .options([
                SelectOption::new("paper", locale.text("纸张翻页", "Paper")),
                SelectOption::new("blinds", locale.text("百叶窗", "Blinds")),
                SelectOption::new("flip", locale.text("翻面", "Flip")),
            ])
            .value(match self.config.fold_style {
                FoldStyle::Paper => "paper",
                FoldStyle::Blinds => "blinds",
                FoldStyle::Flip => "flip",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.fold_style = match value.as_ref() {
                    "blinds" => FoldStyle::Blinds,
                    "flip" => FoldStyle::Flip,
                    _ => FoldStyle::Paper,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let split = Select::new("story-fold-split", locale.text("分段", "Split by"))
            .options([
                SelectOption::new("char", locale.text("逐字", "Character")),
                SelectOption::new("word", locale.text("逐词", "Word")),
                SelectOption::new("line", locale.text("逐行", "Line")),
            ])
            .value(match self.config.split_by {
                FoldSplit::Char => "char",
                FoldSplit::Word => "word",
                FoldSplit::Line => "line",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.split_by = match value.as_ref() {
                    "word" => FoldSplit::Word,
                    "line" => FoldSplit::Line,
                    _ => FoldSplit::Char,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let hinge = Select::new("story-fold-hinge", locale.text("铰链", "Hinge"))
            .options([
                SelectOption::new("top", locale.text("上边", "Top")),
                SelectOption::new("bottom", locale.text("下边", "Bottom")),
                SelectOption::new("left", locale.text("左边", "Left")),
                SelectOption::new("right", locale.text("右边", "Right")),
            ])
            .value(match self.config.hinge {
                FoldHinge::Top => "top",
                FoldHinge::Bottom => "bottom",
                FoldHinge::Left => "left",
                FoldHinge::Right => "right",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.hinge = match value.as_ref() {
                    "bottom" => FoldHinge::Bottom,
                    "left" => FoldHinge::Left,
                    "right" => FoldHinge::Right,
                    _ => FoldHinge::Top,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let stagger_from = Select::new(
            "story-fold-stagger-from",
            locale.text("错开起点", "Cascade from"),
        )
        .options([
            SelectOption::new("start", locale.text("起点", "Start")),
            SelectOption::new("center", locale.text("中心", "Center")),
            SelectOption::new("end", locale.text("末端", "End")),
            SelectOption::new("edges", locale.text("两端", "Edges")),
            SelectOption::new("random", locale.text("随机", "Random")),
        ])
        .value(match self.config.stagger_from {
            FoldStaggerFrom::Start => "start",
            FoldStaggerFrom::Center => "center",
            FoldStaggerFrom::End => "end",
            FoldStaggerFrom::Edges => "edges",
            FoldStaggerFrom::Random => "random",
        })
        .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
            this.config.stagger_from = match value.as_ref() {
                "center" => FoldStaggerFrom::Center,
                "end" => FoldStaggerFrom::End,
                "edges" => FoldStaggerFrom::Edges,
                "random" => FoldStaggerFrom::Random,
                _ => FoldStaggerFrom::Start,
            };
            this.edited();
            this.replay += 1;
            cx.notify();
        }));

        let ease = Select::new("story-fold-ease", locale.text("缓动", "Ease"))
            .options([
                SelectOption::new("p3o", "Power3 out"),
                SelectOption::new("p2o", "Power2 out"),
                SelectOption::new("p1o", "Power1 out"),
                SelectOption::new("linear", "Linear"),
            ])
            .value(match self.config.ease {
                FoldEase::Power3Out => "p3o",
                FoldEase::Power2Out => "p2o",
                FoldEase::Power1Out => "p1o",
                FoldEase::Linear => "linear",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.ease = match value.as_ref() {
                    "p2o" => FoldEase::Power2Out,
                    "p1o" => FoldEase::Power1Out,
                    "linear" => FoldEase::Linear,
                    _ => FoldEase::Power3Out,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let weight = Select::new("story-fold-weight", locale.text("字重", "Weight"))
            .options([
                SelectOption::new("400", "400"),
                SelectOption::new("500", "500"),
                SelectOption::new("600", "600"),
                SelectOption::new("700", "700"),
                SelectOption::new("800", "800"),
                SelectOption::new("900", "900"),
            ])
            .value(format!("{}", self.config.font_weight))
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.font_weight = value.parse().unwrap_or(800);
                this.edited();
                cx.notify();
            }));

        let muted = colors.text_muted;
        let row = |cells: Vec<AnyElement>| {
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_end()
                .gap(Spacing::S3)
                .children(cells)
                .into_any_element()
        };

        let panel = div()
            .id("fold-text-panel")
            .test_support()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S4)
            .rounded(Radii::CONTROL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_raised)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_semibold()
                                    .text_color(colors.foreground)
                                    .child(locale.text("配置", "Customize")),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(muted)
                                    .child(locale.text(
                                    "改参数即时重建；文案与字号会重新解析字形。",
                                    "Edits rebuild the preview; copy and size re-resolve outlines.",
                                )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                arc_ui::Button::new("story-fold-replay")
                                    .label(locale.text("重播", "Replay"))
                                    .variant(arc_ui::ButtonVariant::Primary)
                                    .size(arc_ui::ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.replay += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                arc_ui::Button::new("story-fold-reset")
                                    .label(locale.text("重置", "Reset"))
                                    .variant(arc_ui::ButtonVariant::Ghost)
                                    .size(arc_ui::ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.config = FoldTextConfig {
                                            hover_refold: true,
                                            ..FoldTextConfig::default()
                                        };
                                        this.preset = "paper";
                                        this.replay += 1;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(row(vec![
                slot(preset),
                slot(Input::new(
                    "story-fold-copy",
                    locale.text("文案", "Text"),
                    &self.text,
                )),
                slot(trigger),
            ]))
            .child(row(vec![slot(style), slot(split), slot(hinge)]))
            .child(row(vec![
                slot(stagger_from),
                slot(ease),
                cell(
                    locale.text("折叠角度", "Fold angle").into(),
                    ScrubInput::new("story-fold-angle", "")
                        .value(self.config.fold_angle as f64)
                        .min(0.0)
                        .max(180.0)
                        .step(2.0)
                        .precision(0)
                        .unit("°")
                        .disabled(flip)
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.fold_angle = *value as f32;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(row(vec![
                cell(
                    locale.text("展开时长", "Duration").into(),
                    ScrubInput::new("story-fold-duration", "")
                        .value(self.config.duration)
                        .min(0.1)
                        .max(3.0)
                        .step(0.05)
                        .precision(2)
                        .unit("s")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.duration = *value;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("逐片错开", "Stagger").into(),
                    ScrubInput::new("story-fold-stagger", "")
                        .value(self.config.stagger)
                        .min(0.0)
                        .max(0.4)
                        .step(0.005)
                        .precision(3)
                        .unit("s")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.stagger = *value;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("循环保持", "Loop hold").into(),
                    ScrubInput::new("story-fold-hold", "")
                        .value(self.config.loop_delay)
                        .min(0.2)
                        .max(5.0)
                        .step(0.1)
                        .precision(1)
                        .unit("s")
                        .disabled(!looping)
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.loop_delay = *value;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(row(vec![
                cell(
                    locale.text("透视距离", "Perspective").into(),
                    ScrubInput::new("story-fold-perspective", "")
                        .value(self.config.perspective as f64)
                        .min(120.0)
                        .max(2000.0)
                        .step(20.0)
                        .precision(0)
                        .unit("px")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.perspective = *value as f32;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("折痕暗度", "Crease").into(),
                    ScrubInput::new("story-fold-crease", "")
                        .value(self.config.crease_shading as f64)
                        .min(0.0)
                        .max(1.0)
                        .step(0.05)
                        .precision(2)
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.crease_shading = *value as f32;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("字号", "Font size").into(),
                    ScrubInput::new("story-fold-size", "")
                        .value(self.config.font_size as f64)
                        .min(24.0)
                        .max(200.0)
                        .step(2.0)
                        .precision(0)
                        .unit("px")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.font_size = *value as f32;
                            this.edited();
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(row(vec![
                slot(weight),
                cell(
                    locale.text("字距", "Letter spacing").into(),
                    ScrubInput::new("story-fold-tracking", "")
                        .value(self.config.letter_spacing as f64)
                        .min(-12.0)
                        .max(12.0)
                        .step(0.5)
                        .precision(1)
                        .unit("px")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.letter_spacing = *value as f32;
                            this.edited();
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("悬停半径", "Refold radius").into(),
                    ScrubInput::new("story-fold-radius", "")
                        .value(self.config.refold_radius as f64)
                        .min(20.0)
                        .max(400.0)
                        .step(10.0)
                        .precision(0)
                        .unit("px")
                        .disabled(!self.config.hover_refold)
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.refold_radius = *value as f32;
                            this.edited();
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S5)
                    .child(
                        Switch::new("story-fold-hover")
                            .label(locale.text("悬停折回", "Hover refold"))
                            .checked(self.config.hover_refold)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.hover_refold = *value;
                                this.edited();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(muted)
                                    .child(locale.text("折回角度", "Refold angle")),
                            )
                            .child(
                                div().w(px(150.0)).child(
                                    ScrubInput::new("story-fold-refold-angle", "")
                                        .value(self.config.refold_angle as f64)
                                        .min(0.0)
                                        .max(120.0)
                                        .step(5.0)
                                        .precision(0)
                                        .unit("°")
                                        .disabled(!self.config.hover_refold)
                                        .on_value_change(cx.listener(
                                            |this, value: &f64, _, cx| {
                                                this.config.refold_angle = *value as f32;
                                                this.edited();
                                                cx.notify();
                                            },
                                        )),
                                ),
                            ),
                    ),
            );

        let controls = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2)
            .child(
                arc_ui::Button::new("story-fold-replay-bar")
                    .label(locale.text("重播", "Replay"))
                    .variant(arc_ui::ButtonVariant::Primary)
                    .size(arc_ui::ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.replay += 1;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(muted)
                    .child(format!(
                        "{:.2}s 展开 · 逐片 {:.3}s · {:.0}° 折叠",
                        self.config.duration, self.config.stagger, self.config.fold_angle
                    )),
            );

        ComponentDocPage::new(&FOLD_TEXT_DOC, preview)
            .preview_controls(controls)
            .preview_panel(panel)
    }
}
