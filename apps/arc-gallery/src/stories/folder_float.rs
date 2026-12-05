//! FolderFloat 原生展示页：固定预览框 + 框下配置，不影响启动画面。

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, ColorPicker, FolderFloat, FolderFloatConfig,
    FolderFloatSelection, FolderFloatTrigger, Input, InputState, ScrubInput, Select, SelectOption,
    Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement, Render, SharedString, Styled, TestSupportExt as _, Window, base::StyledExt as _,
    div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DOC: ComponentDoc = ComponentDoc {
    id: "folder-float",
    stage: "P3",
    registry_id: "folder-float",
    name: Bilingual::new("漂浮文件夹 Folder float", "Folder float"),
    description: Bilingual::new(
        "文件夹打开，纸张抬起，标签错开浮出。标签随后交给内置刚体引擎：零重力漂浮、相互碰撞、边界反弹，并支持拖拽投掷。关闭时从真实位置收回，不跳回初始排布。",
        "A projected folder opens, papers rise, and staggered labels float out. The built-in rigid-body engine takes over for zero-gravity drift, collisions, bounded throwing and seamless retraction.",
    ),
    preview_code: r#"FolderFloat::new("feedback")
    .label("Design feedback")
    .sublabel("4 notes")
    .items(["Try a warmer palette", "Tighten the spacing",
        "Logo feels small", "Love the new hero"])
    .config(FolderFloatConfig::default())"#,
    when_to_use: &[Bilingual::new(
        "设计反馈、灵感收集、少量标签的趣味入口。",
        "Design feedback, idea collections and playful entry points for a few labels.",
    )],
    when_not_to_use: &[Bilingual::new(
        "大量文件导航、严肃的多选表单或必须始终可见的关键操作。",
        "Large file browsers, complex selection forms or critical actions that must stay visible.",
    )],
    usage_intro: Bilingual::new(
        "使用内置 arc-physics3d，不依赖 matter-js、React、GSAP 或 WebView。on_select 返回 value 和 index；open 可受控，default_open 仅指定初态。",
        "Uses arc-physics3d, not matter-js, React, GSAP or a WebView. on_select emits value and index; open is controlled while default_open only sets initial state.",
    ),
    usage_code: r#"use arc_ui::{FolderFloat, FolderFloatItem, FolderFloatConfig};
FolderFloat::new("notes")
    .items([FolderFloatItem::new("Warmer palette").value("palette")])
    .on_select(cx.listener(|this, selection, _, cx| {
        this.selected = selection.value.clone();
        cx.notify();
    }))"#,
    api_props: &[
        ApiPropDoc {
            name: "items / label / sublabel",
            ty: "FolderFloatItem[] / SharedString",
            default: "[] / Design feedback / empty",
            description: Bilingual::new(
                "字符串或独立 label/value；最多 48 项，每项最多绘制 120 字。",
                "Strings or separate label/value items; up to 48 items, 120 rendered characters each.",
            ),
        },
        ApiPropDoc {
            name: "open / default_open",
            ty: "bool",
            default: "None / false",
            description: Bilingual::new(
                "受控打开状态 / 首次挂载状态。",
                "Controlled open state / initial mount state.",
            ),
        },
        ApiPropDoc {
            name: "config.trigger / close_on_select",
            ty: "FolderFloatTrigger / bool",
            default: "Hover / true",
            description: Bilingual::new(
                "悬停或点击打开；选择标签后是否收起。",
                "Hover or click trigger; optionally close on selection.",
            ),
        },
        ApiPropDoc {
            name: "config.width / height / radius",
            ty: "f32",
            default: "200 / 148 / 14",
            description: Bilingual::new(
                "文件夹宽高与圆角（px）。",
                "Folder dimensions and corner radius in pixels.",
            ),
        },
        ApiPropDoc {
            name: "config.spread / lift / tilt",
            ty: "f32",
            default: "180 / 26 / 8",
            description: Bilingual::new(
                "排布半宽、上抬距离（px）、倾角（度）；按真实字形宽度换行。",
                "Layout half-width, lift (px) and tilt (degrees); wraps using measured glyph widths.",
            ),
        },
        ApiPropDoc {
            name: "config.flap_angle / rest_angle",
            ty: "f32",
            default: "34 / 16",
            description: Bilingual::new(
                "前盖打开与静止角度；按顶点透视投影。",
                "Open and resting flap angles, projected per vertex.",
            ),
        },
        ApiPropDoc {
            name: "config.open_duration / stagger / bounce",
            ty: "f32",
            default: "0.52 / 0.045 / 0.3",
            description: Bilingual::new(
                "秒；关闭用 60% 时长且反向错开，bounce 控制 arc-motion 弹簧。",
                "Seconds; closing uses 60% duration and reverse stagger; bounce controls the arc-motion spring.",
            ),
        },
        ApiPropDoc {
            name: "config.physics / drift",
            ty: "bool / f32",
            default: "true / 0.5",
            description: Bilingual::new(
                "平面刚体碰撞与漂移强度；减弱动画自动关闭物理。",
                "Planar rigid-body collisions and drift intensity; reduced motion disables physics.",
            ),
        },
        ApiPropDoc {
            name: "config.*_color",
            ty: "Option<Hsla>",
            default: "Arc theme",
            description: Bilingual::new(
                "后板、前盖、纸张、标签、标签文字与标题六种颜色。",
                "Six overrides: folder, front, paper, item, item text and label.",
            ),
        },
        ApiPropDoc {
            name: "on_select / on_open_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "选择回传 value/index；开关只在状态变化时回调。",
                "Selection emits value/index; open changes emit only on transitions.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "聚焦文件夹或已打开的标签。",
                "Focus the folder or an open label.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "打开/关闭或选择聚焦标签。",
                "Toggle the folder or select the focused label.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new("关闭并取消拖动。", "Close and cancel dragging."),
        },
    ],
    accessibility: &[Bilingual::new(
        "触发器和标签复用原生 Button 的焦点与键盘行为；关闭时移除标签交互区域。",
        "Trigger and labels use native Button focus and keyboard behaviour; closed labels have no interactive targets.",
    )],
    motion: &[Bilingual::new(
        "arc-motion 统一时钟和弹簧驱动开合，arc-physics3d 固定 120Hz 子步；减弱动画直接切换终态，禁用漂浮。",
        "Shared arc-motion clock and springs; arc-physics3d uses 120Hz fixed substeps. Reduced motion uses static end states without floating.",
    )],
    responsive: &[Bilingual::new(
        "活动区随换行行数扩展；spread 调小会增加行数。超出固定预览框时在框内滚动。",
        "Activity area grows with wrapped rows; lower spread adds rows. Oversized previews scroll within the fixed frame.",
    )],
    performance: &[Bilingual::new(
        "字形在后台解析，按组件缓存；关闭、减弱动画及静止时停止请求帧。活动漂浮只在预览可见时持续绘制。",
        "Glyphs resolve in the background and cache per component. Closed, reduced-motion and idle states stop requesting frames; active floating only redraws while visible.",
    )],
    ai_notes: &[Bilingual::new(
        "用户指定的 React Bits 扩展，归 P3；不接启动画面。圆角标签碰撞采用可旋转矩形 SAT 近似，非 matter-js 的倒角多边形；3D 前盖与文字真实投影。",
        "User-requested React Bits extension grouped under P3, not used in startup. Rounded pills collide as rotated SAT rectangles, not matter-js chamfered polygons; flap and text use true perspective projection.",
    )],
};

