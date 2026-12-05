//! React Bits PulseHeart 原生展示（点赞心跳胶囊）。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ColorPicker, PulseHeart, PulseHeartConfig, ScrubInput, Select, SelectOption, Switch,
    hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "pulse-heart",
    stage: "P5",
    registry_id: "pulse-heart",
    name: Bilingual::new("脉冲爱心 Pulse heart", "Pulse heart"),
    description: Bilingual::new(
        "点赞心跳胶囊：点击时 glyph 在 40% 处翻面（缩小→换色→back-out 回弹），胶囊同步收缩 beat%，计数最后一位滚动，999→1000 时整体滚动；隐藏计数时收缩为圆形。",
        "A like pill: on tap the glyph flips at 40% (shrink, recolor, back-out rebound) while the pill contracts by beat%, the count digit rolls, and 999→1000 rolls the whole number; hiding the count collapses to a circle.",
    ),
    preview_code: r#"PulseHeart::new("like")
    .label("likes")
    .default_liked(false)
    .count(1204)
    .on_change(|(liked, count), _, _| { /* 同步 */ })"#,
    when_to_use: &[Bilingual::new(
        "点赞、收藏、喜欢等轻量反馈按钮；数值变化需要可感知的滚动动画。",
        "Like, favorite and appreciation buttons; count changes deserve a perceptible roll.",
    )],
    when_not_to_use: &[Bilingual::new(
        "需要提交语义的确认操作用 SlideCommit / HoldToConfirm；带文字标签的开关用 Switch。",
        "Use SlideCommit / HoldToConfirm for commit semantics and Switch for labeled toggles.",
    )],
    usage_intro: Bilingual::new(
        "受控传 `.liked(bool)`，非受控传 `.default_liked(bool)`；`.config(PulseHeartConfig)` 控制几何（size/corner）、动效（duration_ms/overshoot/beat/roll_duration_ms）与四色。",
        "Controlled via `.liked(bool)`, uncontrolled via `.default_liked(bool)`; `.config(PulseHeartConfig)` tunes geometry (size/corner), motion (duration_ms/overshoot/beat/roll_duration_ms) and the four colors.",
    ),
    usage_code: r#"use arc_ui::{PulseHeart, PulseHeartConfig};
PulseHeart::new("like")
    .count(999)
    .config(PulseHeartConfig { overshoot: 1.7, ..Default::default() })
    .on_change(|(liked, count), _, cx| { /* ... */ })"#,
    api_props: &[
        ApiPropDoc {
            name: "liked / default_liked",
            ty: "Option<bool> / bool",
            default: "None / false",
            description: Bilingual::new(
                "受控与非受控两种状态接入；受控时状态变化仍会播放完整动画。",
                "Controlled and uncontrolled state; the controlled variant still plays the full animation.",
            ),
        },
        ApiPropDoc {
            name: "count",
            ty: "i64",
            default: "0",
            description: Bilingual::new(
                "千位分隔计数；最后一位变化单位滚动，位数变化整体滚动。",
                "Thousands-separated count; the last digit rolls per digit, digit-count changes roll the whole number.",
            ),
        },
        ApiPropDoc {
            name: "config.duration_ms / roll_duration_ms",
            ty: "f32",
            default: "560 / 350",
            description: Bilingual::new(
                "心跳 run 总时长与计数滚动时长（毫秒）；翻面固定在 run 的 40%。",
                "Heartbeat run and roll durations in ms; the flip lands at 40% of the run.",
            ),
        },
        ApiPropDoc {
            name: "config.overshoot / beat / dot_size",
            ty: "f32",
            default: "1.7 / 3.0 / 0.3",
            description: Bilingual::new(
                "回弹越过幅度（back 系数）、胶囊收缩百分比与翻面瞬间缩小比例。",
                "Rebound overshoot (back coefficient), pill contraction percent, and flip shrink ratio.",
            ),
        },
        ApiPropDoc {
            name: "config.show_count / idle_outline",
            ty: "bool",
            default: "true / true",
            description: Bilingual::new(
                "隐藏计数收缩为圆形；idle_outline 切换轮廓/实心 idle glyph。",
                "Hide the count to collapse to a circle; idle_outline toggles the outlined idle glyph.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Fn(&(bool, i64), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击后的 (liked, count) 载荷回调。",
                "Receives the (liked, count) payload after a tap.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "Role::Button + aria-pressed + aria-label（默认「Like」，可覆盖）；禁用时忽略输入。",
        "Role::Button with aria-pressed and an aria-label (default \"Like\"); disabled ignores input.",
    )],
    motion: &[Bilingual::new(
        "560ms run：0–40% glyph 缩小并换色，40% 处翻面，40–100% back-out(1.7) 回弹越过静止点；胶囊同步收缩 3%；计数 350ms 单位滚动。",
        "A 560ms run: glyph shrinks and recolors to 40%, flips, then back-out(1.7) rebounds past rest from 40–100%; the pill contracts 3% in sync; the count rolls 350ms per digit.",
    )],
    responsive: &[Bilingual::new(
        "胶囊尺寸由 glyph size 推导（20–96px 钳制）；隐藏计数时退化为方形圆角按钮。",
        "The pill derives from glyph size (clamped 20–96px); hiding the count degrades to a rounded square.",
    )],
    performance: &[Bilingual::new(
        "idle 逐帧呼吸请求动画帧，run 结束回到 idle 节奏；glyph 轮廓用 PathBuilder stroke 一次成型。",
        "Idle breathing requests frames per beat and settles back after a run; the glyph outline strokes in one PathBuilder pass.",
    )],
    ai_notes: &[Bilingual::new(
        "GPUI 无 CSS keyframes，翻面动画按 run 进度逐帧采样 back_ease；计数滚动用单字位滚动避免整段重排闪烁。",
        "Without CSS keyframes, the flip samples back_ease per frame over run progress; the count rolls per-digit to avoid full-block reflow flicker.",
    )],
};

