//! OptionWheel 展示页，参考 React Bits © David Haz (DavidHDev)，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ColorPicker, OptionWheel, OptionWheelConfig, OptionWheelSide, ScrubInput, Select, SelectOption,
    Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "option-wheel",
    stage: "P4",
    registry_id: "option-wheel",
    name: Bilingual::new("选项滚轮 Option wheel", "Option wheel"),
    description: Bilingual::new(
        "沿圆弧滚动选项，中心高亮，远端旋转、渐隐与高斯模糊。支持滚轮、拖拽、点击与键盘。",
        "Curved option selection with center highlight, rotation, fading and Gaussian blur. Wheel, drag, click and keyboard input.",
    ),
    preview_code: r#"OptionWheel::new("genres").config(OptionWheelConfig::default())"#,
    when_to_use: &[Bilingual::new(
        "适合少量音乐分类、展示型导航和有视觉层次的单项选择。",
        "Small genre lists, showcase navigation and visually focused single selection.",
    )],
    when_not_to_use: &[Bilingual::new(
        "大量检索、长文或重要表单优先 Select/Combobox。",
        "Prefer Select/Combobox for search, long content and critical forms.",
    )],
    usage_intro: Bilingual::new(
        "独立原生组件；字号单位 rem，其他尺寸 px；on_change 在目标索引变化时触发，与提供的源码一致。",
        "Independent native component; font size in rem, other dimensions in px. on_change fires on target index changes, matching the supplied source.",
    ),
    usage_code: r#"use arc_ui::{OptionWheel, OptionWheelConfig};
