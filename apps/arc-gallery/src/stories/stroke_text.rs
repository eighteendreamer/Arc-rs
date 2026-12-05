//! StrokeText：把 React Bits 的「逐字描边 → 填色」时序移植到原生 GPUI。
//! 预览框保持固定尺寸，配置面板在框外；参数改动即时重建预览。

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, ColorPicker, Input, InputState, ScrubInput, Select,
    SelectOption, StrokeEase, StrokeFill, StrokeStyle, StrokeText, StrokeTextConfig, StrokeTrigger,
    WipeFrom, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, Hsla, InteractiveElement as _, IntoElement,
    ParentElement, Render, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const STROKE_TEXT_DOC: ComponentDoc = ComponentDoc {
    id: "stroke-text",
    stage: "P2",
    registry_id: "stroke-text",
    name: Bilingual::new("描边文字 Stroke text", "Stroke text"),
    description: Bilingual::new(
        "沿字体真实字形轮廓逐字「画」出文字，再让填色渗进去。适合产品字标、发布页标题这类需要一次注意力峰值的场合；不用于正文或需要频繁重播的界面元素。",
        "Draws letterforms along their real outline, one glyph at a time, then floods the fill in. Suited to wordmarks and release headlines that deserve one attention peak — not body copy or elements that replay constantly.",
    ),
    preview_code: r#"StrokeText::new("wordmark", "Arc-rs")
    .config(StrokeTextConfig {
        stroke_color: rgb(0xA78BFA).into(),
        draw_duration: 1.9,
        fill_delay: 0.2,
        stagger: 0.05,
        ..Default::default()
    })
    .replay(revision)"#,
    when_to_use: &[Bilingual::new(
        "产品名、章节标题、发布会首屏等只需要出现一次的强调文字。",
        "Product names, chapter titles or release hero copy that appear once.",
    )],
    when_not_to_use: &[Bilingual::new(
        "正文、按钮标签、频繁重渲染的列表项——重播会变成噪音；也不要放在会持续滚动的容器里。",
        "Body copy, button labels or frequently re-rendered list rows: replay becomes noise, and it must not live inside a container that keeps scrolling.",
    )],
    usage_intro: Bilingual::new(
        "组件按 `Instant` 计算进度并自行请求帧，描边结束后停止绘制。`elapsed(...)` 固定采样时刻（用于截图与静态校验）；`replay(n)` 递增即重播。字体轮廓在后台线程解析，解析期间保留布局高度、不阻塞窗口。",
        "Progress is derived from `Instant` and frames are requested only while drawing. `elapsed(...)` freezes the sample time for screenshots, and bumping `replay(n)` restarts the timeline. Glyph outlines resolve on a background thread; the box keeps its height meanwhile, so the window never blocks.",
    ),
    usage_code: r#"use arc_ui::{StrokeText, StrokeTextConfig};

StrokeText::new("wordmark", "Arc-rs")
    .config(StrokeTextConfig::default())
    .replay(self.revision)"#,
    api_props: &[
        ApiPropDoc {
            name: "StrokeText::new(id, text)",
            ty: "impl Into<ElementId> / impl Into<SharedString>",
            default: "—",
            description: Bilingual::new(
                "文案按字符拆分为独立字形，最长 160 字符。",
                "Copy is split per glyph, capped at 160 characters.",
            ),
        },
        ApiPropDoc {
            name: ".config(StrokeTextConfig)",
            ty: "StrokeTextConfig",
            default: "见下表",
            description: Bilingual::new(
                "描边、填色、时序、字体与触发方式的完整配置。",
                "Full configuration for stroke, fill, timing, type and trigger.",
            ),
        },
        ApiPropDoc {
            name: ".replay(u64)",
            ty: "u64",
            default: "0",
            description: Bilingual::new(
                "递增即从头重播，不会重建字形路径。",
                "Increment to restart from zero without rebuilding glyph paths.",
            ),
        },
        ApiPropDoc {
            name: ".elapsed(secs)",
            ty: "f64",
            default: "—",
            description: Bilingual::new(
                "固定采样时刻，用于静态预览与截图验收。",
                "Freezes the sample time for static previews and screenshot checks.",
            ),
        },
        ApiPropDoc {
            name: "config.draw_duration / fill_delay / stagger",
            ty: "f64",
            default: "1.9 / 0.2 / 0.05",
            description: Bilingual::new(
                "单字描边时长、描边与填色之间的停顿、相邻字符的错开量。",
                "Per-glyph draw time, pause before fill, and stagger between characters.",
            ),
        },
        ApiPropDoc {
            name: "config.stroke_style / stroke_width / dash_length",
            ty: "StrokeStyle / f32 / f32",
            default: "Solid / 1.4 / 10",
            description: Bilingual::new(
                "实线、虚线或点线；虚线与点线按弧长切段，`marching` 可让它们持续流动。",
                "Solid, dashed or dotted; dashes are cut by arc length and `marching` keeps them flowing.",
            ),
        },
        ApiPropDoc {
            name: "config.fill_mode / wipe_from",
            ty: "StrokeFill / WipeFrom",
            default: "Fade / Left",
            description: Bilingual::new(
                "填色方式：淡入、按方向擦入，或不填色只留轮廓。",
                "Fill style: fade, directional wipe, or outline only.",
            ),
        },
        ApiPropDoc {
            name: "config.trigger",
            ty: "StrokeTrigger",
            default: "Mount",
            description: Bilingual::new(
                "何时开始：挂载、悬停、首次入视口或无限循环。",
                "When to start: on mount, hover, first in view, or looping.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "外层是 `Role::Image` 并以完整文案作为无障碍名称，屏幕阅读器读一次完整词句而不是逐字。",
        "The wrapper is `Role::Image` labelled with the full string, so screen readers announce the word once instead of per glyph.",
    )],
    motion: &[Bilingual::new(
        "描边按弧长推进（默认 1.9s，`power2.out`），每字错开 0.05s，随后填色淡入 0.95s。减弱动画下直接呈现终态，不绘制过程帧。",
        "Outlines advance by arc length (1.9s, `power2.out`) with a 0.05s stagger, then the fill fades over 0.95s. Under reduced motion the end state appears immediately with no in-between frames.",
    )],
    responsive: &[Bilingual::new(
        "字形按容器等比缩放并水平居中；容器变窄时整体缩小而不是换行或截断。",
        "Glyphs scale uniformly to the container and stay centred; a narrower box shrinks the word instead of wrapping or clipping.",
    )],
    performance: &[Bilingual::new(
        "字形轮廓按文案与字体参数缓存（上限 32 套），绘制期只做弧长切段；静止后不再请求帧。",
        "Outlines are cached per copy and type settings (32 entries); painting only slices by arc length, and idle rest requests no frames.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：React Bits `StrokeText`（JS + GSAP 时间线）。本地用 `ttf-parser` 读取真实轮廓、`PathBuilder::stroke` 绘制，GSAP 的 ScrollTrigger / 虚线 mask 腐蚀效果未移植，改为按弧长切段与内容遮罩擦入。",
        "Upstream: React Bits `StrokeText` (JS + GSAP timeline). Locally the outline comes from `ttf-parser` and is drawn with `PathBuilder::stroke`; GSAP's ScrollTrigger and erode-mask dashes are replaced by arc-length slicing and a content-mask wipe.",
    )],
};

/// 预设只调整描边/填色/触发相关字段，保留当前字体设置。
const PRESETS: &[(&str, &str, &str)] = &[
    ("draw", "描边绘制 Draw", "Stroke draw"),
    ("outline", "仅轮廓 Outline", "Outline only"),
    ("march", "流动虚线 Marching", "Marching dots"),
    ("shadow", "擦入阴影 Wipe", "Wipe + shadow"),
];

fn preset_config(preset: &str, base: &StrokeTextConfig) -> StrokeTextConfig {
    let mut next = StrokeTextConfig {
        font_family: base.font_family.clone(),
        font_size: base.font_size,
        font_weight: base.font_weight,
        letter_spacing: base.letter_spacing,
        ..StrokeTextConfig::default()
    };
    match preset {
        "outline" => {
            next.fill_mode = StrokeFill::None;
            next.stroke_style = StrokeStyle::Dashed;
            next.stroke_width = 1.6;
        }
        "march" => {
            next.stroke_style = StrokeStyle::Dotted;
            next.marching = true;
            next.trigger = StrokeTrigger::Loop;
            next.draw_duration = 1.2;
        }
        "shadow" => {
            next.fill_mode = StrokeFill::Wipe;
            next.wipe_from = WipeFrom::Bottom;
            next.shadow = true;
            next.fill_delay = 0.1;
        }
        _ => {}
    }
    next
}

fn hex_of(color: Hsla) -> SharedString {
    let rgba: gpui_kit::Rgba = color.into();
    format!(
        "#{:02X}{:02X}{:02X}",
        (rgba.r * 255.0).round().clamp(0.0, 255.0) as u8,
        (rgba.g * 255.0).round().clamp(0.0, 255.0) as u8,
        (rgba.b * 255.0).round().clamp(0.0, 255.0) as u8
    )
    .into()
}

fn hsla_of(value: &str, fallback: Hsla) -> Hsla {
    parse_color(value, 270.0)
        .map(|hsva| rgba_to_hsla(hsv_to_rgb(hsva)))
        .unwrap_or(fallback)
}

pub struct StrokeTextStory {
    text: Entity<InputState>,
    config: StrokeTextConfig,
    preset: &'static str,
    replay: u64,
}

impl StrokeTextStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Arc-rs")
                .default_value("Arc-rs")
        });
        // 输入框自己持有焦点与文本状态，这里只跟随它重新渲染预览。
        cx.observe(&text, |_, _, cx| cx.notify()).detach();
        Self {
            text,
            config: StrokeTextConfig::default(),
            preset: "draw",
            replay: 0,
        }
    }

    fn edited(&mut self) {
        // 手动改任意参数后不再是预设，下拉框显示「自定义」。
        self.preset = "custom";
    }
}

