//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `resizable-panels`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ResizablePanel, ResizablePanels};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const RESIZABLE_PANELS_DOC: ComponentDoc = ComponentDoc {
    id: "resizable-panels",
    stage: "P3",
    registry_id: "resizable-panels",
    name: Bilingual::new("可调分栏面板 Resizable panels", "Resizable panels"),
    description: Bilingual::new(
        "水平多栏分割视图：1px 分隔线（26px 抓取热区）在合法区间内 1:1 跟手移动，悬停或拖拽时浮现 `4×32px` 中央胶囊抓手；越过 `min_size / max_size` 时施加 44px 渐近橡胶阻力，继续拖拽可折叠面板（低于 `min - max(min*0.5, 40)`）则以内容渐隐方式吸附收起并在分隔线上弹出 `18×40px` 恢复舌片；支持单击舌片恢复、双击分隔线重置默认比例以及方向键步进。",
        "Horizontal split-pane group: 1px dividers (26px grab area) follow the pointer 1:1 with a `4×32px` center grip pill, resist past limits via a 44px asymptotic rubber-band, and snap collapsible panes closed with a dissolving content fade and an `18×40px` restore tab; supports click-to-restore, double-click layout reset, and keyboard resizing.",
    ),
    preview_code: r#"ResizablePanels::new("ide-workspace")
    .height(260.0)
    .panel(ResizablePanel::new("nav", "导航", 24.0, nav_view).min_size(110.0).collapsible(true))
    .panel(ResizablePanel::new("editor", "编辑器", 48.0, editor_view).min_size(160.0))
    .panel(ResizablePanel::new("inspector", "检查器", 28.0, inspector_view).min_size(120.0).collapsible(true))"#,
    when_to_use: &[Bilingual::new(
        "代码编辑器、邮件客户端或仪表盘工作台——用户需要临时调配并排分栏的宽度或将侧栏完全收起。",
        "Code editors, mail clients, or inspection workspaces where users trade horizontal room between side-by-side panes.",
    )],
    when_not_to_use: &[Bilingual::new(
        "固定比例的静态双栏网格——直接使用 Flex 或 Grid 布局即可。",
        "Static multi-column grids that never need user resizing.",
    )],
    usage_intro: Bilingual::new(
        "通过 `ResizablePanels::new(id)` 创建分栏组，链式调用 `.panel(ResizablePanel::new(id, label, default_size, content))` 添加各栏；为侧栏开启 `.collapsible(true)` 后即可拖拽到底吸附收起。",
        "Create with `ResizablePanels::new(id)` and append panes via `.panel(ResizablePanel::new(id, label, default_size, content))`. Enable `.collapsible(true)` on side panes to allow snap-to-collapse.",
    ),
    usage_code: r#"use arc_ui::{ResizablePanel, ResizablePanels};

ResizablePanels::new("mail-split")
    .label("Mail workspace")
    .height(260.0)
    .panel(
        ResizablePanel::new("folders", "Folders", 25.0, folders_pane)
            .min_size(110.0)
            .collapsible(true),
    )
    .panel(
        ResizablePanel::new("messages", "Messages", 75.0, messages_pane)
            .min_size(180.0),
    )"#,
    api_props: &[
        ApiPropDoc {
            name: "ResizablePanel::new(id, label, default_size, content)",
            ty: "(SharedString, SharedString, f32, impl IntoElement)",
            default: "—",
            description: Bilingual::new(
                "定义单个分栏的 ID、无障碍名称、初始相对份额与内容。",
                "Configures a pane's ID, accessible label, initial relative share, and content.",
            ),
        },
        ApiPropDoc {
            name: ".min_size(f32) / .max_size(f32)",
            ty: "f32 / Option<f32>",
            default: "80.0 / None",
            description: Bilingual::new(
                "开始产生橡胶阻力的最小/最大像素宽度；内容在低于最小宽度时裁剪并渐隐，绝不挤压重排。",
                "Pixel width limits where rubber-banding begins; content clips and fades below `min_size` instead of reflowing.",
            ),
        },
        ApiPropDoc {
            name: ".collapsible(bool) / .default_collapsed(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "允许将分栏拖过阈值吸附收起，并在分隔线显示方向恢复舌片。",
                "Allows dragging past the minimum threshold to snap closed with a restore tab.",
            ),
        },
        ApiPropDoc {
            name: ".on_layout_change(Fn(&[f32], &mut Window, &mut App))",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "拖拽释放、双击重置或键盘调整后回传各分栏百分比份额。",
                "Called with each pane's percentage share after a resize or reset.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight (Shift)",
            action: Bilingual::new(
                "以 16px（按住 Shift 为 64px）步进移动分隔线；在边界处继续按键可折叠或恢复相邻面板。",
                "Moves the focused divider by 16px (64px with Shift), collapsing or restoring at limits.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "直接将分隔线移至当前栏对的最小或最大边界。",
                "Jumps the divider to the minimum or maximum limit.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Double-Click",
            action: Bilingual::new(
                "`Enter` 折叠或恢复相邻可折叠面板；双击分隔线将所有分栏弹簧重置为默认比例。",
                "`Enter` toggles an adjacent collapsible pane; double-clicking resets all panes to default shares.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "外层容器声明 `Role::Group`，每条分隔线声明 `Role::Separator` 与对应分栏 `aria_label`。",
        "Group container carries `Role::Group` while each handle carries `Role::Separator` and its pane `aria_label`.",
    )],
    motion: &[Bilingual::new(
        "拖拽途中相邻两栏 1:1 实时跟随并在越界时按 `o * 44 * 0.55 / (44 + 0.55 * o)` 橡胶拉伸；释放、折叠恢复与双击重置均沿 `spring.smooth (0.35s, bounce 0)` 收敛；中央抓手沿 `spring.snappy` 从 `scaleY(0.6)` 伸展至 `1.0`。",
        "Adjacent panes track the pointer 1:1 with `44px` asymptotic rubber-banding past limits; release, collapse/restore, and double-click reset glide on `spring.smooth`; the center grip springs from `0.6x` to `1.0x` height on `spring.snappy`.",
    )],
    responsive: &[Bilingual::new(
        "按相对份额分配可用宽度，当容器总宽小于所有最小宽度之和时按比例缩放安全下限。",
        "Distributes available width by relative shares and scales minimum floors proportionally in narrow containers.",
    )],
    performance: &[Bilingual::new(
        "收起途中内层保持 `min_size` 宽度并以 `width / min_size` 渐隐，避免子视图频繁折行重排。",
        "Inner pane content maintains at least `min_size` width and fades via `width / min_size` to avoid layout thrashing.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/resizable-panels/resizable-panels.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/resizable-panels/resizable-panels.tsx` & `.module.css`.",
    )],
};

