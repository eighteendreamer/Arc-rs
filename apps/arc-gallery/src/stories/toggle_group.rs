//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `toggle-group`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{ToggleGroup, ToggleGroupItem, ToggleGroupSize, ToggleGroupType};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TOGGLE_GROUP_DOC: ComponentDoc = ComponentDoc {
    id: "toggle-group",
    stage: "P2",
    registry_id: "toggle-group",
    name: Bilingual::new("切换按钮组 Toggle group", "Toggle group"),
    description: Bilingual::new(
        "平铺在表面上的切换按钮行：单选模式下一枚染色填充沿 `spring.morph` 滑行，多选模式下相邻选中项跨过 `2px` 间隙自动融合成连体形状。",
        "Flat row of toggle buttons: single mode glides one tinted fill on `spring.morph`, while multiple mode lets adjacent active items merge seamlessly across the gap.",
    ),
    preview_code: r#"ToggleGroup::new("text-format", "文字样式")
    .kind(ToggleGroupType::Multiple)
    .values(self.styles.clone())
    .items([
        ToggleGroupItem::new("bold", "加粗").icon(IconName::Bold),
        ToggleGroupItem::new("italic", "斜体").icon(IconName::Italic),
        ToggleGroupItem::new("underline", "下划线").icon(IconName::Underline),
    ])
    .on_values_change(cx.listener(|this, vals: &[SharedString], _, cx| {
        this.styles = vals.to_vec();
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "富文本工具栏样式（加粗/斜体/下划线）、对齐方式或紧凑的二态工具切换。",
        "Formatting toolbars (Bold/Italic/Underline), alignment controls, or compact toggles.",
    )],
    when_not_to_use: &[Bilingual::new(
        "视图级页面模式切换（沉降轨道 + 抬升胶囊）——应使用 Segmented control。",
        "View-level mode switchers with a raised pill — use Segmented control.",
    )],
    usage_intro: Bilingual::new(
        "使用 `.kind(ToggleGroupType::Single | Multiple)` 切换单选或多选；`ToggleGroupItem::icon_only(...)` 支持纯图标工具栏按钮。",
        "Choose `ToggleGroupType::Single` or `Multiple`; use `ToggleGroupItem::icon_only(...)` for compact icon toolbars.",
    ),
    usage_code: r#"use arc_ui::{ToggleGroup, ToggleGroupItem, ToggleGroupSize, ToggleGroupType};

ToggleGroup::new("align", "对齐")
    .kind(ToggleGroupType::Single)
    .size(ToggleGroupSize::Sm)
    .default_value("left")
    .items([
        ToggleGroupItem::new("left", "左对齐"),
        ToggleGroupItem::new("center", "居中"),
        ToggleGroupItem::new("right", "右对齐"),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: ".kind(type)",
            ty: "ToggleGroupType",
            default: "Single",
            description: Bilingual::new(
                "`Single`（单选滑行填充）或 `Multiple`（独立多选 + 相邻融合）。",
                "`Single` gliding fill or `Multiple` independent toggles with neighbor joining.",
            ),
        },
        ApiPropDoc {
            name: ".size(size)",
            ty: "ToggleGroupSize",
            default: "Md",
            description: Bilingual::new(
                "`Sm`（28px）或 `Md`（36px）。",
                "`Sm` (28px) or `Md` (36px).",
            ),
        },
        ApiPropDoc {
            name: ".value / .values",
            ty: "SharedString / Vec<SharedString>",
            default: "[]",
            description: Bilingual::new("受控当前激活项列表。", "Controlled active value(s)."),
        },
        ApiPropDoc {
            name: ".on_values_change(fn)",
            ty: "Fn(&[SharedString], &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "激活项集合变化时的回调。",
                "Fired whenever the active selection changes.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Arrow keys / Home / End",
            action: Bilingual::new(
                "单选模式下支持方向键与 Home/End 快速切换并移动高亮。",
                "Cycles selection in Single mode across enabled items.",
            ),
        },
        KeyBindingDoc {
            key: "Space / Enter",
            action: Bilingual::new("切换当前聚焦项的激活状态。", "Toggles the focused item."),
        },
    ],
    accessibility: &[Bilingual::new(
        "每项均使用 `gpui_kit::base::Button` 提供清晰无障碍标签（即使为纯图标模式也要求传入 `label`）。",
        "Each item uses `gpui_kit::base::Button` with a required accessible `label`, including icon-only items.",
    )],
    motion: &[Bilingual::new(
        "单选模式通过 `sample_shared_layout`（`motion.spring.morph`）移动单一填充；多选模式每项各自淡入并在相邻同时激活时无缝连接中间 2px 间隙。",
        "Single mode glides one fill on `spring.morph`; multiple mode fades per-item fills and bridges the 2px gap between adjacent active items.",
    )],
    responsive: &[Bilingual::new(
        "支持 `Sm`（28px）与 `Md`（36px）两种高度以适配紧凑工具栏与表单行。",
        "Offers `Sm` (28px) and `Md` (36px) heights for compact toolbars or form rows.",
    )],
    performance: &[Bilingual::new(
        "按压时仅内部内容微幅下沉，按钮外框尺寸恒定不引起邻居抖动。",
        "Only inner content dips on press while outer boxes stay fixed with zero neighbor jitter.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/toggle-group/toggle-group.tsx`；已单测覆盖单选与多选双模式。",
        "Upstream reference: `Arc源码/arc-library/registry/components/toggle-group/toggle-group.tsx`; both Single and Multiple modes are unit-tested.",
    )],
};