/// 无自带标签的单元格（ScrubInput / ColorPicker 由自己或这里补标签）。
/// `min_w_0` 是关键：子控件多为 `w_full`，不放开最小宽度会把整行撑成单列。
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

/// 自带标签的控件（Select / Input / ColorPicker）只负责分配列宽。
fn slot(control: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(control).into_any_element()
}

impl Render for StrokeTextStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let text = self.text.read(cx).value();

        let preview = div().w_full().flex().items_center().justify_center().child(
            StrokeText::new("stroke-text-wordmark", text.clone())
                .config(self.config.clone())
                .replay(self.replay),
        );

        let solid = self.config.stroke_style != StrokeStyle::Solid;
        let wipe = self.config.fill_mode == StrokeFill::Wipe;
        let following = self.config.fill_color.is_none();

        let preset = Select::new("story-stroke-preset", locale.text("预设", "Preset"))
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
                    "outline" => "outline",
                    "march" => "march",
                    "shadow" => "shadow",
                    _ => "draw",
                };
                this.config = preset_config(this.preset, &this.config);
                this.replay += 1;
                cx.notify();
            }));

        let trigger = Select::new("story-stroke-trigger", locale.text("触发", "Trigger"))
            .options([
                SelectOption::new("mount", locale.text("挂载即播", "On mount")),
                SelectOption::new("hover", locale.text("悬停播放", "On hover")),
                SelectOption::new("scroll", locale.text("入视口", "In view")),
                SelectOption::new("loop", locale.text("循环", "Loop")),
            ])
            .value(match self.config.trigger {
                StrokeTrigger::Mount => "mount",
                StrokeTrigger::Hover => "hover",
                StrokeTrigger::Scroll => "scroll",
                StrokeTrigger::Loop => "loop",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.trigger = match value.as_ref() {
                    "hover" => StrokeTrigger::Hover,
                    "scroll" => StrokeTrigger::Scroll,
                    "loop" => StrokeTrigger::Loop,
                    _ => StrokeTrigger::Mount,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let fill_mode = Select::new("story-stroke-fill", locale.text("填色", "Fill"))
            .options([
                SelectOption::new("fade", locale.text("淡入", "Fade")),
                SelectOption::new("wipe", locale.text("擦入", "Wipe")),
                SelectOption::new("none", locale.text("不填色", "None")),
            ])
            .value(match self.config.fill_mode {
                StrokeFill::Fade => "fade",
                StrokeFill::Wipe => "wipe",
                StrokeFill::None => "none",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.fill_mode = match value.as_ref() {
                    "wipe" => StrokeFill::Wipe,
                    "none" => StrokeFill::None,
                    _ => StrokeFill::Fade,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let wipe_from = Select::new("story-stroke-wipe", locale.text("擦入方向", "Wipe from"))
            .options([
                SelectOption::new("left", locale.text("从左", "Left")),
                SelectOption::new("right", locale.text("从右", "Right")),
                SelectOption::new("top", locale.text("从上", "Top")),
                SelectOption::new("bottom", locale.text("从下", "Bottom")),
            ])
            .value(match self.config.wipe_from {
                WipeFrom::Left => "left",
                WipeFrom::Right => "right",
                WipeFrom::Top => "top",
                WipeFrom::Bottom => "bottom",
            })
            .disabled(!wipe)
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.wipe_from = match value.as_ref() {
                    "right" => WipeFrom::Right,
                    "top" => WipeFrom::Top,
                    "bottom" => WipeFrom::Bottom,
                    _ => WipeFrom::Left,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let ease = Select::new("story-stroke-ease", locale.text("缓动", "Ease"))
            .options([
                SelectOption::new("p2o", "Power2 out"),
                SelectOption::new("linear", "Linear"),
                SelectOption::new("p2io", "Power2 in-out"),
                SelectOption::new("p3o", "Power3 out"),
            ])
            .value(match self.config.ease {
                StrokeEase::Power2Out => "p2o",
                StrokeEase::Linear => "linear",
                StrokeEase::Power2InOut => "p2io",
                StrokeEase::Power3Out => "p3o",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.ease = match value.as_ref() {
                    "linear" => StrokeEase::Linear,
                    "p2io" => StrokeEase::Power2InOut,
                    "p3o" => StrokeEase::Power3Out,
                    _ => StrokeEase::Power2Out,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let stroke_style = Select::new("story-stroke-style", locale.text("线型", "Style"))
            .options([
                SelectOption::new("solid", locale.text("实线", "Solid")),
                SelectOption::new("dashed", locale.text("虚线", "Dashed")),
                SelectOption::new("dotted", locale.text("点线", "Dotted")),
            ])
            .value(match self.config.stroke_style {
                StrokeStyle::Solid => "solid",
                StrokeStyle::Dashed => "dashed",
                StrokeStyle::Dotted => "dotted",
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.stroke_style = match value.as_ref() {
                    "dashed" => StrokeStyle::Dashed,
                    "dotted" => StrokeStyle::Dotted,
                    _ => StrokeStyle::Solid,
                };
                this.edited();
                this.replay += 1;
                cx.notify();
            }));

        let weight = Select::new("story-stroke-weight", locale.text("字重", "Weight"))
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
        let foreground = colors.foreground;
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
            .id("stroke-text-panel")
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
                                    "改动即时重建预览；文字与字号会重新解析字形。",
                                    "Edits rebuild the preview; copy and size re-resolve outlines.",
                                )),
                            ),
                    )
                    .child(
                        Button::new("story-stroke-reset")
                            .label(locale.text("重置", "Reset"))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.config = StrokeTextConfig::default();
                                this.preset = "draw";
                                this.replay += 1;
                                cx.notify();
                            })),
                    ),
            )
            .child(row(vec![
                slot(preset),
                slot(Input::new(
                    "story-stroke-copy",
                    locale.text("文案", "Text"),
                    &self.text,
                )),
                slot(trigger),
            ]))
            .child(row(vec![slot(fill_mode), slot(wipe_from), slot(ease)]))
            .child(row(vec![
                slot(stroke_style),
                cell(
                    locale.text("描边粗细", "Stroke width").into(),
                    ScrubInput::new("story-stroke-width", "")
                        .value(self.config.stroke_width as f64)
                        .min(0.2)
                        .max(8.0)
                        .step(0.1)
                        .precision(1)
                        .unit("px")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.stroke_width = *value as f32;
                            this.edited();
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("虚线长度", "Dash length").into(),
                    ScrubInput::new("story-stroke-dash", "")
                        .value(self.config.dash_length as f64)
                        .min(1.0)
                        .max(40.0)
                        .step(1.0)
                        .precision(0)
                        .unit("px")
                        .disabled(!solid)
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.dash_length = *value as f32;
                            this.edited();
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(row(vec![
                cell(
                    locale.text("描边时长", "Draw duration").into(),
                    ScrubInput::new("story-stroke-draw", "")
                        .value(self.config.draw_duration)
                        .min(0.2)
                        .max(6.0)
                        .step(0.1)
                        .precision(1)
                        .unit("s")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.draw_duration = *value;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("填色延迟", "Fill delay").into(),
                    ScrubInput::new("story-stroke-fill-delay", "")
                        .value(self.config.fill_delay)
                        .min(0.0)
                        .max(3.0)
                        .step(0.05)
                        .precision(2)
                        .unit("s")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.fill_delay = *value;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
                cell(
                    locale.text("逐字间隔", "Stagger").into(),
                    ScrubInput::new("story-stroke-stagger", "")
                        .value(self.config.stagger)
                        .min(0.0)
                        .max(0.4)
                        .step(0.01)
                        .precision(2)
                        .unit("s")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.stagger = *value;
                            this.edited();
                            this.replay += 1;
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(row(vec![
                cell(
                    locale.text("字号", "Font size").into(),
                    ScrubInput::new("story-stroke-size", "")
                        .value(self.config.font_size as f64)
                        .min(24.0)
                        .max(240.0)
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
                slot(weight),
                cell(
                    locale.text("字距", "Letter spacing").into(),
                    ScrubInput::new("story-stroke-tracking", "")
                        .value(self.config.letter_spacing as f64)
                        .min(-16.0)
                        .max(16.0)
                        .step(1.0)
                        .precision(0)
                        .unit("px")
                        .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                            this.config.letter_spacing = *value as f32;
                            this.edited();
                            cx.notify();
                        })),
                    colors,
                ),
            ]))
            .child(row(vec![
                slot(
                    ColorPicker::new("story-stroke-stroke-color")
                        .label(locale.text("描边色", "Stroke"))
                        .value(hex_of(self.config.stroke_color))
                        .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.config.stroke_color = hsla_of(value, this.config.stroke_color);
                            this.edited();
                            cx.notify();
                        })),
                ),
                slot(
                    ColorPicker::new("story-stroke-fill-color")
                        .label(locale.text("填色", "Fill"))
                        .value(hex_of(self.config.fill_color.unwrap_or(foreground)))
                        .disabled(following)
                        .on_value_change(cx.listener(move |this, value: &SharedString, _, cx| {
                            this.config.fill_color = Some(hsla_of(value, foreground));
                            this.edited();
                            cx.notify();
                        })),
                ),
                slot(
                    ColorPicker::new("story-stroke-shadow-color")
                        .label(locale.text("阴影", "Shadow"))
                        .value(hex_of(
                            self.config.shadow_color.unwrap_or(self.config.stroke_color),
                        ))
                        .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                            this.config.shadow_color =
                                Some(hsla_of(value, this.config.stroke_color));
                            this.edited();
                            cx.notify();
                        })),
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
                        arc_ui::Switch::new("story-stroke-reverse")
                            .label(locale.text("反向错开", "Reverse"))
                            .checked(self.config.reverse)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.reverse = *value;
                                this.edited();
                                this.replay += 1;
                                cx.notify();
                            })),
                    )
                    .child(
                        arc_ui::Switch::new("story-stroke-hover")
                            .label(locale.text("悬停重画", "Hover redraw"))
                            .checked(self.config.hover_redraw)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.hover_redraw = *value;
                                this.edited();
                                cx.notify();
                            })),
                    )
                    .child(
                        arc_ui::Switch::new("story-stroke-marching")
                            .label(locale.text("流动虚线", "Marching"))
                            .checked(self.config.marching)
                            .disabled(!solid)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.marching = *value;
                                this.edited();
                                cx.notify();
                            })),
                    )
                    .child(
                        arc_ui::Switch::new("story-stroke-shadow")
                            .label(locale.text("阴影", "Shadow"))
                            .checked(self.config.shadow)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.shadow = *value;
                                this.edited();
                                cx.notify();
                            })),
                    )
                    .child(
                        arc_ui::Switch::new("story-stroke-follow")
                            .label(locale.text("填色跟随文字", "Fill follows text"))
                            .checked(following)
                            .on_checked_change(cx.listener(move |this, value: &bool, _, cx| {
                                this.config.fill_color =
                                    if *value { None } else { Some(foreground) };
                                this.edited();
                                cx.notify();
                            })),
                    ),
            );

        let controls = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2)
            .child(
                Button::new("story-stroke-replay")
                    .label(locale.text("重播", "Replay"))
                    .variant(ButtonVariant::Primary)
                    .size(ButtonSize::Sm)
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
                        "{:.1}s 描边 · +{:.2}s 填色 · 逐字 {:.2}s",
                        self.config.draw_duration, self.config.fill_delay, self.config.stagger
                    )),
            );

        ComponentDocPage::new(&STROKE_TEXT_DOC, preview)
            .preview_controls(controls)
            .preview_panel(panel)
    }
}
