//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P1 `tabs`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{TabItem, Tabs};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TABS_DOC: ComponentDoc = ComponentDoc {
    id: "tabs",
    stage: "P1",
    registry_id: "tabs",
    name: Bilingual::new("标签页 Tabs", "Tabs"),
    description: Bilingual::new(
        "作用域 FLIP 共享布局高亮胶囊（spring.morph）、方向性面板切换、容器高度平滑变形与溢出滚动边缘渐隐。",
        "Tabbed interface with a scoped FLIP selection pill, directional panel motion, smooth height morphing, and overflow scroll fades.",
    ),
    preview_code: r#"Tabs::new("settings-tabs")
    .value(self.active.clone())
    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
        this.active = next.clone();
        cx.notify();
    }))
    .tab(TabItem::new("overview", "概览").content(|_, _| div().child("概览内容")))
    .tab(TabItem::new("settings", "设置").content(|_, _| div().child("设置内容")))
    .tab(TabItem::new("archived", "已归档").disabled(true))"#,
    when_to_use: &[
        Bilingual::new(
            "在同一视图上下文下切换同级分组内容（如概览 / 日志 / 设置），且用户无需同时对比多个面板。",
            "Switching between peer views within the same context (e.g. Overview / Activity / Settings) where only one panel is needed at a time.",
        ),
        Bilingual::new(
            "标签数量可能超过容器宽度，需要左右滚动箭头与 35px 渐变渐隐遮罩优雅收纳时。",
            "When horizontal tab strips may overflow narrow containers and benefit from scroll arrows plus edge fade masks.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "用于页面路由跳转或全局导航——应使用侧边栏导航或顶部导航栏。",
            "Top-level application routing or cross-page navigation — use a navigation bar or sidebar.",
        ),
        Bilingual::new(
            "仅为表单或过滤栏提供紧凑二选一/三选一开关——应使用 Segmented control。",
            "Compact value selectors inside forms or toolbars without panels — use a Segmented control.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `TabItem::new(value, label).content(...)` 声明标签与面板；若需演示或启用横向溢出滚动，传入 `.max_width(px(320.0))` 即可自动激活左右滚动按钮与 35px 渐隐遮罩。",
        "Declare triggers and panels via `TabItem::new(value, label).content(...)`. Pass `.max_width(...)` or constrain the parent to activate horizontal overflow scroll controls and 35px edge fades automatically.",
    ),
    usage_code: r#"use arc_ui::{TabItem, Tabs};
use gpui_kit::{div, px};

Tabs::new("schedule-tabs")
    .default_value("mon")
    .max_width(px(320.0))
    .tabs([
        TabItem::new("mon", "周一").content(|_, _| div().child("周一排期")),
        TabItem::new("tue", "周二").content(|_, _| div().child("周二排期")),
        TabItem::new("wed", "周三").content(|_, _| div().child("周三排期")),
        TabItem::new("thu", "周四").content(|_, _| div().child("周四排期")),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "Tabs::new(id)",
            ty: "impl Into<ElementId>",
            default: "必填",
            description: Bilingual::new(
                "实例唯一 ID，自动隔离 FLIP `layoutId` 作用域，避免同页多个 Tabs 串扰。",
                "Unique instance ID that scopes the FLIP `layoutId` highlight so multiple Tabs on one page never collide.",
            ),
        },
        ApiPropDoc {
            name: ".value(val)",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "受控激活标签值；省略时使用内部非受控状态。",
                "Controlled active tab value; omit for uncontrolled state.",
            ),
        },
        ApiPropDoc {
            name: ".default_value(val)",
            ty: "Option<SharedString>",
            default: "首个可用项",
            description: Bilingual::new(
                "非受控模式下初始选中的标签值。",
                "Initial active tab value in uncontrolled mode.",
            ),
        },
        ApiPropDoc {
            name: ".tab / .tabs",
            ty: "TabItem / IntoIterator",
            default: "[]",
            description: Bilingual::new(
                "添加单个或批量标签项（含 `value`、`label`、`disabled` 与可选 `.content(...)` 面板构建器）。",
                "Appends one or more `TabItem` entries with `value`, `label`, `disabled`, and optional `.content(...)` builder.",
            ),
        },
        ApiPropDoc {
            name: ".force_mount(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "为 `true` 时保留所有面板在布局树中并仅隐藏非激活面板（对齐 Radix `forceMount`）。",
                "Keeps all panels mounted in the tree and hides inactive ones (matches Radix `forceMount`).",
            ),
        },
        ApiPropDoc {
            name: ".max_width(Pixels)",
            ty: "Option<Pixels>",
            default: "None",
            description: Bilingual::new(
                "限制标签栏最大宽度；当内容超出时自动开启左右滚动按钮、边缘渐隐与自动显露。",
                "Constrains tab strip width; automatically enables overflow scroll buttons, edge fades, and auto-reveal.",
            ),
        },
        ApiPropDoc {
            name: ".on_value_change(fn)",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "标签切换回调，直接兼容 `cx.listener(...)`。",
                "Invoked whenever the active tab changes; directly compatible with `cx.listener(...)`.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在可用标签间循环移动焦点（自动跳过 disabled 标签）。",
                "Moves roving focus between enabled tabs, automatically skipping disabled items.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "快速跳至第一个或最后一个可用标签。",
                "Jumps focus directly to the first or last enabled tab.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "激活当前聚焦标签，并自动将其平滑滚动至视口可见区。",
                "Activates the focused tab and smoothly scrolls it into view if overflowing.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "底层复用 `gpui_kit::base::Tabs` + `BaseTab`，完整提供 `Role::TabList`、`Role::Tab`、`aria_selected` 与 `set_position(index, total)`。",
            "Built on `gpui_kit::base::Tabs` + `BaseTab`, exposing `Role::TabList`, `Role::Tab`, `aria_selected`, and `set_position`.",
        ),
        Bilingual::new(
            "左右溢出滚动按钮均带有中英本地化 `aria_label`（「向左/向右滚动标签页」）。",
            "Overflow scroll buttons expose localized `aria_label`s (`Scroll tabs left` / `Scroll tabs right`).",
        ),
        Bilingual::new(
            "禁用标签保留视觉可见但拒绝点击且自动被键盘漫游焦点跳过。",
            "Disabled tabs stay legible while ignoring clicks and being skipped by roving keyboard focus.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "选中高亮胶囊在列表局部坐标系下通过 `sample_shared_layout` + `motion.spring.morph`（0.42s, bounce 0）插值位置、尺寸与圆角。",
            "Selection pill interpolates position, size, and corner radius in list-local coordinates via `motion.spring.morph` (0.42s, bounce 0).",
        ),
        Bilingual::new(
            "面板入场按切换方向做 `±8px → 0px` 弹簧位移（`motion.spring.smooth`）叠加透明度淡入（`duration.standard` + `ease.enter`）。",
            "Incoming panel slides `±8px → 0px` (`motion.spring.smooth`) along the tab direction while fading in (`duration.standard` + `ease.enter`).",
        ),
        Bilingual::new(
            "相邻面板高度变化时通过 `arc_transition` 平滑过渡容器高度，防止下方内容生硬跳动。",
            "Container height morphs smoothly across panels of different heights so content below glides instead of jumping.",
        ),
        Bilingual::new(
            "减弱动画开启时，高亮胶囊瞬间落位，面板改为原地 120ms 轻淡入（无位移）。",
            "Under Reduce Motion, the selection pill snaps immediately and panels crossfade in place over 120ms (`x = 0`).",
        ),
    ],
    responsive: &[
        Bilingual::new(
            "容器变窄触发溢出时，自动基于各标签真实实测宽度启用 33px 左右滚动箭头、35px 线性渐变渐隐与横向滚轮 / `Shift + 滚轮` 滚动。",
            "On narrow containers, true intrinsic tab width measurement activates 33px scroll buttons, 35px edge-fade masks, and horizontal / Shift+wheel scrolling.",
        ),
        Bilingual::new(
            "选中边缘半露标签时自动执行 `reveal` 平滑滚动并预留 36px 按钮避让间距，保证激活项完整可见。",
            "Selecting a partially clipped edge tab automatically reveals it with 36px clearance from the scroll buttons.",
        ),
    ],
    performance: &[
        Bilingual::new(
            "高亮胶囊与边缘渐隐均直接以 GPUI `paint_quad` / `paint_drop_shadows` 在单次 Canvas 回调绘制，避免多余子树重建。",
            "Highlight pill and edge-fade gradients render directly via GPUI `paint_quad` / `paint_drop_shadows` in a single canvas pass.",
        ),
        Bilingual::new(
            "列表局部坐标系 FLIP 使横向滚动时高亮胶囊 1:1 跟随标签，不重复触发弹簧求解。",
            "List-local FLIP coordinates keep horizontal scrolling locked 1:1 with the active tab without re-triggering springs.",
        ),
    ],
    ai_notes: &[
        Bilingual::new(
            "同一页面放置多个 `Tabs` 时务必传入不同 `id`，否则会共享同一个 `layout_scope_key` 与滚动状态。",
            "Always assign distinct `id`s to multiple `Tabs` instances on the same view so their FLIP scopes and scroll states remain isolated.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/tabs/tabs.tsx`；选中胶囊弹簧误差与溢出滚动均已纳入单测。",
            "Upstream reference: `Arc源码/arc-library/registry/components/tabs/tabs.tsx`; pill morph curve and overflow scroll controls are covered by tests.",
        ),
    ],
};

