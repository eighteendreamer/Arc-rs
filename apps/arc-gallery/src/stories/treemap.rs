//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story for `Treemap`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, Treemap, TreemapNode};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

static TREEMAP_DOC: ComponentDoc = ComponentDoc {
    id: "treemap",
    stage: "P6",
    registry_id: "treemap",
    name: Bilingual::new("矩形树图 Treemap", "Treemap"),
    description: Bilingual::new(
        "层级 Squarified 矩形树图：支持点击分组下钻缩放、面包屑导航、仿射弹簧形变过渡、可选第二指标 5 阶着色标尺与空间方向键邻近聚焦。",
        "Hierarchical squarified treemap with interactive drill-down zoom, breadcrumb trail, spring-animated affine tile morphing, optional second-measure 5-step color scale, and spatial arrow-key navigation.",
    ),
    preview_code: r#"Treemap::new("bundle", "Bundle footprint by module", root)
    .unit("KB")
    .height(340.0)"#,
    when_to_use: &[
        Bilingual::new(
            "呈现带有树状嵌套结构的资源占比（如磁盘空间、代码包体积、多级预算与资产组合）。",
            "Use for hierarchical part-to-whole breakdowns such as disk usage, bundle footprint, or nested budgets.",
        ),
        Bilingual::new(
            "同时编码面积（体量）与颜色（增速、健康度或利润率等第二指标）时。",
            "Use when encoding both size (area) and a secondary metric (growth rate, margin, or health) via color.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "数据仅有一层扁平分类且不足 6 项时，`DonutChart` 或 `WaffleChart` 阅读成本更低。",
        "Use `DonutChart` or `WaffleChart` for flat single-level compositions with fewer than 6 items.",
    )],
    usage_intro: Bilingual::new(
        "点击任意包含子节点的分组可平滑放大下钻，点击顶部面包屑或按 `Escape` / `Backspace` 返回上级；启用 `.color_label(...)` 后底部会自动渲染 5 阶连续色阶标尺。",
        "Click any branch group to drill in and use breadcrumbs or `Escape`/`Backspace` to step back out; setting `.color_label(...)` renders a 5-step scale legend.",
    ),
    usage_code: r#"Treemap::new("portfolio", "Portfolio allocation", root)
    .unit("M")
    .color_label("YoY change %")
    .height(360.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "data",
            ty: "TreemapNode",
            default: "required",
            description: Bilingual::new(
                "根节点树结构（叶子提供 `value`，分组提供 `children`，可选 `color_value` 第二指标）。",
                "Root hierarchy node (`value` on leaves, `children` on branches, optional `color_value` metric).",
            ),
        },
        ApiPropDoc {
            name: "unit / height",
            ty: "Option<SharedString> / f32",
            default: "None / 340.0",
            description: Bilingual::new(
                "数值单位后缀与画布高度（像素）。",
                "Value unit suffix and chart height in pixels.",
            ),
        },
        ApiPropDoc {
            name: "color_label",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "第二指标着色标尺标题，提供时按节点 `color_value` 启用 5 阶连续着色。",
                "Second-measure color scale title; enables 5-step continuous shading from `color_value`.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown / ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "按矩形中心空间位置移动到最近邻单元格。",
                "Move focus to the spatially nearest tile in that direction.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "下钻进入当前聚焦的分组节点。",
                "Drill down into the focused branch group.",
            ),
        },
        KeyBindingDoc {
            key: "Escape / Backspace",
            action: Bilingual::new(
                "退出一层返回父级或清除聚焦。",
                "Zoom out one level or clear active focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "面包屑路径明确标注当前层级位置，浮窗同时列出节点路径、数值、占当前视图百分比与第二指标读数。",
        "Breadcrumbs announce the current zoom path while tooltips display full values, view share, and secondary metrics.",
    )],
    motion: &[Bilingual::new(
        "下钻与返回时通过仿射坐标系投影计算旧/新矩形边界，由阻尼弹簧无缝缩放形变。",
        "Drill-down and zoom-out compute affine carry bounds so tiles morph seamlessly via damped springs.",
    )],
    responsive: &[Bilingual::new(
        "单元格内名称与数值标签根据当前像素宽高自动降级隐藏，极小格块仅在悬停浮窗中呈现详情。",
        "Tile titles and values progressively hide when rectangles shrink below legibility thresholds, deferring details to the tooltip.",
    )],
    performance: &[Bilingual::new(
        "Bruls-Huizing-van Wijk Squarified 算法线性时间保持接近正方形的长宽比，动画帧开销极低。",
        "Linear-time Squarified layout keeps aspect ratios compact with minimal per-frame animation overhead.",
    )],
    ai_notes: &[Bilingual::new(
        "务必保证树中每个 `TreemapNode::id` 全局唯一，以便下钻形变动画能够准确匹配前后帧的矩形。",
        "Ensure every `TreemapNode::id` is globally unique so drill-down spring morphing can match tiles across frames.",
    )],
};

