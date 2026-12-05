//! ReflectiveCard 展示，参考 React Bits © David Haz，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ColorPicker, Input, InputState, ReflectiveCard, ReflectiveCardConfig,
    ReflectiveCardError, ReflectiveCardTheme, ScrubInput, Select, SelectOption, Switch, hsv_to_rgb,
    parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, div, prelude::*,
};
const DOC: ComponentDoc = ComponentDoc {
    id: "reflective-card",
    stage: "P6",
    registry_id: "reflective-card",
    name: Bilingual::new("金属反光卡片 Reflective card", "Reflective card"),
    description: Bilingual::new(
        "原生GPU金属反射、拉丝、光带、倒角与指针眩光，内容和卡面统一透视。",
        "Native GPU brushed metal, softbox reflections, polished bevel and pointer glare, with perspective-projected content.",
    ),
    preview_code: r#"ReflectiveCard::new("identity").config(ReflectiveCardConfig::default())"#,
    when_to_use: &[Bilingual::new(
        "身份展示、会员卡和视觉化个人介绍。",
        "Identity, membership and profile showcases.",
    )],
    when_not_to_use: &[Bilingual::new(
        "大量列表或性能敏感的表格，优先普通Card。",
        "Prefer Card for dense lists or performance-sensitive tables.",
    )],
    usage_intro: Bilingual::new(
        "独立原生组件，不引入React/WebView；默认无媒体、无设备采集。",
        "Independent native component without React/WebView; no media or device capture by default.",
    ),
    usage_code: r#"use arc_ui::{ReflectiveCard, ReflectiveCardConfig, ReflectiveCardTheme};
ReflectiveCard::new("identity")
    .config(ReflectiveCardConfig {
        name: "Alexander Doe".into(),
        role: "Senior Developer".into(),
        theme: ReflectiveCardTheme::Dark,
        ..Default::default()
    })
    .on_error(|event, _, _| eprintln!("{}", event.message));"#,
    api_props: &[
        ApiPropDoc {
            name: "config.name / role / badge / status",
            ty: "SharedString",
            default: "Alexander Doe / Senior Developer / Verified / Active",
            description: Bilingual::new(
                "姓名、身份、认证徽标和状态，空串隐藏对应文字。",
                "Identity, badge and status; empty strings hide text.",
            ),
        },
        ApiPropDoc {
            name: "config.status_color / id_label / id_value",
            ty: "Hsla / SharedString",
            default: "#22C55E / ID number / 8901 2345 6789",
            description: Bilingual::new(
                "状态点与底部编号；状态同时保留文字。",
                "Status dot and footer identifier; status retains a text label.",
            ),
        },
        ApiPropDoc {
            name: "config.theme / tint",
            ty: "ReflectiveCardTheme / Hsla",
            default: "Dark / #FFFFFF",
            description: Bilingual::new(
                "Dark石墨/Light银色；着色在线性空间计算。",
                "Dark graphite or light silver; tint is applied in linear color space.",
            ),
        },
        ApiPropDoc {
            name: "config.metalness / roughness / blur_strength / grayscale",
            ty: "f32",
            default: "1 / 0.3 / 6px / 1",
            description: Bilingual::new(
                "金属度、各向异性拉丝、反射高斯模糊和灰度；范围0–1，模糊0–40px。",
                "Metalness, brushed grain, Gaussian reflection blur and grayscale; 0–1, blur 0–40px.",
            ),
        },
        ApiPropDoc {
            name: "config.warp / warp_scale / shine / bevel / glare",
            ty: "f32",
            default: "0.6 / 1 / 1 / 3px / 0.5",
            description: Bilingual::new(
                "梯度噪声扰动、尺度、软棚高光、倒角及指针眩光。",
                "Gradient-noise distortion, scale, softbox shine, bevel and pointer glare.",
            ),
        },
        ApiPropDoc {
            name: "config.enable_tilt / tilt_strength / intro",
            ty: "bool / f32 / bool",
            default: "true / 12° / true",
            description: Bilingual::new(
                "倾斜弹簧120/16，入场24/9持续1.4s，650ms三次淡入并上移14px。",
                "120/16 tilt spring, 24/9 intro for 1.4s; 650ms cubic fade and 14px lift.",
            ),
        },
        ApiPropDoc {
            name: "config.width / height / radius",
            ty: "f32 (px)",
            default: "320 / 500 / 24",
            description: Bilingual::new(
                "原生数值尺寸，宽度不超过父容器；不解析CSS字符串。",
                "Native numeric sizes, width constrained to parent; CSS strings are not parsed.",
            ),
        },
        ApiPropDoc {
            name: "config.video_src / on_error",
            ty: "SharedString / callback",
            default: "empty / None",
            description: Bilingual::new(
                "可选本地视频，需ffmpeg或ARC_FFMPEG；24fps、192×288后台解码，无音轨、无网络。缺失/失败回退软棚并回调。",
                "Optional local video requires ffmpeg or ARC_FFMPEG; 24fps 192×288 background decode, no audio/network. Errors fall back to studio with callback.",
            ),
        },
        ApiPropDoc {
            name: "config.webcam / on_webcam_error",
            ty: "bool / callback",
            default: "false / None",
            description: Bilingual::new(
                "本库不采集设备；请求时明确报错并回退。宿主可授权后提供reflection_frame，mirrored=true镜像。",
                "No built-in device capture; requests report an error and fall back. Authorized hosts may supply reflection_frame with mirrored=true.",
            ),
        },
        ApiPropDoc {
            name: "reflection_frame / content_svg",
            ty: "ReflectiveCardFrame / SharedString",
            default: "None",
            description: Bilingual::new(
                "RGBA8外部帧与revision；透明SVG替换默认整层内容，随卡面透视。不是任意原生子元素插槽。",
                "RGBA8 external frame with revision; transparent SVG replaces content and follows perspective, not arbitrary native child elements.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "静态Group语义含姓名、身份、状态和编号，不伪装成按钮；配置控件支持键盘。",
        "Static Group exposes identity, status and ID; not a fake button. Settings support keyboard input.",
    )],
    motion: &[Bilingual::new(
        "共享MotionClock、弹簧与指数平滑；减弱动画禁用入场、倾斜及视频播放。",
        "Shared MotionClock, springs and exponential smoothing; reduced motion disables intro, tilt and video playback.",
    )],
    responsive: &[Bilingual::new(
        "固定框内展示，配置面板置于框下方三列，宽度不撑破容器。",
        "Fixed preview with three-column settings below; width stays within the parent.",
    )],
    performance: &[Bilingual::new(
        "后台GPU渲染并回读BGRA，忙时合并中间帧，静止复用；不是零拷贝。反射使用9×9高斯采样，非源码动态降采样/双三次链。",
        "Background GPU rendering and BGRA readback, coalesced frames and idle cache; not zero-copy. 9×9 Gaussian sampling differs from source adaptive downsampling/bicubic pipeline.",
    )],
    ai_notes: &[Bilingual::new(
        "原生改绘认证与指纹图标，未引入Hugeicons依赖；摄像头原生采集未实现。截图、像素差、120fps和跨平台另验。",
        "Badge/fingerprint icons redrawn natively; no Hugeicons dependency. Native camera capture is not implemented. Visual diff, 120fps and cross-platform checks remain separate.",
    )],
};
pub struct ReflectiveCardStory {
    config: ReflectiveCardConfig,
    preset: SharedString,
    reflection: SharedString,
    tint: SharedString,
    fields: Option<[Entity<InputState>; 3]>,
    message: SharedString,
    revision: usize,
}
impl ReflectiveCardStory {
    pub fn new() -> Self {
        Self {
            config: Default::default(),
            preset: "steel".into(),
            reflection: "studio".into(),
            tint: "#FFFFFF".into(),
            fields: None,
            message: "软棚反射 · 摄像头未开启".into(),
            revision: 0,
        }
    }
}
fn slot(e: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(e).into_any_element()
}
fn row(v: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .gap(Spacing::S3)
        .items_end()
        .children(v)
        .into_any_element()
}
impl Render for ReflectiveCardStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.fields.is_none() {
            let values = ["Alexander Doe", "Senior Developer", ""];
            let fields = values.map(|v| cx.new(|cx| InputState::new(window, cx).default_value(v)));
            for field in &fields {
                cx.observe(field, |_, _, cx| cx.notify()).detach();
            }
            self.fields = Some(fields);
        }
        let fields = self.fields.as_ref().unwrap();
        let mut c = self.config.clone();
        c.name = fields[0].read(cx).value();
        c.role = fields[1].read(cx).value();
        c.video_src = if self.reflection == "video" {
            fields[2].read(cx).value()
        } else {
            "".into()
        };
        c.webcam = self.reflection == "webcam";
        c.tint = parse_color(&self.tint, 0.)
            .map(|v| rgba_to_hsla(hsv_to_rgb(v)))
            .unwrap_or(c.tint);
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let preview = div().w_full().flex().justify_center().p(Spacing::S6).child(
            ReflectiveCard::new(("reflective-demo", self.revision))
                .config(c)
                .on_error(cx.listener(|this, e: &ReflectiveCardError, _, cx| {
                    this.message = e.message.clone();
                    cx.notify();
                }))
                .on_webcam_error(cx.listener(|this, e: &ReflectiveCardError, _, cx| {
                    this.message = e.message.clone();
                    cx.notify();
                })),
        );
        macro_rules! num {
            ($f:ident,$zh:literal,$en:literal,$lo:expr,$hi:expr,$step:expr,$precision:expr,$unit:literal) => {
                slot(
                    ScrubInput::new(concat!("rc-config-", stringify!($f)), locale.text($zh, $en))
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
        let preset = Select::new("rc-preset", "Preset")
            .options([
                SelectOption::new("steel", "Steel"),
                SelectOption::new("silver", "Silver"),
                SelectOption::new("gold", "Gold"),
            ])
            .value(self.preset.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.preset = v.clone();
                this.config.theme = if v == "silver" {
                    ReflectiveCardTheme::Light
                } else {
                    ReflectiveCardTheme::Dark
                };
                this.tint = if v == "gold" { "#E8C578" } else { "#FFFFFF" }.into();
                cx.notify();
            }));
        let reflection = Select::new("rc-reflection", "Reflection")
            .options([
                SelectOption::new("studio", "Studio"),
                SelectOption::new("video", "Video (local)"),
                SelectOption::new("webcam", "Webcam (host required)"),
            ])
            .value(self.reflection.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.reflection = v.clone();
                this.message = match v.as_ref() {
                    "video" => "本地视频需要可用解码程序；无有效视频时回退软棚",
                    "webcam" => "摄像头采集未接入，不会请求设备权限",
                    _ => "软棚反射 · 摄像头未开启",
                }
                .into();
                cx.notify();
            }));
        let tint = ColorPicker::new("rc-tint")
            .label("Tint")
            .value(self.tint.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.tint = v.clone();
                cx.notify();
            }));
        let tilt = Switch::new("rc-tilt")
            .label("Tilt")
            .checked(self.config.enable_tilt)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.enable_tilt = *v;
                cx.notify();
            }));
        let intro = Switch::new("rc-intro")
            .label("Intro")
            .checked(self.config.intro)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.intro = *v;
                this.revision += 1;
                cx.notify();
            }));
        let panel = div()
            .id("reflective-card-panel")
            .test_support()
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
            .child(row(vec![slot(preset), slot(reflection), slot(tint)]))
            .child(row(vec![
                slot(Input::new("rc-name", "Name", &fields[0])),
                slot(Input::new("rc-role", "Role", &fields[1])),
                num!(metalness, "金属度", "Metalness", 0., 1., 0.05, 2, ""),
            ]))
            .child(row(vec![
                num!(roughness, "粗糙度", "Roughness", 0., 1., 0.05, 2, ""),
                num!(blur_strength, "模糊", "Blur", 0., 40., 0.5, 1, "px"),
                num!(grayscale, "灰度", "Grayscale", 0., 1., 0.05, 2, ""),
            ]))
            .child(row(vec![
                num!(shine, "高光", "Shine", 0., 3., 0.1, 1, ""),
                num!(glare, "眩光", "Glare", 0., 1., 0.05, 2, ""),
                num!(warp, "扰动", "Warp", 0., 2., 0.1, 1, ""),
            ]))
            .child(row(vec![
                num!(warp_scale, "扰动尺度", "Warp Scale", 0.2, 4., 0.1, 1, ""),
                num!(bevel, "倒角", "Bevel", 0., 16., 0.5, 1, "px"),
                num!(
                    tilt_strength,
                    "倾斜强度",
                    "Tilt Strength",
                    0.,
                    30.,
                    1.,
                    0,
                    "°"
                ),
            ]))
            .child(row(vec![
                num!(radius, "圆角", "Radius", 0., 80., 1., 0, "px"),
                slot(tilt),
                slot(intro),
            ]))
            .child(row(vec![
                num!(width, "宽度", "Width", 120., 800., 10., 0, "px"),
                num!(height, "高度", "Height", 160., 1000., 10., 0, "px"),
                slot(
                    Button::new("rc-replay")
                        .label("Replay intro")
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.revision += 1;
                            cx.notify();
                        })),
                ),
            ]))
            .child(Input::new(
                "rc-video-path",
                "Local video path (optional)",
                &fields[2],
            ))
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
