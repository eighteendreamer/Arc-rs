//! React Bits BranchedMenu 原生展示，© David Haz，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    BranchedMenu, BranchedMenuConfig, BranchedMenuItem, Button, ColorPicker, ScrubInput, Select,
    SelectOption, Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, div, prelude::*,
};
const DOC: ComponentDoc = ComponentDoc {
    id: "branched-menu",
    stage: "P6",
    registry_id: "branched-menu",
    name: Bilingual::new("分支菜单 Branched menu", "Branched menu"),
    description: Bilingual::new(
        "双层折叠导航、圆弧分支、选中路径绘制及滑动标记；独立于TreeView。",
        "Two-level disclosure navigation with curved branches, drawn active paths and a gliding rail marker.",
    ),
    preview_code: r#"BranchedMenu::new("nav").default_open([0]).default_active("quick")"#,
    when_to_use: &[Bilingual::new(
        "分组文档导航、设置菜单与轻量模块入口。",
        "Grouped documentation navigation and lightweight settings menus.",
    )],
    when_not_to_use: &[Bilingual::new(
        "递归目录使用TreeView；不是浮层菜单或完整路由器。",
        "Use TreeView for recursive trees; not a popup menu or router.",
    )],
    usage_intro: Bilingual::new(
        "独立原生GPUI组件，不引入React或Hugeicons运行时，图标使用宿主原生资源。",
        "Native GPUI component without React/Hugeicons runtime; icons use host assets.",
    ),
    usage_code: r#"use arc_ui::{BranchedMenu, BranchedMenuItem};
BranchedMenu::new("docs")
    .items([
        BranchedMenuItem::section("Getting started", [
            BranchedMenuItem::leaf("install", "Installation"),
            BranchedMenuItem::leaf("quick", "Quick start"),
        ]),
        BranchedMenuItem::leaf("about", "About"),
    ])
    .default_open([0])
    .default_active("quick")
    .on_select(|event, _, _| println!("{}", event.value));"#,
    api_props: &[
        ApiPropDoc {
            name: "items",
            ty: "Vec<BranchedMenuItem>",
            default: "2 sections / 8 options",
            description: Bilingual::new(
                "section(label, children)或leaf(value, label)，可选IconName；只支持双层。",
                "Section or leaf constructors with optional IconName; exactly two levels.",
            ),
        },
        ApiPropDoc {
            name: "default_open / default_active",
            ty: "indices / SharedString",
            default: "[0] / first open child",
            description: Bilingual::new(
                "多个分组独立展开；空数组表示全闭，初始值只在挂载时使用。",
                "Independent sections; empty indices close all. Initial values apply on mount only.",
            ),
        },
        ApiPropDoc {
            name: "open / active",
            ty: "indices / SharedString",
            default: "uncontrolled",
            description: Bilingual::new(
                "可选受控状态，不改变on_toggle/on_select事件语义。",
                "Optional controlled state retaining toggle/select callbacks.",
            ),
        },
        ApiPropDoc {
            name: "on_select / on_toggle",
            ty: "callback",
            default: "None",
            description: Bilingual::new(
                "选择返回value与条目；展开返回index与open，重复点击叶子仍通知。",
                "Selection returns value/item; toggle returns index/open; reselects still notify.",
            ),
        },
        ApiPropDoc {
            name: "config.color / accent_color / line_color",
            ty: "Option<Hsla>",
            default: "theme foreground / foreground / border_strong",
            description: Bilingual::new(
                "库默认跟随主题；画廊可显式指定参考色。线条使用实色避免交点加深。",
                "Theme-aware ink, accent and solid branch colors.",
            ),
        },
        ApiPropDoc {
            name: "config.width / row_height / indent / trunk",
            ty: "f32 px",
            default: "240 / 36 / 40 / 14",
            description: Bilingual::new(
                "按文字宽度收缩，受父容器和最大宽度限制；分支末端indent−8。",
                "Content-sized width constrained to parent/max; branches end at indent minus 8.",
            ),
        },
        ApiPropDoc {
            name: "config.radius / line_width / font_size",
            ty: "f32 px",
            default: "10 / 1.5 / 14",
            description: Bilingual::new(
                "分支四分之一圆弧，半径受行高和水平空间限制；标题字号+1。",
                "Quarter-circle branches constrained to row/indent space; headers add 1px.",
            ),
        },
        ApiPropDoc {
            name: "config.draw_duration / fold_duration",
            ty: "f32 ms",
            default: "400 / 300",
            description: Bilingual::new(
                "共享ScalarTween与精确CSS曲线(0.23,1,0.32,1)，支持中途反向。",
                "Shared ScalarTween with exact CSS cubic-bezier(0.23,1,0.32,1); interruptible.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab / Shift+Tab / Enter / Space",
        action: Bilingual::new(
            "遍历标题和展开子项；原生点击激活，不添加树控件方向键。",
            "Traverse headers and open children; native activation, no tree arrow keys.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "Navigation和Button语义、展开与选择状态及焦点环；闭合子项不可交互、不参与Tab。",
        "Navigation/buttons with expansion, selection and focus rings; folded children are inert and excluded from Tab.",
    )],
    motion: &[Bilingual::new(
        "400ms绘线、300ms折叠、220ms标记移动、150ms标记渐隐；减弱动画跳过位移/折叠/绘线。",
        "400ms path, 300ms fold, 220ms marker glide, 150ms marker fade; reduced motion skips movement/drawing.",
    )],
    responsive: &[Bilingual::new(
        "预览固定容器内展示，超高框内滚动；三列配置面板在框下方。",
        "Fixed preview with internal overflow and a three-column settings panel below.",
    )],
    performance: &[Bilingual::new(
        "仅动效运行时请求帧，路径复用共享弧长裁切；圆弧24段，未完成像素差和120fps验收。",
        "Frames requested only while animating; shared arc-length slicing, 24-segment arcs; pixel-diff/120fps unverified.",
    )],
    ai_notes: &[Bilingual::new(
        "不替换TreeView、Accordion或侧栏外壳；不内置页面导航，交由on_select宿主处理。",
        "Does not replace TreeView, Accordion or the sidebar shell; host handles routing via on_select.",
    )],
};
pub struct BranchedMenuStory {
    config: BranchedMenuConfig,
    ink: SharedString,
    accent: SharedString,
    line: SharedString,
    mode: SharedString,
    icons: bool,
    leaf: bool,
    revision: usize,
    message: SharedString,
}
impl BranchedMenuStory {
    pub fn new() -> Self {
        Self {
            config: Default::default(),
            ink: "#F5F5F5".into(),
            accent: "#F5F5F5".into(),
            line: "#3F3F46".into(),
            mode: "first".into(),
            icons: true,
            leaf: false,
            revision: 0,
            message: "Quick start".into(),
        }
    }
}
fn cell(e: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(e).into_any_element()
}
fn row(v: Vec<AnyElement>) -> AnyElement {
    div()
        .w_full()
        .flex()
        .items_end()
        .gap(Spacing::S3)
        .children(v)
        .into_any_element()
}
impl Render for BranchedMenuStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let mut c = self.config.clone();
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        c.color = parse(&self.ink);
        c.accent_color = parse(&self.accent);
        c.line_color = parse(&self.line);
        let mut items = arc_ui::data::branched_menu::default_items();
        if self.icons {
            use gpui_kit::assets::IconName;
            let icons = [
                IconName::Download,
                IconName::ArrowRight,
                IconName::Settings,
                IconName::Sun,
                IconName::Square,
                IconName::File,
                IconName::Folder,
                IconName::Bell,
            ];
            for (k, item) in items
                .iter_mut()
                .flat_map(|s| s.children.iter_mut().flatten())
                .enumerate()
            {
                item.icon = Some(icons[k]);
            }
        }
        if self.leaf {
            items.push(BranchedMenuItem::leaf("about", "About this project"));
        }
        let open = match self.mode.as_ref() {
            "all" => vec![0, 1],
            "none" => vec![],
            _ => vec![0],
        };
        let preview = div().w_full().flex().justify_center().p(Spacing::S6).child(
            div()
                .p(Spacing::S6)
                .rounded(Radii::CONTROL)
                .bg(arc_tokens::hex(0x09090b, 1.))
                .child(
                    BranchedMenu::new(("branched-demo", self.revision))
                        .items(items)
                        .config(c)
                        .default_open(open)
                        .default_active("quick")
                        .on_select(
                            cx.listener(|this, e: &arc_ui::BranchedMenuSelection, _, cx| {
                                this.message = format!("Selected: {}", e.value).into();
                                cx.notify();
                            }),
                        )
                        .on_toggle(cx.listener(|this, e: &arc_ui::BranchedMenuToggle, _, cx| {
                            this.message = format!(
                                "Section {}: {}",
                                e.index,
                                if e.open { "open" } else { "closed" }
                            )
                            .into();
                            cx.notify();
                        })),
                ),
        );
        macro_rules! num {
            ($f:ident,$label:literal,$lo:expr,$hi:expr,$step:expr,$precision:expr,$unit:literal) => {
                cell(
                    ScrubInput::new(concat!("bm-config-", stringify!($f)), $label)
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
            ($f:ident,$label:literal) => {
                cell(
                    ColorPicker::new(concat!("bm-", stringify!($f)))
                        .label($label)
                        .value(self.$f.clone())
                        .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.$f = v.clone();
                            cx.notify();
                        })),
                )
            };
        }
        let mode = Select::new("bm-open", "Default Open")
            .options([
                SelectOption::new("first", "First"),
                SelectOption::new("all", "All"),
                SelectOption::new("none", "None"),
            ])
            .value(self.mode.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.mode = v.clone();
                this.revision += 1;
                cx.notify();
            }));
        let icons = Switch::new("bm-icons")
            .label(locale.text("显示图标", "Icons"))
            .checked(self.icons)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.icons = *v;
                cx.notify();
            }));
        let leaf = Switch::new("bm-leaf")
            .label(locale.text("顶层叶子", "Top-level leaf"))
            .checked(self.leaf)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.leaf = *v;
                cx.notify();
            }));
        let panel = div()
            .id("branched-menu-panel")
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
            .child(row(vec![
                color!(ink, "Color"),
                color!(accent, "Accent Color"),
                color!(line, "Line Color"),
            ]))
            .child(row(vec![
                num!(width, "Width", 80., 480., 5., 0, "px"),
                num!(row_height, "Row Height", 20., 64., 1., 0, "px"),
                num!(font_size, "Font Size", 10., 28., 1., 0, "px"),
            ]))
            .child(row(vec![
                num!(indent, "Indent", 24., 100., 1., 0, "px"),
                num!(trunk, "Trunk", 0., 60., 1., 0, "px"),
                num!(radius, "Radius", 0., 30., 1., 0, "px"),
            ]))
            .child(row(vec![
                num!(line_width, "Line Width", 0.5, 5., 0.25, 2, "px"),
                num!(draw_duration, "Draw Duration", 0., 1500., 25., 0, "ms"),
                num!(fold_duration, "Fold Duration", 0., 1000., 25., 0, "ms"),
            ]))
            .child(row(vec![cell(mode), cell(icons), cell(leaf)]))
            .child(
                Button::new("bm-reset")
                    .label("Replay / reset")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.revision += 1;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