pub struct TabsStory {
    active_primary: SharedString,
    active_overflow: SharedString,
}

impl TabsStory {
    pub fn new() -> Self {
        Self {
            active_primary: "overview".into(),
            active_overflow: "mon".into(),
        }
    }
}

impl Render for TabsStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        Tabs::new("story-tabs-primary")
                            .value(self.active_primary.clone())
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.active_primary = next.clone();
                                cx.notify();
                            }))
                            .tab(
                                TabItem::new("overview", locale.text("概览", "Overview")).content(
                                    move |_, _| {
                                        div().child(locale.text(
                                            "概览面板：展示高亮胶囊在标签间顺滑 FLIP 过渡与方向性内容入场。",
                                            "Overview panel: concise summary demonstrating smooth shared-layout pill gliding and directional panel motion.",
                                        ))
                                    },
                                ),
                            )
                            .tab(
                                TabItem::new("activity", locale.text("动态与日志", "Activity & Logs"))
                                    .content(move |_, _| {
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(Spacing::S2)
                                            .child(locale.text(
                                                "动态 1 — 生产环境部署完成，耗时 4.2s。",
                                                "Activity line 1 — Deployment succeeded in 4.2s.",
                                            ))
                                            .child(locale.text(
                                                "动态 2 — Arc 动效令牌已同步至 GPUI Kit 主题。",
                                                "Activity line 2 — Theme tokens synced to GPUI Kit.",
                                            ))
                                            .child(locale.text(
                                                "动态 3 — 更高面板用于观察容器高度弹簧变形。",
                                                "Activity line 3 — Taller panel tests smooth height morphing.",
                                            ))
                                    }),
                            )
                            .tab(
                                TabItem::new("settings", locale.text("设置", "Settings")).content(
                                    move |_, _| {
                                        div().child(locale.text(
                                            "设置面板：支持键盘 Left / Right / Home / End 移动焦点，Enter / Space 激活。",
                                            "Settings panel: keyboard Left/Right/Home/End + Enter/Space.",
                                        ))
                                    },
                                ),
                            )
                            .tab(
                                TabItem::new("archived", locale.text("已归档", "Archived"))
                                    .disabled(true)
                                    .content(move |_, _| {
                                        div().child(locale.text("禁用标签", "Disabled tab"))
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .bg(colors.surface_raised)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "限制宽度 320px：触发左右滚动按钮、35px 渐变边缘渐隐与选中自动显露",
                                "Constrained width (320px) with overflow scroll controls, 35px edge-fade masks, and auto-reveal",
                            )),
                    )
                    .child(
                        Tabs::new("story-tabs-overflow")
                            .max_width(px(320.0))
                            .value(self.active_overflow.clone())
                            .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                                this.active_overflow = next.clone();
                                cx.notify();
                            }))
                            .tabs([
                                TabItem::new("mon", locale.text("周一", "Monday")).content(
                                    move |_, _| div().child(locale.text("周一排期", "Monday schedule")),
                                ),
                                TabItem::new("tue", locale.text("周二", "Tuesday")).content(
                                    move |_, _| div().child(locale.text("周二排期", "Tuesday schedule")),
                                ),
                                TabItem::new("wed", locale.text("周三", "Wednesday")).content(
                                    move |_, _| {
                                        div().child(locale.text("周三排期", "Wednesday schedule"))
                                    },
                                ),
                                TabItem::new("thu", locale.text("周四", "Thursday")).content(
                                    move |_, _| {
                                        div().child(locale.text("周四排期", "Thursday schedule"))
                                    },
                                ),
                                TabItem::new("fri", locale.text("周五", "Friday")).content(
                                    move |_, _| div().child(locale.text("周五排期", "Friday schedule")),
                                ),
                                TabItem::new("sat", locale.text("周六", "Saturday")).content(
                                    move |_, _| {
                                        div().child(locale.text("周六排期", "Saturday schedule"))
                                    },
                                ),
                            ]),
                    ),
            );

        ComponentDocPage::new(&TABS_DOC, preview)
    }
}
