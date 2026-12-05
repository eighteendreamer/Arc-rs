//! React Bits SwipeRow 原生展示，© David Haz，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ColorPicker, ScrubInput, Select, SelectOption, SwipeRow, SwipeRowAction,
    SwipeRowConfig, SwipeRowDirection, Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, assets::IconName, base::StyledExt as _, div, prelude::*, px, svg,
};
const DOC: ComponentDoc = ComponentDoc {
    id: "swipe-row",
    stage: "P5",
    registry_id: "swipe-row",
    name: Bilingual::new("侧滑操作行 Swipe row", "Swipe row"),
    description: Bilingual::new(
        "手机列表式侧滑行，支持操作抽屉、全滑跃迁与提交后折叠；独立于SwipeActions。",
        "Mobile-style swipe row with an action drawer, full-swipe leap and post-commit collapse; independent of SwipeActions.",
    ),
    preview_code: r#"SwipeRow::new("note", "Design review notes")
    .actions([SwipeRowAction::new("delete", "Delete"),
        SwipeRowAction::new("archive", "Archive").dismiss(true)])"#,
    when_to_use: &[Bilingual::new(
        "消息、便签、待办或账单列表的侧滑快捷操作。",
        "Swipe shortcuts in messages, notes, tasks and invoice lists.",
    )],
    when_not_to_use: &[Bilingual::new(
        "不能只靠隐藏手势提供重要操作；该GPUI组件不等同于Android/iOS运行支持。",
        "Do not make essential operations gesture-only; this GPUI component does not add Android/iOS support.",
    )],
    usage_intro: Bilingual::new(
        "首项始终折叠；次项dismiss可选。仅在on_commit里从宿主列表移除，children接收原生元素。",
        "The first action always collapses; secondary dismiss is optional. Remove host items only in on_commit; content is native GPUI.",
    ),
    usage_code: r#"use arc_ui::{SwipeRow, SwipeRowAction, SwipeRowConfig};
SwipeRow::new("note-1", "Design review notes")
    .label("Design review notes")
    .config(SwipeRowConfig { margin_bottom: 8., ..Default::default() })
    .actions([
        SwipeRowAction::new("delete", "Delete"),
        SwipeRowAction::new("archive", "Archive").dismiss(true),
    ])
    .on_action(|action, _, _| println!("pressed {}", action.id))
    .on_commit(|action, _, _| { /* remove the item here */ });"#,
    api_props: &[
        ApiPropDoc {
            name: "children / label",
            ty: "IntoElement / SharedString",
            default: "required / List item",
            description: Bilingual::new(
                "任意原生内容与行的无障碍名称。",
                "Native content and accessible row name.",
            ),
        },
        ApiPropDoc {
            name: "actions",
            ty: "Vec<SwipeRowAction>",
            default: "delete / Delete",
            description: Bilingual::new(
                "从外侧向内排列，id、label、可选icon/color/dismiss/on_select；首项始终折叠。",
                "Outermost first: id, label, optional icon/color/dismiss/on_select; the first always collapses.",
            ),
        },
        ApiPropDoc {
            name: "config.action_color / drawer_color / row_color / text_color",
            ty: "Option<Hsla>",
            default: "theme danger / border_strong / surface_muted / foreground",
            description: Bilingual::new(
                "默认主题色；示例显式使用参考配色；操作文字按背景亮度选黑白。",
                "Theme-aware defaults; demo uses reference colors; action ink follows background brightness.",
            ),
        },
        ApiPropDoc {
            name: "config.height / radius / action_width / margin_bottom",
            ty: "f32 px",
            default: "64 / 16 / 80 / 0",
            description: Bilingual::new(
                "行高、圆角、每项宽度与随行折叠的底边距；行高和操作宽至少44px。",
                "Height, radius, per-action width and collapsing bottom margin; minimum 44px targets.",
            ),
        },
        ApiPropDoc {
            name: "config.direction / snap_bounce / resistance",
            ty: "SwipeRowDirection / f32 / f32",
            default: "Left / 0.2 / 0.55",
            description: Bilingual::new(
                "左右镜像；仅快速松手有回弹；阻力限制到0.05–1。",
                "Mirrored directions; only flick settles bounce; resistance clamps to 0.05–1.",
            ),
        },
        ApiPropDoc {
            name: "config.collapse_ms / commit_at / full_swipe",
            ty: "f32 ms / f32 / bool",
            default: "200 / 0.6 / true",
            description: Bilingual::new(
                "阈值max(比例×行宽,抽屉宽+半项宽)，超出行宽不允许全滑，但点击首项仍折叠。",
                "Threshold max(fraction × width, drawer + half action); oversized drawers disable full swipe, not primary button collapse.",
            ),
        },
        ApiPropDoc {
            name: "config.disabled / close_on_action",
            ty: "bool",
            default: "false / true",
            description: Bilingual::new(
                "禁用时透明度0.55且不可操作；非折叠次项点击后可选择保留展开。",
                "Disabled opacity 0.55 with no input; non-dismiss secondary actions may keep the drawer open.",
            ),
        },
        ApiPropDoc {
            name: "open / default_open / on_open_change",
            ty: "bool / bool / callback",
            default: "uncontrolled / false / None",
            description: Bilingual::new(
                "受控/非受控展开；回调通知宿主同步，外部变化平滑吸附。",
                "Controlled or uncontrolled expansion; host synchronizes callbacks; external changes settle.",
            ),
        },
        ApiPropDoc {
            name: "on_action / on_commit / action.on_select",
            ty: "callback(&SwipeRowAction, Window, App)",
            default: "None",
            description: Bilingual::new(
                "点击先on_action；折叠完成后on_commit、on_select各一次；全滑不触发on_action。",
                "Button presses emit on_action; completion emits on_commit then on_select once; full swipe skips on_action.",
            ),
        },
        ApiPropDoc {
            name: "config.haptic / on_haptic",
            ty: "bool / callback",
            default: "true / None",
            description: Bilingual::new(
                "触屏横向平移跨越阈值时请求宿主反馈，未绑定不振动；组件不直接调用设备。",
                "Touch-pan threshold crossing requests host feedback; no device access by default.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "定位行的操作开关，展开后遍历操作项。",
                "Focus the row toggle and revealed actions.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "切换抽屉或激活已聚焦操作，只执行一次。",
                "Toggle the drawer or activate focused action exactly once.",
            ),
        },
        KeyBindingDoc {
            key: "Left / Right / Escape",
            action: Bilingual::new(
                "按滑动方向打开，反向或Escape关闭。",
                "Open in the swipe direction, reverse/Escape closes.",
            ),
        },
        KeyBindingDoc {
            key: "Delete / Backspace",
            action: Bilingual::new(
                "在开关聚焦、已展开且允许全滑时提交首项。",
                "On the focused toggle, commit primary when open and full-swipe eligible.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "原生Group/Button语义、名称、展开/禁用状态、焦点环；关闭和折叠时操作不参与Tab。状态文本并入行名称，非浏览器aria-live。",
        "Native Group/Button roles, labels, expanded/disabled states, focus rings; hidden actions leave Tab order. Status text is part of the row name, not browser aria-live.",
    )],
    motion: &[Bilingual::new(
        "10px横向意图锁；300ms无回弹吸附，快速甩动400ms；200ms折叠，使用共享duration弹簧与精确CSS贝塞尔。减弱动画关闭跃迁和回弹，保留200ms滑出/折叠。",
        "10px horizontal intent; 300ms no-bounce settle, 400ms flick; 200ms collapse with shared duration springs and CSS bezier. Reduced motion removes leap/bounce, retains short slide/collapse.",
    )],
    responsive: &[Bilingual::new(
        "组件跟随父宽，窄宽不足提交距离时禁止全滑。预览最大360px，配置面板位于固定预览框下方。",
        "Parent-sized row; too-narrow widths disable full swipe. Demo max 360px; settings sit below the fixed preview.",
    )],
    performance: &[Bilingual::new(
        "只在动画或交互时重绘；原生元素分层，无React/WebView/新增运行时；触屏平移走框架合成滚动并有合成触摸回归，但尚未完成像素差、真机触控或120fps验收。",
        "Frames only during animation/input; native layers without React/WebView/new runtime. Touch pans ride GPUI synthesized scrolls and have a synthetic-touch regression; pixel-diff, real-device touch and 120fps stay unverified.",
    )],
    ai_notes: &[Bilingual::new(
        "独立swipe-row，不替换swipe-actions。首项总折叠，关闭full_swipe不禁用点击首项；外部移除应等on_commit。",
        "Independent swipe-row, not a swipe-actions replacement. Primary always collapses even with full_swipe off; remove items in on_commit.",
    )],
};
pub struct SwipeRowStory {
    config: SwipeRowConfig,
    action: SharedString,
    drawer: SharedString,
    surface: SharedString,
    text: SharedString,
    mode: SharedString,
    revision: usize,
    removed: [bool; 3],
    message: SharedString,
}
impl SwipeRowStory {
    pub fn new() -> Self {
        Self {
            config: SwipeRowConfig {
                margin_bottom: 8.,
                ..Default::default()
            },
            action: "#e5484d".into(),
            drawer: "#3f3f46".into(),
            surface: "#27272a".into(),
            text: "#f5f5f5".into(),
            mode: "archive".into(),
            revision: 0,
            removed: [false; 3],
            message: "Swipe left to reveal actions · Full swipe to commit".into(),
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
impl Render for SwipeRowStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let mut c = self.config.clone();
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        c.action_color = parse(&self.action);
        c.drawer_color = parse(&self.drawer);
        c.row_color = parse(&self.surface);
        c.text_color = parse(&self.text);
        let mut list = div().w_full().max_w(px(360.)).min_w_0().flex().flex_col();
        for (i, (title, subtitle, meta, icon)) in [
            (
                "Design review notes",
                "Edited 2 min ago",
                "9:41",
                IconName::File,
            ),
            (
                "Flight to Lisbon",
                "Gate changes to B12",
                "Tue",
                IconName::Send,
            ),
            ("Invoice #1042", "Due in 3 days", "¥1,280", IconName::File),
        ]
        .into_iter()
        .enumerate()
        {
            if self.removed[i] {
                continue;
            }
            let mut actions = vec![SwipeRowAction::new("delete", "Delete").icon(IconName::Trash)];
            if self.mode.as_ref() != "single" {
                actions.push(
                    SwipeRowAction::new("archive", "Archive")
                        .icon(IconName::Archive)
                        .dismiss(self.mode.as_ref() != "keep"),
                );
            }
            if self.mode.as_ref() == "three" {
                actions.push(
                    SwipeRowAction::new("star", "Star")
                        .icon(IconName::Star)
                        .color(arc_tokens::hex(0xd49b24, 1.)),
                );
            }
            let body = div()
                .flex()
                .items_center()
                .gap(px(12.))
                .w_full()
                .min_w_0()
                .child(
                    svg()
                        .path(icon.path())
                        .size(px(20.))
                        .text_color(c.text_color.unwrap_or(colors.foreground).opacity(0.6))
                        .flex_shrink_0(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_medium()
                                .truncate()
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(c.text_color.unwrap_or(colors.foreground).opacity(0.6))
                                .truncate()
                                .child(subtitle),
                        ),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(c.text_color.unwrap_or(colors.foreground).opacity(0.6))
                        .child(meta),
                );
            list = list.child(
                SwipeRow::new(("sr-demo", self.revision * 3 + i), body)
                    .label(title)
                    .config(c.clone())
                    .actions(actions)
                    .on_action(cx.listener(|this, a: &SwipeRowAction, _, cx| {
                        this.message = format!("Pressed: {}", a.id).into();
                        cx.notify();
                    }))
                    .on_commit(cx.listener(move |this, a: &SwipeRowAction, _, cx| {
                        this.removed[i] = true;
                        this.message = format!("Committed: {} · {}", title, a.label).into();
                        cx.notify();
                    })),
            );
        }
        if self.removed.iter().all(|v| *v) {
            list = list.child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .text_color(colors.text_muted)
                    .child("All done · Reset to replay"),
            );
        }
        let preview = div()
            .w_full()
            .flex()
            .justify_center()
            .p(Spacing::S4)
            .child(list);
        macro_rules! num {
            ($f:ident,$label:literal,$lo:expr,$hi:expr,$step:expr,$precision:expr,$unit:literal) => {
                cell(
                    ScrubInput::new(concat!("sr-config-", stringify!($f)), $label)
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
                    ColorPicker::new(concat!("sr-", stringify!($f)))
                        .label($label)
                        .value(self.$f.clone())
                        .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.$f = v.clone();
                            cx.notify();
                        })),
                )
            };
        }
        macro_rules! switch {
            ($f:ident,$label:literal) => {
                cell(
                    Switch::new(concat!("sr-", stringify!($f)))
                        .label($label)
                        .checked(self.config.$f)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.config.$f = *v;
                            cx.notify();
                        })),
                )
            };
        }
        let mode = Select::new("sr-actions", "Drawer")
            .options([
                SelectOption::new("archive", "Delete, Archive"),
                SelectOption::new("keep", "Archive keeps row"),
                SelectOption::new("single", "Delete only"),
                SelectOption::new("three", "Delete, Archive, Star"),
            ])
            .value(self.mode.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.mode = v.clone();
                this.revision += 1;
                this.removed = [false; 3];
                cx.notify();
            }));
        let direction = Select::new("sr-direction", "Swipe")
            .options([
                SelectOption::new("left", "Left"),
                SelectOption::new("right", "Right"),
            ])
            .value(if self.config.direction == SwipeRowDirection::Left {
                "left"
            } else {
                "right"
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.config.direction = if v.as_ref() == "right" {
                    SwipeRowDirection::Right
                } else {
                    SwipeRowDirection::Left
                };
                cx.notify();
            }));
        let panel = div()
            .id("swipe-row-panel")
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
                cell(mode),
                color!(action, "Action"),
                color!(drawer, "Drawer Color"),
            ]))
            .child(row(vec![
                color!(surface, "Row"),
                color!(text, "Text"),
                num!(height, "Height", 44., 120., 1., 0, "px"),
            ]))
            .child(row(vec![
                num!(radius, "Radius", 0., 40., 1., 0, "px"),
                num!(action_width, "Action Width", 44., 120., 1., 0, "px"),
                cell(direction),
            ]))
            .child(row(vec![
                num!(snap_bounce, "Flick Bounce", 0., 0.8, 0.05, 2, ""),
                num!(resistance, "Resistance", 0.05, 1., 0.05, 2, ""),
                num!(collapse_ms, "Collapse", 0., 1000., 25., 0, "ms"),
            ]))
            .child(row(vec![
                num!(commit_at, "Commit At", 0.2, 1., 0.05, 2, ""),
                switch!(full_swipe, "Full Swipe"),
                switch!(disabled, "Disabled"),
            ]))
            .child(row(vec![
                switch!(close_on_action, "Close On Action"),
                switch!(haptic, "Haptic request"),
                num!(margin_bottom, "Row Gap", 0., 24., 1., 0, "px"),
            ]))
            .child(
                Button::new("sr-reset")
                    .label("Reset rows")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.revision += 1;
                        this.removed = [false; 3];
                        this.message = "Rows reset".into();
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