pub struct ResizablePanelsStory {
    shares: Vec<f32>,
}

impl ResizablePanelsStory {
    pub fn new() -> Self {
        Self {
            shares: vec![24.0, 48.0, 28.0],
        }
    }
}

impl Render for ResizablePanelsStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let shares = self.shares.clone();
        let view_change = cx.entity().downgrade();

        let pane_card =
            |badge: &'static str, title: &'static str, hint: &'static str, share: f32| {
                div()
                    .size_full()
                    .p(Spacing::S4)
                    .flex()
                    .flex_col()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S1)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .font_semibold()
                                    .text_color(colors.accent_strong)
                                    .child(badge),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_semibold()
                                    .text_color(colors.foreground)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(hint),
                            ),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .text_color(colors.text_secondary)
                            .child(format!("{:.0}%", share)),
                    )
            };

        let s0 = shares.first().copied().unwrap_or(24.0);
        let s1 = shares.get(1).copied().unwrap_or(48.0);
        let s2 = shares.get(2).copied().unwrap_or(28.0);

        let preview = div()
            .w_full()
            .max_w(px(680.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .w_full()
                    .rounded(Radii::SURFACE)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .overflow_hidden()
                    .child(
                        ResizablePanels::new("demo-resizable-panels")
                            .label("Workspace split view")
                            .height(232.0)
                            .on_layout_change(move |next, _, cx| {
                                if let Some(v) = view_change.upgrade() {
                                    let vec = next.to_vec();
                                    v.update(cx, |this, cx| {
                                        this.shares = vec;
                                        cx.notify();
                                    });
                                }
                            })
                            .panel(
                                ResizablePanel::new(
                                    "sidebar",
                                    locale.text("目录树", "Explorer"),
                                    24.0,
                                    pane_card(
                                        locale.text("可折叠左栏", "Collapsible Left"),
                                        locale.text("工程目录树", "Project Tree"),
                                        locale.text(
                                            "向左拖到底可吸附收起，单击恢复舌片重新展开。",
                                            "Drag left past min to snap closed; click the restore tab to reopen.",
                                        ),
                                        s0,
                                    ),
                                )
                                .min_size(110.0)
                                .collapsible(true),
                            )
                            .panel(
                                ResizablePanel::new(
                                    "canvas",
                                    locale.text("主画布", "Canvas"),
                                    48.0,
                                    pane_card(
                                        locale.text("核心工作区", "Center Stage"),
                                        locale.text("着色器与动效时间轴", "Motion Timeline"),
                                        locale.text(
                                            "双击任意一条分隔线可将三栏平滑重置为 24% / 48% / 28%。",
                                            "Double-click either divider to spring all panes back to 24% / 48% / 28%.",
                                        ),
                                        s1,
                                    ),
                                )
                                .min_size(150.0),
                            )
                            .panel(
                                ResizablePanel::new(
                                    "inspector",
                                    locale.text("属性检查器", "Inspector"),
                                    28.0,
                                    pane_card(
                                        locale.text("可折叠右栏", "Collapsible Right"),
                                        locale.text("曲线参数检查器", "Curve Inspector"),
                                        locale.text(
                                            "向右拖到底可吸附收起，或按 Enter / ← / → 键盘调节。",
                                            "Drag right past min to collapse, or use Enter / Arrow keys.",
                                        ),
                                        s2,
                                    ),
                                )
                                .min_size(115.0)
                                .collapsible(true),
                            ),
                    ),
            );

        ComponentDocPage::new(&RESIZABLE_PANELS_DOC, preview).into_any_element()
    }
}