OptionWheel::new("genres")
    .items(["Ambient", "House", "Techno", "Jazz", "Lo-Fi", "Synthwave"])
    .config(OptionWheelConfig { default_selected: 2, ..Default::default() })
    .on_change(|event, _, _| println!("{}: {}", event.index, event.item));"#,
    api_props: &[
        ApiPropDoc {
            name: "items / label",
            ty: "Vec<SharedString> / SharedString",
            default: "12 genres / Option wheel",
            description: Bilingual::new(
                "选项和无障碍名称；空列表显示空态。",
                "Labels and accessible name; empty lists show an empty state.",
            ),
        },
        ApiPropDoc {
            name: "config.default_selected",
            ty: "usize",
            default: "3",
            description: Bilingual::new(
                "挂载时的初始索引，超界收敛；后续修改不重置当前选择。",
                "Initial mount index, clamped to list bounds; later changes do not reset selection.",
            ),
        },
        ApiPropDoc {
            name: "on_change",
            ty: "Fn(&OptionWheelChange, ...)",
            default: "None",
            description: Bilingual::new(
                "回调含 index 和 item；仅目标整数索引变化时触发，不等动画结束。",
                "Receives index and item on integer target changes, not after animation settlement.",
            ),
        },
        ApiPropDoc {
            name: "config.text_color / active_color",
            ty: "Option<Hsla>",
            default: "Theme text_muted / foreground",
            description: Bilingual::new(
                "静态/中心颜色按 sRGB 混合；默认跟随主题，也可通过面板覆盖。",
                "Resting/center colors interpolate in sRGB; defaults follow the theme and can be overridden.",
            ),
        },
        ApiPropDoc {
            name: "config.side / inset",
            ty: "OptionWheelSide / f32",
            default: "Left / 80px",
            description: Bilingual::new(
                "左或右锚定并镜像弯曲，窄容器自动收敛 inset。",
                "Left/right anchoring mirrors curvature; inset is constrained in narrow containers.",
            ),
        },
        ApiPropDoc {
            name: "config.font_size / spacing",
            ty: "f32",
            default: "3rem / 1.4",
            description: Bilingual::new(
                "行距为字号×spacing；宿主 rem_size 生效。",
                "Row spacing is font size × spacing; honors host rem_size.",
            ),
        },
        ApiPropDoc {
            name: "config.curve / tilt",
            ty: "f32",
            default: "1 / 6°",
            description: Bilingual::new(
                "圆弧深度和相邻文字旋转角；tilt=0 为直排，curve=0 只取消横向弧度。",
                "Arc depth and adjacent angle; tilt=0 gives a straight list, curve=0 removes only horizontal displacement.",
            ),
        },
        ApiPropDoc {
            name: "config.blur / fade / min_opacity",
            ty: "f32",
            default: "2px / 0.25 / 0.05",
            description: Bilingual::new(
                "每步模糊和渐隐、最小透明度；原生字形固定高斯近似层级连续混合，上限 32px，不再逐帧生成档位。",
                "Blur/fade per step and opacity floor; fixed native-glyph Gaussian approximation levels blend continuously up to 32px, without per-frame raster generation.",
            ),
        },
        ApiPropDoc {
            name: "config.smoothing",
            ty: "f32",
            default: "200ms",
            description: Bilingual::new(
                "指数平滑 tau；每帧 dt 上限50ms，误差<0.001停帧。",
                "Exponential smoothing tau, dt capped at 50ms; stops below 0.001 error.",
            ),
        },
        ApiPropDoc {
            name: "config.looping / draggable",
            ty: "bool",
            default: "false / true",
            description: Bilingual::new(
                "循环选择、指针拖拽；拖出边界仍可松手归位。",
                "Loop selection and pointer dragging; release outside still snaps.",
            ),
        },
        ApiPropDoc {
            name: "config.sound_url / sound_volume",
            ty: "SharedString / f32",
            default: "empty / 0.5",
            description: Bilingual::new(
                "空值静音，builtin:soft 为合成短音；支持WAV/MP3资源、本地路径及http(s)，4MiB上限、70ms节流，加载失败静默。",
                "Empty mutes; builtin:soft generates a tick. WAV/MP3 assets, local paths or http(s), 4MiB limit, 70ms throttle; failures stay silent.",
            ),
        },
        ApiPropDoc {
            name: "config.height",
            ty: "f32",
            default: "420px",
            description: Bilingual::new(
                "原生显式高度，替代网页的父容器 height:100%。",
                "Explicit native height replaces CSS parent-relative height:100%.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "进入或离开滚轮，显示焦点环。",
                "Enter/leave the wheel with a visible focus ring.",
            ),
        },
        KeyBindingDoc {
            key: "Up / Left · Down / Right",
            action: Bilingual::new("前一个 / 后一个选项。", "Previous / next option."),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "首项 / 末项（原生增强）。",
                "First / last option (native addition).",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "ListBox / ListBoxOption 语义、名称、选中状态与整轮单一 Tab 停靠点。",
        "ListBox/ListBoxOption semantics, names, selected state and a single Tab stop.",
    )],
    motion: &[Bilingual::new(
        "复用 arc-motion ExponentialSmoother 和 MotionClock；减弱动画立即定位。140ms 松轮吸附计时不受慢放影响。",
        "Shared ExponentialSmoother and MotionClock; reduced motion snaps immediately. The 140ms wheel debounce uses real time.",
    )],
    responsive: &[Bilingual::new(
        "预览框内裁剪，配置面板位于框下方，三列单元格使用 flex_1/min_w_0。",
        "Clips inside the preview; settings below use three flex_1/min_w_0 columns.",
    )],
    performance: &[Bilingual::new(
        "原生平台字形直接生成 alpha 蒙版，无 PNG/Base64/SVG 往返。后台一次准备固定模糊层级，绘制仅旋转、着色与连续混合；首备期间保留字形旋转，模糊稍后补齐。拖拽直接跟手，松手后吸附。层级混合为本地近似，非实时 GPU 高斯卷积；原生帧率需单独验收。",
        "Native platform glyphs produce raw alpha masks without PNG/Base64/SVG round-trips. Fixed blur levels prepare off-thread; painting only transforms, tints and blends. Initial native glyphs retain rotation until blur is ready. Drag tracks directly, release snaps. Level blending is a local approximation, not real-time GPU Gaussian convolution; native frame rates require separate validation.",
    )],
    ai_notes: &[Bilingual::new(
        "用户指定的 React Bits 扩展，独立于其他选择器和 MusicPlayer。无 React/WebView；CSS className 由原生容器样式替代。原生截图、像素差和120fps需另行验收。",
        "User-requested React Bits extension, separate from selectors and MusicPlayer. No React/WebView; native wrapper styling replaces className. Native visual diff and 120fps checks remain separate.",
    )],
};

