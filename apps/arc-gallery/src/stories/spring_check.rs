//! React Bits SpringCheck 原生展示（弹簧勾选行）。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ColorPicker, ScrubInput, Select, SelectOption, SpringCheck, SpringCheckConfig,
    StrikeOrigin, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "spring-check",
    stage: "P5",
    registry_id: "spring-check",
    name: Bilingual::new("弹簧勾选 Spring check", "Spring check"),
    description: Bilingual::new(
        "弹簧勾选行：勾选时方形（或圆形）从中心膨胀，对勾按 strike_lag 延迟逐段画出，标签文字保留 done_opacity；划线方向可选左/中/右，关闭时对勾擦除并收缩回去。与 Switch 的滑块语义不同，它强调「打勾」的书写感。",
        "A springy checkbox row: on check the box inflates from center, the tick draws segment-by-segment after strike_lag, and the label dims to done_opacity; strike origin chooses left/center/right, and unchecking erases the tick and collapses. Unlike Switch it emphasizes the written-tick gesture.",
    ),
    preview_code: r#"SpringCheck::new("ship")
    .label("Ship the build")
    .default_checked(false)
    .on_change(|checked, _, _| { /* 同步 */ })"#,
    when_to_use: &[Bilingual::new(
        "任务清单、发布确认、条款勾选等需要「完成感」打勾动画的行项目。",
        "Todo rows, ship confirmations and terms checks where a satisfying tick animation helps.",
    )],
    when_not_to_use: &[Bilingual::new(
        "开关语义（立即生效的布尔设置）用 Switch；多选项内联选择用 Checkbox 组。",
        "Use Switch for instant boolean settings and Checkbox groups for inline multi-select.",
    )],
    usage_intro: Bilingual::new(
        "受控传 `.checked(bool)`，非受控传 `.default_checked(bool)`；`.config(SpringCheckConfig)` 控制方框几何（box_size/box_radius）、弹簧（bounce）、划线（strike_lag/strike）与 done_opacity。",
        "Controlled via `.checked(bool)`, uncontrolled via `.default_checked(bool)`; `.config(SpringCheckConfig)` tunes box geometry (box_size/box_radius), spring (bounce), tick (strike_lag/strike) and done_opacity.",
    ),
    usage_code: r#"use arc_ui::{SpringCheck, SpringCheckConfig, StrikeOrigin};