pub struct PulseHeartStory {
    config: PulseHeartConfig,
    liked_color: SharedString,
    idle_color: SharedString,
    pill_color: SharedString,
    text_color: SharedString,
    mode: SharedString,
    count: i64,
    message: SharedString,
}

impl PulseHeartStory {
    pub fn new() -> Self {
        Self {
            config: PulseHeartConfig::default(),
            liked_color: "#ff4d6d".into(),
            idle_color: "".into(),
            pill_color: "".into(),
            text_color: "".into(),
            mode: "uncontrolled".into(),
            count: 1204,
            message: "点击爱心：40% 处翻面 + 胶囊收缩 + 计数滚动".into(),
        }
    }
}

fn cell(e: impl IntoElement) -> gpui_kit::AnyElement {
    div().flex_1().min_w_0().child(e).into_any_element()
}
fn row(v: Vec<gpui_kit::AnyElement>) -> gpui_kit::AnyElement {
    div()
        .w_full()
        .flex()
        .items_end()
        .gap(Spacing::S3)
        .children(v)
        .into_any_element()
}

impl Render for PulseHeartStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        let mut c = self.config;
        c.liked_color = parse(&self.liked_color).unwrap_or(c.liked_color);
        c.idle_color = parse(&self.idle_color).unwrap_or(c.idle_color);
        c.pill_color = parse(&self.pill_color).unwrap_or(c.pill_color);
        c.text_color = parse(&self.text_color).unwrap_or(c.text_color);
        let mode = self.mode.clone();
        let controlled = mode == "controlled";

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S6)
            .p(Spacing::S6)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                PulseHeart::new("ph-demo")
                    .label("likes")
                    .count(self.count)
                    .config(c)
                    .on_change(cx.listener(|this, ev: &arc_ui::PulseHeartChange, _, cx| {
                        let (liked, n) = *ev;
                        this.count = n;
                        this.message = if liked {
                            format!("❤ liked → {n}").into()
                        } else {
                            format!("unliked → {n}").into()
                        };
                        cx.notify();
                    })),
            )
            .child(
                PulseHeart::new("ph-demo-circle")
                    .count(0)
                    .config(PulseHeartConfig {
                        show_count: false,
                        size: 44.0,
                        ..c
                    }),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );

        macro_rules! num {
            ($f:ident, $label:literal, $lo:expr, $hi:expr, $step:expr, $precision:expr) => {
                cell(
                    ScrubInput::new(concat!("ph-", stringify!($f)), $label)
                        .value(self.config.$f as f64)
                        .min($lo)
                        .max($hi)
                        .step($step)
                        .precision($precision)
                        .unit(if stringify!($f).contains("ms") {
                            "ms"
                        } else {
                            ""
                        })
                        .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                            this.config.$f = *v as f32;
                            cx.notify();
                        })),
                )
            };
        }
        macro_rules! color {
            ($f:ident, $label:literal, $fallback:expr) => {
                cell(
                    ColorPicker::new(concat!("ph-", stringify!($f)))
                        .label($label)
                        .value(super::theme_color_value(&self.$f, $fallback))
                        .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.$f = v.clone();
                            cx.notify();
                        })),
                )
            };
        }

        let mode_select = Select::new("ph-mode", "mode")
            .options([
                SelectOption::new("uncontrolled", "非受控 Uncontrolled"),
                SelectOption::new("controlled", "受控 Controlled"),
            ])
            .value(mode)
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.mode = v.clone();
                cx.notify();
            }));

        let count_scrub = ScrubInput::new("ph-count", "Count")
            .value(self.count as f64)
            .min(0.)
            .max(99_999.)
            .step(1.)
            .precision(0)
            .unit("")
            .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                this.count = *v as i64;
                cx.notify();
            }));

        let panel = div()
            .id("pulse-heart-panel")
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .p(Spacing::S4)
            .rounded(Radii::CONTROL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_raised)
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_semibold()
                    .child("Customize"),
            )
            .child(row(vec![cell(mode_select), cell(count_scrub)]))
            .child(row(vec![
                num!(size, "Size", 20., 96., 2., 0),
                num!(duration_ms, "Duration", 120., 2000., 20., 0),
            ]))
            .child(row(vec![
                num!(overshoot, "Overshoot", 0., 4., 0.1, 1),
                num!(beat, "Beat %", 0., 20., 1., 0),
                num!(roll_duration_ms, "Roll", 60., 1000., 10., 0),
            ]))
            .child(row(vec![
                cell(
                    Switch::new("ph-show-count")
                        .label("Show count")
                        .checked(self.config.show_count)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.config.show_count = *v;
                            cx.notify();
                        })),
                ),
                cell(
                    Switch::new("ph-idle-outline")
                        .label("Idle outline")
                        .checked(self.config.idle_outline)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.config.idle_outline = *v;
                            cx.notify();
                        })),
                ),
            ]))
            .child(row(vec![
                color!(liked_color, "Liked", c.liked_color),
                color!(idle_color, "Idle", colors.text_secondary),
                color!(pill_color, "Pill", gpui_kit::Hsla::transparent_black()),
            ]))
            .child(row(vec![color!(text_color, "Text", colors.foreground)]))
            .child(
                Button::new("ph-reset")
                    .label("Reset config")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.config = PulseHeartConfig::default();
                        this.liked_color = "#ff4d6d".into();
                        this.idle_color = "".into();
                        this.pill_color = "".into();
                        this.text_color = "".into();
                        this.message = "已恢复默认配置".into();
                        cx.notify();
                    })),
            );
        let _ = controlled;
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