pub struct OptionWheelStory {
    config: OptionWheelConfig,
    palette: [SharedString; 2],
    selected: SharedString,
    index: usize,
    sound: bool,
}
impl OptionWheelStory {
    pub fn new() -> Self {
        Self {
            config: Default::default(),
            palette: ["".into(), "".into()],
            selected: "Jazz".into(),
            index: 3,
            sound: false,
        }
    }
}
fn slot(c: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(c).into_any_element()
}
fn row(c: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .gap(Spacing::S3)
        .items_end()
        .children(c)
        .into_any_element()
}
impl Render for OptionWheelStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let mut config = self.config.clone();
        config.text_color = parse_color(&self.palette[0], 0.0).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        config.active_color =
            parse_color(&self.palette[1], 0.0).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        config.sound_url = if self.sound { "builtin:soft" } else { "" }.into();
        let preview = div().w_full().min_w_0().child(
            OptionWheel::new("option-wheel-demo")
                .config(config)
                .on_change(
                    cx.listener(|this, event: &arc_ui::OptionWheelChange, _, cx| {
                        this.index = event.index;
                        this.selected = event.item.clone();
                        cx.notify();
                    }),
                ),
        );
        macro_rules! numeric {
            ($field:ident,$zh:literal,$en:literal,$lo:expr,$hi:expr,$step:expr,$precision:expr,$unit:literal) => {
                slot(
                    ScrubInput::new(
                        concat!("ow-config-", stringify!($field)),
                        locale.text($zh, $en),
                    )
                    .value(self.config.$field as f64)
                    .min($lo)
                    .max($hi)
                    .step($step)
                    .precision($precision)
                    .unit($unit)
                    .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                        this.config.$field = *v as f32;
                        cx.notify();
                    })),
                )
            };
        }
        let color = |i: usize, label: SharedString, cx: &mut Context<Self>| {
            slot(
                ColorPicker::new(("ow-color", i))
                    .label(label)
                    .value(super::theme_color_value(
                        &self.palette[i],
                        if i == 0 {
                            colors.text_muted
                        } else {
                            colors.foreground
                        },
                    ))
                    .on_value_change(cx.listener(move |this, v: &SharedString, _, cx| {
                        this.palette[i] = v.clone();
                        cx.notify();
                    })),
            )
        };
        let text = color(0, locale.text("文字色", "Text").into(), cx);
        let active = color(1, locale.text("高亮色", "Active").into(), cx);
        let side = Select::new("ow-side", locale.text("锚定侧", "Side"))
            .options([
                SelectOption::new("left", "Left"),
                SelectOption::new("right", "Right"),
            ])
            .value(if self.config.side == OptionWheelSide::Left {
                "left"
            } else {
                "right"
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.config.side = if v == "right" {
                    OptionWheelSide::Right
                } else {
                    OptionWheelSide::Left
                };
                cx.notify();
            }));
        let looping = Switch::new("ow-loop")
            .label(locale.text("循环", "Loop"))
            .checked(self.config.looping)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.looping = *v;
                cx.notify();
            }));
        let draggable = Switch::new("ow-draggable")
            .label(locale.text("可拖动", "Draggable"))
            .checked(self.config.draggable)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.draggable = *v;
                cx.notify();
            }));
        let sound = Switch::new("ow-sound")
            .label(locale.text("音效", "Sound"))
            .checked(self.sound)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.sound = *v;
                cx.notify();
            }));
        let panel = div()
            .id("option-wheel-panel")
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
            .child(row(vec![text, active, slot(side)]))
            .child(row(vec![
                numeric!(font_size, "字号", "Font Size", 0.5, 6.0, 0.1, 1, "rem"),
                numeric!(spacing, "间距", "Spacing", 0.5, 3.0, 0.1, 1, ""),
                numeric!(curve, "弧度", "Curve", 0.0, 3.0, 0.1, 1, ""),
            ]))
            .child(row(vec![
                numeric!(tilt, "倾角", "Tilt", 0.0, 30.0, 1.0, 0, "°"),
                numeric!(blur, "模糊", "Blur", 0.0, 8.0, 0.5, 1, "px"),
                numeric!(fade, "渐隐", "Fade", 0.0, 1.0, 0.05, 2, ""),
            ]))
            .child(row(vec![
                numeric!(smoothing, "平滑", "Smoothing", 1.0, 1000.0, 10.0, 0, "ms"),
                numeric!(inset, "内缩", "Inset", 0.0, 240.0, 1.0, 0, "px"),
                numeric!(sound_volume, "音量", "Sound Volume", 0.0, 1.0, 0.05, 2, ""),
            ]))
            .child(row(vec![slot(looping), slot(draggable), slot(sound)]))
            .child(row(vec![
                numeric!(
                    min_opacity,
                    "最小透明度",
                    "Min Opacity",
                    0.0,
                    1.0,
                    0.01,
                    2,
                    ""
                ),
                numeric!(height, "高度", "Height", 160.0, 800.0, 10.0, 0, "px"),
                slot(
                    div()
                        .text_color(colors.text_muted)
                        .text_size(Typography::TEXT_XS)
                        .child(format!("{} · {}", self.index, self.selected)),
                ),
            ]));
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