pub struct FolderFloatStory {
    config: FolderFloatConfig,
    label: Entity<InputState>,
    sublabel: Entity<InputState>,
    items: Entity<InputState>,
    selected: SharedString,
    open: bool,
    revision: u64,
    palette: [SharedString; 6],
    custom_colors: bool,
}

impl FolderFloatStory {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut input = |value: &str| {
            let entity = cx.new(|cx| InputState::new(window, cx).default_value(value));
            cx.observe(&entity, |_, _, cx| cx.notify()).detach();
            entity
        };
        Self {
            config: FolderFloatConfig::default(),
            label: input("Design feedback"),
            sublabel: input("4 notes"),
            items: input(
                "Try a warmer palette | Tighten the spacing | Logo feels small | Love the new hero",
            ),
            selected: "—".into(),
            open: false,
            revision: 0,
            palette: [
                "#3F3F46", "#52525B", "#F5F5F5", "#F5F5F5", "#18181B", "#F5F5F5",
            ]
            .map(Into::into),
            custom_colors: false,
        }
    }
}

fn slot(control: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(control).into_any_element()
}

fn row(cells: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_row()
        .gap(Spacing::S3)
        .items_end()
        .children(cells)
        .into_any_element()
}

impl Render for FolderFloatStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let mut config = self.config.clone();
        if self.custom_colors {
            let values: Vec<_> = self
                .palette
                .iter()
                .map(|v| parse_color(v, 0.0).map(|v| rgba_to_hsla(hsv_to_rgb(v))))
                .collect();
            config.folder_color = values[0];
            config.front_color = values[1];
            config.paper_color = values[2];
            config.item_color = values[3];
            config.item_text_color = values[4];
            config.label_color = values[5];
        }
        let items = self
            .items
            .read(cx)
            .value()
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let forced_open = cfg!(debug_assertions)
            && std::env::var("ARC_GALLERY_FOLDER_OPEN").is_ok_and(|v| v == "1");
        let preview = div().w_full().flex().justify_center().items_center().child(
            FolderFloat::new(("folder-float-preview", self.revision))
                .label(self.label.read(cx).value())
                .sublabel(self.sublabel.read(cx).value())
                .items(items.iter().map(|s| s.as_str()))
                .config(config)
                .open(self.open || forced_open)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .on_select(
                    cx.listener(|this, selection: &FolderFloatSelection, _, cx| {
                        this.selected =
                            format!("{} · index {}", selection.value, selection.index).into();
                        cx.notify();
                    }),
                ),
        );
        macro_rules! numeric {
            ($field:ident, $zh:literal, $en:literal, $min:expr, $max:expr, $step:expr, $precision:expr, $unit:literal) => {
                slot(
                    ScrubInput::new(
                        concat!("folder-config-", stringify!($field)),
                        locale.text($zh, $en),
                    )
                    .value(self.config.$field as f64)
                    .min($min)
                    .max($max)
                    .step($step)
                    .precision($precision)
                    .unit($unit)
                    .on_value_change(cx.listener(|this, value: &f64, _, cx| {
                        this.config.$field = *value as f32;
                        cx.notify();
                    })),
                )
            };
        }
        let trigger = Select::new("folder-trigger", locale.text("触发", "Trigger"))
            .options([
                SelectOption::new("hover", locale.text("悬停", "Hover")),
                SelectOption::new("click", locale.text("点击", "Click")),
            ])
            .value(if self.config.trigger == FolderFloatTrigger::Hover {
                "hover"
            } else {
                "click"
            })
            .on_value_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.config.trigger = if value == "click" {
                    FolderFloatTrigger::Click
                } else {
                    FolderFloatTrigger::Hover
                };
                cx.notify();
            }));
        let mut color_rows = Vec::new();
        for chunk in [0..3, 3..6] {
            color_rows.push(row(chunk
                .map(|i| {
                    let names = [
                        ("后板", "Folder"),
                        ("前盖", "Front"),
                        ("纸张", "Paper"),
                        ("标签", "Item"),
                        ("标签文字", "Item text"),
                        ("标题", "Label"),
                    ];
                    slot(
                        ColorPicker::new(("folder-color", i))
                            .label(locale.text(names[i].0, names[i].1))
                            .value(self.palette[i].clone())
                            .on_value_change(cx.listener(
                                move |this, value: &SharedString, _, cx| {
                                    this.palette[i] = value.clone();
                                    this.custom_colors = true;
                                    cx.notify();
                                },
                            )),
                    )
                })
                .collect()));
        }
        let panel = div()
            .id("folder-float-panel")
            .test_support()
            .w_full()
            .min_w_0()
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
                    .text_size(Typography::TEXT_SM)
                    .font_semibold()
                    .text_color(colors.foreground)
                    .child(locale.text("配置", "Customize")),
            )
            .child(row(vec![
                slot(Input::new(
                    "folder-label",
                    locale.text("标题", "Label"),
                    &self.label,
                )),
                slot(Input::new(
                    "folder-sublabel",
                    locale.text("副标题", "Sublabel"),
                    &self.sublabel,
                )),
                slot(trigger),
            ]))
            .child(Input::new(
                "folder-items",
                locale.text("标签（用 | 分隔）", "Items (separate with |)"),
                &self.items,
            ))
            .child(row(vec![
                numeric!(width, "宽度", "Width", 100.0, 480.0, 10.0, 0, "px"),
                numeric!(height, "高度", "Height", 80.0, 320.0, 10.0, 0, "px"),
                numeric!(radius, "圆角", "Radius", 0.0, 40.0, 1.0, 0, "px"),
            ]))
            .child(row(vec![
                numeric!(spread, "散开半宽", "Spread", 90.0, 400.0, 10.0, 0, "px"),
                numeric!(lift, "上抬", "Lift", 0.0, 160.0, 2.0, 0, "px"),
                numeric!(tilt, "倾斜", "Tilt", 0.0, 25.0, 1.0, 0, "°"),
            ]))
            .child(row(vec![
                numeric!(flap_angle, "开盖角度", "Flap angle", 0.0, 75.0, 1.0, 0, "°"),
                numeric!(rest_angle, "静止角度", "Rest angle", 0.0, 60.0, 1.0, 0, "°"),
                numeric!(drift, "漂移强度", "Drift", 0.0, 2.0, 0.1, 1, ""),
            ]))
            .child(row(vec![
                numeric!(
                    open_duration,
                    "打开时长",
                    "Duration",
                    0.1,
                    3.0,
                    0.05,
                    2,
                    "s"
                ),
                numeric!(stagger, "逐项错开", "Stagger", 0.0, 0.4, 0.005, 3, "s"),
                numeric!(bounce, "弹性", "Bounce", 0.0, 0.8, 0.05, 2, ""),
            ]))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(Spacing::S5)
                    .child(
                        Switch::new("folder-physics")
                            .label(locale.text("物理漂浮", "Physics"))
                            .checked(self.config.physics)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.physics = *value;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("folder-close-select")
                            .label(locale.text("选择后关闭", "Close on select"))
                            .checked(self.config.close_on_select)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.config.close_on_select = *value;
                                cx.notify();
                            })),
                    )
                    .child(
                        Switch::new("folder-custom-colors")
                            .label(locale.text("使用参考配色", "Custom palette"))
                            .checked(self.custom_colors)
                            .on_checked_change(cx.listener(|this, value: &bool, _, cx| {
                                this.custom_colors = *value;
                                cx.notify();
                            })),
                    ),
            )
            .children(color_rows);
        let controls = div()
            .flex()
            .flex_wrap()
            .gap(Spacing::S3)
            .items_center()
            .child(
                Button::new("folder-toggle")
                    .label(locale.text("打开 / 关闭", "Open / close"))
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Primary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open = !this.open;
                        cx.notify();
                    })),
            )
            .child(
                Button::new("folder-reset")
                    .label(locale.text("重置", "Reset"))
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.config = FolderFloatConfig::default();
                        this.custom_colors = false;
                        this.open = false;
                        this.selected = "—".into();
                        this.revision += 1;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(format!(
                        "{} {}",
                        locale.text("已选：", "Selected:"),
                        self.selected
                    )),
            );
        ComponentDocPage::new(&DOC, preview)
            .preview_controls(controls)
            .preview_panel(panel)
    }
}