SpringCheck::new("terms")
    .label("I agree to the terms")
    .config(SpringCheckConfig { strike: StrikeOrigin::Center, ..Default::default() })
    .on_change(|checked, _, _| save(checked))"#,
    api_props: &[
        ApiPropDoc {
            name: "checked / default_checked",
            ty: "Option<bool> / bool",
            default: "None / false",
            description: Bilingual::new(
                "受控与非受控接入；切换都走弹簧动画。",
                "Controlled and uncontrolled; both directions animate on the spring.",
            ),
        },
        ApiPropDoc {
            name: "config.bounce",
            ty: "f32",
            default: "0.2",
            description: Bilingual::new(
                "膨胀过冲量（0 直达，0.5 回弹两次；React bounce 语义）。",
                "Inflation overshoot (0 lands direct, 0.5 rebounds twice; React bounce semantics).",
            ),
        },
        ApiPropDoc {
            name: "config.strike_lag / strike",
            ty: "f32 / StrikeOrigin",
            default: "0.12 / Left",
            description: Bilingual::new(
                "划线相对填充的延迟比例与起始方向（Left/Center/Right/None）。",
                "Tick delay relative to fill and its origin (Left/Center/Right/None).",
            ),
        },
        ApiPropDoc {
            name: "config.done_opacity",
            ty: "f32",
            default: "0.42",
            description: Bilingual::new(
                "勾选后标签保留的透明度。",
                "Label opacity after checking.",
            ),
        },
        ApiPropDoc {
            name: "config.box_size / box_radius",
            ty: "f32",
            default: "28 / 9",
            description: Bilingual::new(
                "方框边长与圆角（半径=边长一半即圆形）。",
                "Box side and radius (radius = half side makes a circle).",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Fn(&bool, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击后的勾选态回调。",
                "Receives the checked state after a tap.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "Role::CheckBox + aria-label；禁用整行降透明并忽略输入。",
        "Role::CheckBox with an aria-label; disabled dims the row and ignores input.",
    )],
    motion: &[Bilingual::new(
        "填充从中心 spring 膨胀（视觉 0.2s、bounce 过冲）；对勾在 strike_lag 后按两段折线逐段画出；取消时反向擦除；reduced motion 瞬时切换。",
        "Fill inflates from center on a spring (0.2s visual, bounce overshoot); the tick draws its two polyline segments after strike_lag; unchecking erases in reverse; reduced motion snaps.",
    )],
    responsive: &[Bilingual::new(
        "整行高度随 box_size 与 font_size 推导；标签截断显示。",
        "Row height derives from box_size and font_size; the label truncates.",
    )],
    performance: &[Bilingual::new(
        "run 期间单张 canvas 逐帧绘制填充与对勾；落定后停止请求动画帧。",
        "One canvas paints fill and tick per frame during the run; settled rows stop requesting frames.",
    )],
    ai_notes: &[Bilingual::new(
        "GPUI 无 SVG pathLength，对勾逐段长度按 arc_spring 采样裁剪折线；方框填充用 PathBuilder 圆角矩形近似。",
        "Without SVG pathLength, tick segments clip a polyline by arc_spring sampling; the fill approximates a rounded rect via PathBuilder.",
    )],
};

pub struct SpringCheckStory {
    config: SpringCheckConfig,
    color: SharedString,
    fill_color: SharedString,
    check_color: SharedString,
    message: SharedString,
}

impl SpringCheckStory {
    pub fn new() -> Self {
        Self {
            config: SpringCheckConfig::default(),
            color: "".into(),
            fill_color: "#22c55e".into(),
            check_color: "#ffffff".into(),
            message: "点击行勾选：填充膨胀 + 对勾逐段画出".into(),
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

impl Render for SpringCheckStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        let mut c = self.config.clone();
        if let Some(v) = parse(&self.color) {
            c.color = v;
        }
        if let Some(v) = parse(&self.fill_color) {
            c.fill_color = v;
        }
        if let Some(v) = parse(&self.check_color) {
            c.check_color = v;
        }

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S5)
            .p(Spacing::S6)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                SpringCheck::new("sc-demo")
                    .label("Ship the build")
                    .default_checked(false)
                    .config(c.clone())
                    .on_change(cx.listener(|this, v: &bool, _, cx| {
                        this.message = if *v {
                            "✓ checked：填充 spring 膨胀、对勾按 strike_lag 画出".into()
                        } else {
                            "unchecked：对勾擦除、填充收缩".into()
                        };
                        cx.notify();
                    })),
            )
            .child(
                SpringCheck::new("sc-demo-circle")
                    .label("圆形变体 Circle variant")
                    .default_checked(true)
                    .config(SpringCheckConfig {
                        box_radius: 14.0,
                        ..c.clone()
                    }),
            )
            .child(
                SpringCheck::new("sc-demo-disabled")
                    .label("禁用 Disabled")
                    .default_checked(false)
                    .config(SpringCheckConfig {
                        disabled: true,
                        ..c.clone()
                    }),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );

        macro_rules! num {
            ($f:ident, $label:literal, $lo:expr, $hi:expr, $step:expr, $precision:expr, $unit:literal) => {
                cell(
                    ScrubInput::new(concat!("sc-", stringify!($f)), $label)
                        .value(self.config.$f as f64)
                        .min($lo)
                        .max($hi)
                        .step($step)
                        .precision($precision)
                        .unit($unit)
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
                    ColorPicker::new(concat!("sc-", stringify!($f)))
                        .label($label)
                        .value(super::theme_color_value(&self.$f, $fallback))
                        .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.$f = v.clone();
                            cx.notify();
                        })),
                )
            };
        }

        let strike_name = match self.config.strike {
            StrikeOrigin::Left => "left",
            StrikeOrigin::Center => "center",
            StrikeOrigin::Right => "right",
            StrikeOrigin::None => "none",
        };
        let strike_select = Select::new("sc-strike", "strike")
            .options([
                SelectOption::new("left", "Left"),
                SelectOption::new("center", "Center"),
                SelectOption::new("right", "Right"),
                SelectOption::new("none", "None"),
            ])
            .value(SharedString::from(strike_name))
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.config.strike = StrikeOrigin::parse(v.as_ref());
                cx.notify();
            }));

        let panel = div()
            .id("spring-check-panel")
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
            .child(row(vec![
                cell(strike_select),
                num!(bounce, "Bounce", 0., 0.5, 0.02, 2, ""),
            ]))
            .child(row(vec![
                num!(strike_lag, "Strike lag", 0., 0.9, 0.02, 2, ""),
                num!(done_opacity, "Done opacity", 0., 1., 0.05, 2, ""),
            ]))
            .child(row(vec![
                num!(box_size, "Box size", 16., 48., 1., 0, "px"),
                num!(box_radius, "Box radius", 0., 24., 1., 0, "px"),
                num!(font_size, "Font", 12., 28., 1., 0, "px"),
            ]))
            .child(row(vec![
                color!(color, "Label", colors.foreground),
                color!(fill_color, "Fill", colors.accent),
                color!(check_color, "Tick", colors.accent_foreground),
            ]))
            .child(
                Button::new("sc-reset")
                    .label("Reset config")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.config = SpringCheckConfig::default();
                        this.color = "".into();
                        this.fill_color = "#22c55e".into();
                        this.check_color = "#ffffff".into();
                        this.message = "已恢复默认配置".into();
                        cx.notify();
                    })),
            );
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
