//! AccordionGallery 展示页，参考 React Bits © David Haz (DavidHDev)，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    AccordionGallery, AccordionGalleryConfig, AccordionGalleryEase, AccordionGalleryTrigger,
    ColorPicker, ScrubInput, Select, SelectOption, Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, IntoElement, Orientation, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "accordion-gallery",
    stage: "P6",
    registry_id: "accordion-gallery",
    name: Bilingual::new("手风琴画廊 Accordion gallery", "Accordion gallery"),
    description: Bilingual::new(
        "展开彩色主图，收起相邻灰度面板；同步比例、透视倾斜、图片视差和标题揭示。独立于现有 Accordion。",
        "An image accordion with proportional expansion, perspective tilt, grayscale, parallax and staggered captions. Independent of Accordion.",
    ),
    preview_code: r#"AccordionGallery::new("landscapes")
    .config(AccordionGalleryConfig::default())"#,
    when_to_use: &[Bilingual::new(
        "展示少量摄影、案例或目的地，以单一主图建立焦点。",
        "A small collection of photography, cases or destinations with one visual focus.",
    )],
    when_not_to_use: &[Bilingual::new(
        "不用于大量图片检索或必须同时阅读所有说明的内容。",
        "Not for large image libraries or content requiring every caption visible.",
    )],
    usage_intro: Bilingual::new(
        "使用 items 传入图片、标签、链接和替代文本；支持 URL、资源路径和预解码 RenderImage。",
        "Pass image sources, labels, links and alt text through items; supports URLs, resources and decoded RenderImage.",
    ),
    usage_code: r#"use arc_ui::{AccordionGallery, AccordionGalleryItem, AccordionGalleryConfig};