pub struct TreemapStory {
    color_mode: bool,
}

impl TreemapStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { color_mode: false }
    }
}

fn sample_treemap_root(with_color_metric: bool) -> TreemapNode {
    let leaf = |id: &str, name: &str, val: f64, cv: f64| {
        let n = TreemapNode::leaf(id, name, val);
        if with_color_metric {
            n.with_color(cv)
        } else {
            n
        }
    };

    TreemapNode::branch(
        "root",
        "Workspace Bundle",
        vec![
            TreemapNode::branch(
                "ui",
                "UI Components",
                vec![
                    leaf("ui-charts", "Charts", 168.0, 28.0),
                    leaf("ui-forms", "Form Controls", 124.0, 14.0),
                    leaf("ui-overlays", "Overlays", 86.0, 6.0),
                    leaf("ui-table", "Data Table", 72.0, 22.0),
                ],
            ),
            TreemapNode::branch(
                "runtime",
                "Core Runtime",
                vec![
                    leaf("rt-layout", "Layout Engine", 142.0, -4.0),
                    leaf("rt-motion", "Spring Motion", 64.0, 18.0),
                    leaf("rt-text", "Text Shaping", 98.0, -9.0),
                ],
            ),
            TreemapNode::branch(
                "assets",
                "Design Assets",
                vec![
                    leaf("as-icons", "Icon Set", 92.0, 4.0),
                    leaf("as-fonts", "Fonts", 118.0, -12.0),
                    leaf("as-tokens", "Theme Tokens", 34.0, 9.0),
                ],
            ),
            TreemapNode::branch(
                "tooling",
                "Dev Tooling",
                vec![
                    leaf("tl-gallery", "Gallery Docs", 74.0, 32.0),
                    leaf("tl-tests", "Snapshot Harness", 48.0, 11.0),
                ],
            ),
        ],
    )
}

impl Render for TreemapStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let e_mode = cx.entity().clone();
        let root = sample_treemap_root(self.color_mode);

        let mut chart = Treemap::new(
            "story-treemap-demo",
            root,
            if locale == Locale::ZhCn {
                "构建产物体积层级分布（点击分组下钻）"
            } else {
                "Bundle footprint hierarchy (click group to zoom)"
            },
        )
        .format_value(|v| format!("{v:.0} KB"))
        .height(340.0);

        if self.color_mode {
            chart = chart.color_label(if locale == Locale::ZhCn {
                "季度变化 %"
            } else {
                "QoQ delta %"
            });
        }

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().flex().items_center().gap(Spacing::S2).child(
                    Button::new("story-treemap-color")
                        .label(if self.color_mode {
                            if locale == Locale::ZhCn {
                                "着色模式：第二指标色阶"
                            } else {
                                "Color: Secondary metric"
                            }
                        } else if locale == Locale::ZhCn {
                            "着色模式：分组类别色"
                        } else {
                            "Color: Branch category"
                        })
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_, _, cx| {
                            e_mode.update(cx, |this, cx| {
                                this.color_mode = !this.color_mode;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(chart);

        ComponentDocPage::new(&TREEMAP_DOC, preview).into_any_element()
    }
}