pub struct ToggleGroupStory {
    align: SharedString,
    formats: Vec<SharedString>,
}

impl ToggleGroupStory {
    pub fn new() -> Self {
        Self {
            align: "left".into(),
            formats: vec!["bold".into(), "italic".into()],
        }
    }
}

impl Render for ToggleGroupStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                ToggleGroup::new(
                    "story-tg-single",
                    locale.text(
                        "单选对齐（Single · 滑行填充）",
                        "Single alignment (gliding fill)",
                    ),
                )
                .kind(ToggleGroupType::Single)
                .value(self.align.clone())
                .items([
                    ToggleGroupItem::new("left", locale.text("左对齐", "Left"))
                        .icon(IconName::ArrowLeft),
                    ToggleGroupItem::new("center", locale.text("居中", "Center"))
                        .icon(IconName::Minus),
                    ToggleGroupItem::new("right", locale.text("右对齐", "Right"))
                        .icon(IconName::ArrowRight),
                ])
                .on_values_change(cx.listener(
                    |this, vals: &[SharedString], _, cx| {
                        if let Some(v) = vals.first() {
                            this.align = v.clone();
                            cx.notify();
                        }
                    },
                )),
            )
            .child(
                ToggleGroup::new(
                    "story-tg-multiple",
                    locale.text(
                        "多选样式（Multiple · 相邻选中自动连体）",
                        "Multiple format (adjacent active items merge)",
                    ),
                )
                .kind(ToggleGroupType::Multiple)
                .values(self.formats.clone())
                .items([
                    ToggleGroupItem::new("bold", locale.text("加粗", "Bold")).icon(IconName::Bold),
                    ToggleGroupItem::new("italic", locale.text("斜体", "Italic"))
                        .icon(IconName::Italic),
                    ToggleGroupItem::new("underline", locale.text("下划线", "Underline"))
                        .icon(IconName::Underline),
                    ToggleGroupItem::new("code", locale.text("代码", "Code")).icon(IconName::Code),
                ])
                .on_values_change(cx.listener(
                    |this, vals: &[SharedString], _, cx| {
                        this.formats = vals.to_vec();
                        cx.notify();
                    },
                )),
            )
            .child(
                ToggleGroup::new(
                    "story-tg-sm",
                    locale.text(
                        "紧凑纯图标工具栏（Sm · 28px）",
                        "Compact icon toolbar (Sm · 28px)",
                    ),
                )
                .kind(ToggleGroupType::Single)
                .size(ToggleGroupSize::Sm)
                .default_value("list")
                .items([
                    ToggleGroupItem::icon_only("list", locale.text("列表", "List"), IconName::List),
                    ToggleGroupItem::icon_only(
                        "grid",
                        locale.text("网格", "Grid"),
                        IconName::LayoutGrid,
                    ),
                    ToggleGroupItem::icon_only(
                        "columns",
                        locale.text("看板", "Board"),
                        IconName::Columns3,
                    ),
                ]),
            );

        ComponentDocPage::new(&TOGGLE_GROUP_DOC, preview)
    }
}
