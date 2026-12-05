//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P1 `elastic-slider`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{ElasticSlider, ElasticSliderMark};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, assets::IconName, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ELASTIC_SLIDER_DOC: ComponentDoc = ComponentDoc {
    id: "elastic-slider",
    stage: "P1",
    registry_id: "elastic-slider",
    name: Bilingual::new("弹性滑块 Elastic slider", "Elastic slider"),
    description: Bilingual::new(
        "拖过两端时可像橡胶一样越界拉伸并弹性回弹的单值滑块，内置 7px 刻度磁吸脉冲与速度摆动数值气泡。",
        "A tactile single-value slider that stretches like rubber past its endpoints, snaps to detent marks with a pulse, and trails a velocity-swaying value bubble.",
    ),
    preview_code: r#"ElasticSlider::new("volume", "音量")
    .value(self.volume)
    .min(0.0)
    .max(100.0)
    .step(1.0)
    .start_icon(IconName::VolumeX)
    .end_icon(IconName::Volume2)
    .format(|v| SharedString::from(format!("{v:.0}%")))
    .marks([
        ElasticSliderMark::labelled(0.0, "0%"),
        ElasticSliderMark::labelled(50.0, "50%"),
        ElasticSliderMark::labelled(100.0, "100%"),
    ])
    .on_value_change(cx.listener(|this, v: &f32, _, cx| {
        this.volume = *v;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "调节音量、亮度、缩放倍率、播放倍速等连续或带关键吸附刻度（如 1.0x）的媒体/参数控制。",
            "Continuous or detent-assisted controls such as volume, brightness, zoom level, or playback speed.",
        ),
        Bilingual::new(
            "希望在拖拽到头时通过柔和的橡胶物理阻力传达边界感，而非生硬卡死。",
            "When tactile rubber-band feedback at min/max bounds enhances direct manipulation.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "需要输入精确数值（如端口号、金额、精确像素）——应使用 Number field 或 Scrub input。",
            "Exact numeric entry such as port numbers or prices — use a Number field or Scrub input.",
        ),
        Bilingual::new(
            "需要同时选择区间上下限——应使用双柄 Range slider。",
            "Selecting a min/max range — use a dual-thumb range slider.",
        ),
    ],
    usage_intro: Bilingual::new(
        "构造函数必须提供 `label` 作为可见标题与无障碍名称；通过 `.marks(...)` 配置磁吸刻度，`.on_value_change` 在拖拽过程实时触发，`.on_value_commit` 在松手或键盘确认后触发。",
        "Pass a required `label` for both visible heading and accessible name. Add `.marks(...)` for magnetic detent ticks; listen to `.on_value_change` live and `.on_value_commit` on release.",
    ),
    usage_code: r#"use arc_ui::{ElasticSlider, ElasticSliderMark};
use gpui_kit::{SharedString, assets::IconName};

ElasticSlider::new("speed", "Playback Speed")
    .default_value(1.0)
    .min(0.25)
    .max(2.0)
    .step(0.25)
    .format(|v| SharedString::from(format!("{v:.2}x")))
    .marks([
        ElasticSliderMark::labelled(0.25, "0.25x"),
        ElasticSliderMark::labelled(1.0, "1.0x"),
        ElasticSliderMark::labelled(2.0, "2.0x"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "ElasticSlider::new(id, label)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID 与标签文本（同时作为 `aria_label`）。",
                "Stable element ID and visible label (also wired as `aria_label`).",
            ),
        },
        ApiPropDoc {
            name: ".value / .default_value",
            ty: "f32",
            default: "min",
            description: Bilingual::new(
                "受控当前值或非受控初始值。",
                "Controlled value or uncontrolled initial value.",
            ),
        },
        ApiPropDoc {
            name: ".min / .max / .step",
            ty: "f32",
            default: "0.0 / 100.0 / 1.0",
            description: Bilingual::new(
                "数值范围与默认步进精度，自动按小数位对齐避免浮点尾差。",
                "Numeric bounds and snapping step with decimal-precision rounding.",
            ),
        },
        ApiPropDoc {
            name: ".large_step(f32)",
            ty: "Option<f32>",
            default: "10 × step",
            description: Bilingual::new(
                "`Shift + 方向键` 与 `PageUp / PageDown` 的大步长增量。",
                "Large increment used by `Shift + Arrow` and `PageUp / PageDown`.",
            ),
        },
        ApiPropDoc {
            name: ".marks(iter)",
            ty: "Vec<ElasticSliderMark>",
            default: "[]",
            description: Bilingual::new(
                "刻度点集合（支持可选标签），距刻度 7px 内自动磁吸并触发脉冲。",
                "Detent ticks (with optional labels) that snap magnetically within 7px and pulse on capture.",
            ),
        },
        ApiPropDoc {
            name: ".format(fn)",
            ty: "Fn(f32) -> SharedString",
            default: "默认数值",
            description: Bilingual::new(
                "自定义右上角数值、气泡文案与读屏 `aria_valuetext` 格式。",
                "Formats the header readout, floating value bubble, and screen-reader value text.",
            ),
        },
        ApiPropDoc {
            name: ".start_icon / .end_icon",
            ty: "Option<IconName>",
            default: "None",
            description: Bilingual::new(
                "轨道两端图标，越界拉伸时会随轨道被弹性向外推开。",
                "Leading and trailing icons that push outward during rubber-band overscroll.",
            ),
        },
        ApiPropDoc {
            name: ".show_value / .disabled",
            ty: "bool",
            default: "true / false",
            description: Bilingual::new(
                "控制是否显示数值读数以及是否禁用交互。",
                "Toggles header value display and disabled interaction state.",
            ),
        },
        ApiPropDoc {
            name: ".on_value_change / .on_value_commit",
            ty: "Fn(&f32, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "实时变化回调与拖拽释放/按键落定后的提交回调。",
                "Live change callback and commit callback fired on pointer release or key commit.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowDown",
            action: Bilingual::new(
                "减少一个 `step`；已达下限时触发向左 `260px/s` 边界撞墙回弹。",
                "Decrements by one `step`; triggers a `260px/s` boundary wall-bump at `min`.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowRight / ArrowUp",
            action: Bilingual::new(
                "增加一个 `step`；已达上限时触发向右 `260px/s` 边界撞墙回弹。",
                "Increments by one `step`; triggers a `260px/s` boundary wall-bump at `max`.",
            ),
        },
        KeyBindingDoc {
            key: "Shift + Arrow / PageUp / PageDown",
            action: Bilingual::new(
                "按 `large_step`（默认 `10 × step`）快速增减。",
                "Steps by `large_step` (defaults to `10 × step`).",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "立即跳转至 `min` 或 `max`。",
                "Jumps immediately to `min` or `max`.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "交互轨道暴露 `Role::Slider`、`Orientation::Horizontal` 与 `aria_min/max/value/step` 数值语义，并在键盘聚焦时绘制清晰焦点环。",
            "Exposes `Role::Slider`, `Orientation::Horizontal`, numeric ARIA min/max/value/step attributes, and a clear keyboard focus ring.",
        ),
        Bilingual::new(
            "纯装饰性的背景轨道、刻度小点与跟随数值气泡不会干扰无障碍树聚焦顺序。",
            "Decorative track layers, tick marks, and the floating bubble stay out of the focus order.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "越界阻力使用 `arc_motion::rubber_band_signed`（上限 `STRETCH = 26px`），轨道按对侧锚点拉伸变细，松手后以弹性弹簧回弹。",
            "Overscroll uses `arc_motion::rubber_band_signed` (`STRETCH = 26px`) with opposite-edge track elongation/thinning and bouncy snap-back.",
        ),
        Bilingual::new(
            "7px 磁吸捕获触发短暂弹簧滑入与刻度点脉冲；数值气泡采用 `stiffness: 420, damping: 30, mass: 0.7` 跟随并按速度微摆，松手后停留 700ms。",
            "7px detents glide into ticks with a tick pulse; the trailing bubble (`420 / 30 / 0.7`) sways with velocity and lingers 700ms after release.",
        ),
        Bilingual::new(
            "减弱动画开启时取消越界拉伸、边界撞墙与气泡摇摆，保留即时数值响应。",
            "Under Reduce Motion, overscroll stretch, wall-bump, and bubble sway are disabled while preserving instant feedback.",
        ),
    ],
    responsive: &[
        Bilingual::new(
            "轨道自适应父容器可用宽度，并在拖拽期间注册窗口级 `window.on_mouse_event` 指针捕获（等效 `setPointerCapture`），拖出轨道边界仍丝滑响应。",
            "Track fills available width and uses window-level `window.on_mouse_event` pointer capture so dragging outside the rail stays smooth.",
        ),
        Bilingual::new(
            "刻度标签按百分比精确锚定轨道位置，适配不同窗口宽度与高 DPI 缩放。",
            "Mark labels anchor proportionally along the rail across window widths and DPI scales.",
        ),
    ],
    performance: &[
        Bilingual::new(
            "轨道、填充、刻度脉冲、拇指与气泡主体集中在单个 `canvas` 绘制阶段完成，拖拽过程零布局抖动。",
            "Track, fill, tick pulses, thumb, and bubble geometry paint in a single canvas pass with zero drag-time layout thrash.",
        ),
        Bilingual::new(
            "气泡停留 700ms 退场完毕且全部弹簧收敛后自动停止刷新帧。",
            "Animation frames halt automatically once the 700ms bubble linger exits and springs settle.",
        ),
    ],
    ai_notes: &[
        Bilingual::new(
            "请勿仅在滑块局部挂 `on_mouse_move` 处理拖拽；本组件已通过窗口级捕获保证越界拉伸和窗外松手不会丢事件。",
            "Do not replace window-level pointer capture with element-local mouse handlers; overscroll depends on tracking pointer motion outside the rail.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/elastic-slider/elastic-slider.tsx`；橡胶阻力公式与键盘/提交行为均已通过单测。",
            "Upstream reference: `Arc源码/arc-library/registry/components/elastic-slider/elastic-slider.tsx`; rubber-band formula and commit lifecycle are unit-tested.",
        ),
    ],
};

pub struct ElasticSliderStory {
    volume: f32,
    speed: f32,
}

impl ElasticSliderStory {
    pub fn new() -> Self {
        Self {
            volume: 65.0,
            speed: 1.0,
        }
    }
}

impl Render for ElasticSliderStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        // 给演示一个明确宽度：不写宽度时滑块的 w_full 会退回内容宽度，
        // 三条控件被挤成一列窄条。
        let preview = div()
            .id("elastic-slider-demo")
            .test_support()
            .w_full()
            .max_w(px(460.0))
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .p(Spacing::S6)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                ElasticSlider::new("story-elastic-volume", locale.text("音量", "Volume"))
                    .value(self.volume)
                    .min(0.0)
                    .max(100.0)
                    .step(1.0)
                    .start_icon(IconName::VolumeX)
                    .end_icon(IconName::Volume2)
                    .format(|v| SharedString::from(format!("{v:.0}%")))
                    .marks([
                        ElasticSliderMark::labelled(0.0, "0%"),
                        ElasticSliderMark::labelled(25.0, "25%"),
                        ElasticSliderMark::labelled(50.0, "50%"),
                        ElasticSliderMark::labelled(75.0, "75%"),
                        ElasticSliderMark::labelled(100.0, "100%"),
                    ])
                    .on_value_change(cx.listener(|this, v: &f32, _, cx| {
                        this.volume = *v;
                        cx.notify();
                    })),
            )
            .child(
                ElasticSlider::new(
                    "story-elastic-speed",
                    locale.text("播放倍速", "Playback Speed"),
                )
                .value(self.speed)
                .min(0.25)
                .max(2.0)
                .step(0.25)
                .format(|v| SharedString::from(format!("{v:.2}x")))
                .marks([
                    ElasticSliderMark::labelled(0.25, "0.25x"),
                    ElasticSliderMark::labelled(1.0, "1.0x"),
                    ElasticSliderMark::labelled(2.0, "2.0x"),
                ])
                .on_value_change(cx.listener(|this, v: &f32, _, cx| {
                    this.speed = *v;
                    cx.notify();
                })),
            )
            .child(
                ElasticSlider::new("story-elastic-disabled", locale.text("禁用态", "Disabled"))
                    .value(40.0)
                    .disabled(true),
            );

        ComponentDocPage::new(&ELASTIC_SLIDER_DOC, preview)
    }
}