AccordionGallery::new("portfolio")
    .items([
        AccordionGalleryItem::new("https://picsum.photos/id/1039/900/1200")
            .label("Falls").alt("Waterfall among green cliffs"),
        AccordionGalleryItem::new("https://picsum.photos/id/1015/900/1200")
            .label("Canyon"),
    ])
    .config(AccordionGalleryConfig { default_index: 0, ..Default::default() })"#,
    api_props: &[
        ApiPropDoc {
            name: "items",
            ty: "Vec<AccordionGalleryItem>",
            default: "5 sample panels",
            description: Bilingual::new(
                "image / label / link / alt；空列表显示空态。",
                "image / label / link / alt; empty lists show an empty state.",
            ),
        },
        ApiPropDoc {
            name: "config.default_index / index / on_index_change",
            ty: "usize / callback",
            default: "2 / None",
            description: Bilingual::new(
                "初始索引及可选受控索引，超界收敛。",
                "Initial index, optional controlled index and change callback; out-of-range indices clamp.",
            ),
        },
        ApiPropDoc {
            name: "config.accent_color / overlay_color / text_color",
            ty: "Option<Hsla>",
            default: "Theme neutral tokens",
            description: Bilingual::new(
                "强调、遮罩、文字；面板可设为参考色 #FFFFFF / #060010 / #FFFFFF。",
                "Accent, overlay and text; reference colors #FFFFFF / #060010 / #FFFFFF available in Customize.",
            ),
        },
        ApiPropDoc {
            name: "config.grayscale / show_labels",
            ty: "bool",
            default: "true / true",
            description: Bilingual::new(
                "收起项灰度与标题显隐。",
                "Collapsed grayscale and caption visibility.",
            ),
        },
        ApiPropDoc {
            name: "config.duration / ease / stagger",
            ty: "f32 / AccordionGalleryEase / f32",
            default: "0.6 / Power3Out / 0.06",
            description: Bilingual::new(
                "秒；Power3Out 为 GSAP 对应的四次缓出，标题文字错开。",
                "Seconds; Power3Out matches GSAP quartic ease-out; caption text is staggered.",
            ),
        },
        ApiPropDoc {
            name: "config.parallax / tilt",
            ty: "f32",
            default: "0.5 / 8",
            description: Bilingual::new(
                "图片漂移强度与收起项倾角（度）。",
                "Internal image drift and collapsed tilt in degrees.",
            ),
        },
        ApiPropDoc {
            name: "config.trigger / orientation",
            ty: "enum / Orientation",
            default: "Hover / Horizontal",
            description: Bilingual::new(
                "悬停或点击；横向或竖向。聚焦始终展开。",
                "Hover/click; horizontal/vertical. Focus always expands.",
            ),
        },
        ApiPropDoc {
            name: "config.height / gap / radius / expand_ratio",
            ty: "f32",
            default: "460 / 10 / 16 / 0.52",
            description: Bilingual::new(
                "尺寸 px；展开比例 0.2–0.9；竖向高度为 1.6 倍。",
                "Pixels; ratio 0.2–0.9; vertical height is multiplied by 1.6.",
            ),
        },
        ApiPropDoc {
            name: "on_activate",
            ty: "Fn(&AccordionGalleryActivation, ...)",
            default: "None",
            description: Bilingual::new(
                "已展开项激活回调；未提供时仅 http/https 链接打开浏览器，# 不跳转。",
                "Expanded-item activation; without callback only http/https URLs open externally, # stays local.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new("聚焦并展开面板。", "Focus and expand a panel."),
        },
        KeyBindingDoc {
            key: "Arrows / Home / End",
            action: Bilingual::new(
                "循环切换或跳至首尾。",
                "Cycle panels or jump to first/last.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "展开或激活当前链接。",
                "Expand or activate the current link.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "列表/列表项、图片替代文本、聚焦环；焦点与指针均能触发。",
        "List/list-item semantics, alt labels and focus ring; keyboard and pointer access.",
    )],
    motion: &[Bilingual::new(
        "复用 arc-motion ScalarTween 与 MotionClock，切换中断从当前位置续接；减弱动画立即到位并禁用倾斜。",
        "Shared ScalarTween and MotionClock, interruption-safe retargeting; reduced motion snaps and disables tilt.",
    )],
    responsive: &[Bilingual::new(
        "窄于 520px 自动竖排；固定预览框内滚动，三列配置位于框下方。",
        "Stacks below 520px; internal preview scrolling with three-column settings below.",
    )],
    performance: &[Bilingual::new(
        "源图片由 GPUI 异步缓存；共享 GPU 平面后台渲染并回读 BGRA 帧，静止参数缓存、停止重复提交。此路径不是零拷贝，尚未做 120fps 验收。",
        "GPUI caches source images; a shared GPU plane renders and reads back BGRA frames in the background. Unchanged parameters are cached. This is not zero-copy; 120fps is not validated.",
    )],
    ai_notes: &[Bilingual::new(
        "用户指定的 React Bits 扩展组件；不引入 React/GSAP。图片、灰度和遮罩共用透视抗锯齿圆角；GPU 不可用时回退无倾斜原生圆角图。异步帧可能落后布局，尚需性能与跨平台验收。",
        "User-requested React Bits extension without React/GSAP. Image, grayscale and overlays share one perspective antialiased outline. GPU failure falls back to an untilted native rounded image. Async frames may lag layout; performance and cross-platform validation remain.",
    )],
};

pub struct AccordionGalleryStory {
    items: Vec<arc_ui::AccordionGalleryItem>,
    config: AccordionGalleryConfig,
    palette: [SharedString; 3],
    revision: u64,
    active: usize,
    selected: SharedString,
}
impl AccordionGalleryStory {
    pub fn new() -> Self {
        let images: [(&[u8], &str); 5] = [
            (
                include_bytes!("../../assets/accordion-gallery/canyon.jpg"),
                "Canyon",
            ),
            (
                include_bytes!("../../assets/accordion-gallery/ridgeline.jpg"),
                "Ridgeline",
            ),
            (
                include_bytes!("../../assets/accordion-gallery/falls.jpg"),
                "Falls",
            ),
            (
                include_bytes!("../../assets/accordion-gallery/harbour.jpg"),
                "Harbour",
            ),
            (
                include_bytes!("../../assets/accordion-gallery/skyline.jpg"),
                "Skyline",
            ),
        ];
        Self {
            items: images
                .into_iter()
                .map(|(bytes, label)| {
                    arc_ui::AccordionGalleryItem::new(std::sync::Arc::new(
                        gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Jpeg, bytes.to_vec()),
                    ))
                    .label(label)
                    .alt(label)
                    .link("#")
                })
                .collect(),
            config: Default::default(),
            palette: ["#FFFFFF".into(), "#060010".into(), "#FFFFFF".into()],
            revision: 0,
            active: 2,
            selected: "—".into(),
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
impl Render for AccordionGalleryStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let mut config = self.config.clone();
        let palette: Vec<_> = self
            .palette
            .iter()
            .map(|v| parse_color(v, 0.0).map(|v| rgba_to_hsla(hsv_to_rgb(v))))
            .collect();
        config.accent_color = palette[0];
        config.overlay_color = palette[1];
        config.text_color = palette[2];
        let preview = div().w_full().min_w_0().child(
            AccordionGallery::new(("accordion-gallery-demo", self.revision))
                .items(self.items.clone())
                .config(config)
                .on_index_change(cx.listener(|this, index: &usize, _, cx| {
                    this.active = *index;
                    cx.notify();
                }))
                .on_activate(cx.listener(
                    |this, event: &arc_ui::AccordionGalleryActivation, _, cx| {
                        this.selected = format!("{} · {}", event.index, event.link).into();
                        cx.notify();
                    },
                )),
        );
        macro_rules! numeric {
            ($field:ident,$zh:literal,$en:literal,$lo:expr,$hi:expr,$step:expr,$precision:expr,$unit:literal) => {
                slot(
                    ScrubInput::new(
                        concat!("ag-config-", stringify!($field)),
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
        let color_row = row((0..3)
            .map(|i| {
                let names = [
                    ("强调色", "Accent color"),
                    ("遮罩色", "Overlay color"),
                    ("文字色", "Text color"),
                ];
                slot(
                    ColorPicker::new(("ag-color", i))
                        .label(locale.text(names[i].0, names[i].1))
                        .value(self.palette[i].clone())
                        .on_value_change(cx.listener(move |this, v: &SharedString, _, cx| {
                            this.palette[i] = v.clone();
                            cx.notify();
                        })),
                )
            })
            .collect());
        let index = ScrubInput::new("ag-default-index", locale.text("默认索引", "Default index"))
            .value(self.config.default_index as f64)
            .min(0.0)
            .max(4.0)
            .step(1.0)
            .precision(0)
            .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                this.config.default_index = *v as usize;
                this.active = this.config.default_index;
                this.revision += 1;
                cx.notify();
            }));
        let gray = Switch::new("ag-grayscale")
            .label(locale.text("灰度", "Grayscale"))
            .checked(self.config.grayscale)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.grayscale = *v;
                cx.notify();
            }));
        let labels = Switch::new("ag-labels")
            .label(locale.text("显示标题", "Show labels"))
            .checked(self.config.show_labels)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.show_labels = *v;
                cx.notify();
            }));
        let trigger = Select::new("ag-trigger", locale.text("触发", "Trigger"))
            .options([
                SelectOption::new("hover", "Hover"),
                SelectOption::new("click", "Click"),
            ])
            .value(if self.config.trigger == AccordionGalleryTrigger::Hover {
                "hover"
            } else {
                "click"
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.config.trigger = if v == "click" {
                    AccordionGalleryTrigger::Click
                } else {
                    AccordionGalleryTrigger::Hover
                };
                cx.notify();
            }));
        let ease = Select::new("ag-ease", "Ease")
            .options([
                SelectOption::new("power3", "power3.out"),
                SelectOption::new("power2", "power2.out"),
                SelectOption::new("expo", "expo.out"),
                SelectOption::new("sine", "sine.inOut"),
                SelectOption::new("linear", "none"),
            ])
            .value(match self.config.ease {
                AccordionGalleryEase::Power3Out => "power3",
                AccordionGalleryEase::Power2Out => "power2",
                AccordionGalleryEase::ExpoOut => "expo",
                AccordionGalleryEase::SineInOut => "sine",
                AccordionGalleryEase::Linear => "linear",
                AccordionGalleryEase::CubicBezier(_) => "custom",
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.config.ease = match v.as_ref() {
                    "power2" => AccordionGalleryEase::Power2Out,
                    "expo" => AccordionGalleryEase::ExpoOut,
                    "sine" => AccordionGalleryEase::SineInOut,
                    "linear" => AccordionGalleryEase::Linear,
                    _ => AccordionGalleryEase::Power3Out,
                };
                cx.notify();
            }));
        let orientation = Select::new("ag-orientation", locale.text("方向", "Orientation"))
            .options([
                SelectOption::new("horizontal", "Horizontal"),
                SelectOption::new("vertical", "Vertical"),
            ])
            .value(if self.config.orientation == Orientation::Vertical {
                "vertical"
            } else {
                "horizontal"
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.config.orientation = if v == "vertical" {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                };
                cx.notify();
            }));
        let panel = div()
            .id("accordion-gallery-panel")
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
            .child(color_row)
            .child(row(vec![slot(index), slot(gray), slot(labels)]))
            .child(row(vec![
                slot(trigger),
                slot(ease),
                numeric!(duration, "时长", "Duration", 0.0, 2.0, 0.05, 2, "s"),
            ]))
            .child(row(vec![
                numeric!(parallax, "视差", "Parallax", 0.0, 2.0, 0.1, 1, ""),
                numeric!(tilt, "倾斜", "Tilt", 0.0, 30.0, 1.0, 0, "°"),
                numeric!(stagger, "错开", "Stagger", 0.0, 0.5, 0.01, 2, "s"),
            ]))
            .child(row(vec![
                slot(orientation),
                numeric!(height, "高度", "Height", 160.0, 800.0, 10.0, 0, "px"),
                numeric!(
                    expand_ratio,
                    "展开比例",
                    "Expand ratio",
                    0.2,
                    0.9,
                    0.01,
                    2,
                    ""
                ),
            ]))
            .child(row(vec![
                numeric!(gap, "间距", "Gap", 0.0, 40.0, 1.0, 0, "px"),
                numeric!(radius, "圆角", "Radius", 0.0, 48.0, 1.0, 0, "px"),
                slot(
                    div()
                        .text_color(colors.text_muted)
                        .text_size(Typography::TEXT_XS)
                        .child(format!("Active: {} · Link: {}", self.active, self.selected)),
                ),
            ]));
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
