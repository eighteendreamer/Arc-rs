//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `toast`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant, Toast};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TOAST_DOC: ComponentDoc = ComponentDoc {
    id: "toast",
    stage: "P3",
    registry_id: "toast",
    name: Bilingual::new("独立通知卡片 Toast", "Toast"),
    description: Bilingual::new(
        "单枚独立状态通知卡片：携带 120ms 延时手绘绿色对勾徽章、随文案行数沿 `spring.smooth` 弹性伸缩的 `HeightFrame` 文本栏、4500ms 自动关闭计时器，以及双向水平拖拽抛掷关闭（超过 `80px` 或 `480 px/s` 继承释放速度飞出）。",
        "Standalone notification card with a 120ms delayed hand-drawn checkmark badge, `spring.smooth` height-morphing copy frame, 4500ms auto-dismiss timer, and bidirectional horizontal swipe-to-throw dismissal (`80px` or `480 px/s`).",
    ),
    preview_code: r#"Toast::new("publish-toast", "已发布至生产环境")
    .description("全球 4 个边缘节点已完成同步，链接可立即分享。")
    .open(is_open)
    .duration_ms(4500)
    .on_open_change(|open, _, _| {
        // 同步受控或半受控开关状态
    })"#,
    when_to_use: &[
        Bilingual::new(
            "嵌入特定页面区域、设置面板底部或单任务流程中的独立确认通知（无需全局多条队列堆叠）。",
            "Self-contained confirmation card anchored inside a panel, form footer, or single-task flow where a global queue is unnecessary.",
        ),
        Bilingual::new(
            "同一张通知卡片在展示期间会动态更新标题或描述长度，需要卡片高度平滑弹性过渡（`HeightFrame`）时。",
            "Notifications whose title or description updates in place and should smoothly spring to the new height (`HeightFrame`).",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "需要同时管理多条通知折叠堆叠、悬停展开扇面或全局跨页面推送——应使用 P1 `ToastStack`。",
            "Managing multiple concurrent notifications with tuck-behind stacking and hover fan-out — use `ToastStack`.",
        ),
        Bilingual::new(
            "需要阻断用户操作并强制做出确认选择的高危弹窗——应使用 `ArcDialog`。",
            "Blocking confirmations that require an explicit user decision — use `ArcDialog`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `Toast::new(id, title)` 创建独立通知卡片，支持 `.description(...)`、`.open(bool)`、`.duration_ms(u64)`（设为 `0` 时常驻不自动关闭）以及 `.on_open_change(...)` 关闭回调。",
        "Construct with `Toast::new(id, title)`. Chain `.description(...)`, `.open(bool)`, `.duration_ms(u64)` (`0` disables auto-dismiss), and `.on_open_change(...)`.",
    ),
    usage_code: r#"use arc_ui::Toast;

Toast::new("save-toast", "Changes saved")
    .description("All workspace preferences are up to date.")
    .open(true)
    .duration_ms(4500)"#,
    api_props: &[
        ApiPropDoc {
            name: "Toast::new(id, title)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "组件唯一 ID 与通知主标题（`Role::Status`）。",
                "Stable element ID and notification headline (`Role::Status`).",
            ),
        },
        ApiPropDoc {
            name: ".description(SharedString)",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "可选辅助描述段落；动态增删或改写时触发 `HeightFrame` 高度弹簧过渡。",
                "Optional supporting copy; changing it springs the `HeightFrame` height on `spring.smooth`.",
            ),
        },
        ApiPropDoc {
            name: ".open(bool)",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "控制通知显示或收起；重新设为 `true` 时会重置抛掷位移与手绘对勾动画。",
                "Controls visibility; re-opening resets swipe throw offset and replays the drawn checkmark.",
            ),
        },
        ApiPropDoc {
            name: ".duration_ms(u64)",
            ty: "u64",
            default: "4500",
            description: Bilingual::new(
                "自动关闭倒计时（毫秒）；传入 `0` 则禁用自动关闭。",
                "Auto-dismiss timeout in milliseconds; pass `0` to keep the toast open indefinitely.",
            ),
        },
        ApiPropDoc {
            name: ".on_open_change(handler)",
            ty: "Fn(&bool, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击关闭按钮、拖拽抛掷关闭或倒计时结束时触发 `&false`。",
                "Invoked with `&false` on close button click, swipe throw, or timeout.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab",
            action: Bilingual::new(
                "聚焦右上角 32×32px 关闭按钮。",
                "Focuses the 32×32px dismiss button.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "聚焦于关闭按钮时关闭当前通知卡片。",
                "Dismisses the toast when the close button is focused.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "卡片根节点暴露 `Role::Status`（对应 `role=\"status\" aria-live=\"polite\"`），关闭按钮暴露 `Dismiss notification` 无障碍名称。",
        "Root exposes `Role::Status` (`aria-live=\"polite\"`), and the close button exposes `Dismiss notification`.",
    )],
    motion: &[
        Bilingual::new(
            "入场从 `y: +16px` 沿 `motion.spring.morph` 升起，左侧 30×30px 绿色徽章在 `120ms` 延迟后沿 `ease.enter` 渐进描绘对勾路径。",
            "Rises from `y: +16px` on `motion.spring.morph` while the 30×30px success badge draws its checkmark stroke after a 120ms delay.",
        ),
        Bilingual::new(
            "水平拖拽位移达到 `80px` 或释放速度达到 `480 px/s` 时，沿拖出方向继承释放速度抛至 `±(width + 48)` 并淡出；短距离拖拽沿 `spring.snappy` 弹回中心。",
            "Swiping past `80px` or `480 px/s` throws the card to `±(width + 48)` with release velocity; shorter drags snap back on `spring.snappy`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "宽度按标题与描述文本内容自适应（范围 `220px–416px`），切换文案时沿 `spring.smooth` 平滑缩放；在更窄容器内自动限制为 `100%` 宽度。",
        "Adapts width to title and description length (`220px–416px`) with a `spring.smooth` transition, and clamps cleanly to `100%` in narrower containers.",
    )],
    performance: &[Bilingual::new(
        "`DragTracker` 仅在指针按下拖拽期间采样水平速度，`HeightFrame` 仅在 `morphKey` 变化时驱动弹簧。",
        "`DragTracker` samples velocity only during active drags, and `HeightFrame` springs only when `morphKey` changes.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照路径：`Arc源码/arc-library/registry/components/toast/toast.tsx`；双向滑动抛掷阈值、文案高度估算与关闭回调均已覆盖单测。",
        "Upstream reference: `Arc源码/arc-library/registry/components/toast/toast.tsx`; swipe release thresholds, copy height targets, and dismiss callbacks are unit-tested.",
    )],
};

pub struct ToastStory {
    open: bool,
    preset_index: usize,
    auto_dismiss: bool,
}

impl ToastStory {
    pub fn new() -> Self {
        Self {
            open: true,
            preset_index: 0,
            auto_dismiss: false,
        }
    }
}

impl Render for ToastStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let is_open = self.open;
        let preset_index = self.preset_index;
        let auto_dismiss = self.auto_dismiss;

        let (title, desc): (&str, Option<&str>) = match preset_index % 3 {
            0 => (
                locale.text("项目已发布至生产环境", "Deployment published to production"),
                Some(locale.text(
                    "全球 4 个边缘区域均已通过健康检查，线上链接可立即访问。",
                    "All 4 edge regions passed health checks and your live URL is ready.",
                )),
            ),
            1 => (
                locale.text("已保存工作区偏好设置", "Workspace preferences saved"),
                None,
            ),
            _ => (
                locale.text("备份快照已生成并加密归档", "Encrypted snapshot archived"),
                Some(locale.text(
                    "包含 128 张数据表与全部对象存储索引，保留周期 90 天，支持随时一键回滚至当前时间点。",
                    "Includes 128 tables and object store indices with a 90-day retention window and instant point-in-time restore.",
                )),
            ),
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .min_h(px(230.0))
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        Button::new("story-toast-toggle")
                            .label(if is_open {
                                locale.text("收起通知", "Dismiss toast")
                            } else {
                                locale.text("重新弹出通知", "Show toast")
                            })
                            .variant(ButtonVariant::Primary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = !this.open;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("story-toast-cycle-copy")
                            .label(locale.text(
                                "切换文案长度 (HeightFrame 变形)",
                                "Cycle copy length (HeightFrame morph)",
                            ))
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.preset_index = (this.preset_index + 1) % 3;
                                this.open = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("story-toast-auto-mode")
                            .label(if auto_dismiss {
                                locale.text("自动关闭：4.5s", "Auto-dismiss: 4.5s")
                            } else {
                                locale.text("自动关闭：常驻 (便于测试拖拽)", "Auto-dismiss: Sticky")
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.auto_dismiss = !this.auto_dismiss;
                                this.open = true;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .min_h(px(120.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child({
                        let mut toast = Toast::new("story-single-toast", title.to_owned())
                            .open(is_open)
                            .duration_ms(if auto_dismiss { 4500 } else { 0 })
                            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                                this.open = *open;
                                cx.notify();
                            }));
                        if let Some(d) = desc {
                            toast = toast.description(d.to_owned());
                        }
                        toast
                    }),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .font_medium()
                    .text_color(colors.text_muted)
                    .child(locale.text(
                        "提示：按住通知卡片向左或向右拖拽超过 80px（或快速轻拂）可体验物理抛掷关闭；短距离拖动松手会沿 spring.snappy 弹回中心。",
                        "Tip: Drag the toast left or right past 80px (or flick fast) to throw-dismiss it; shorter drags snap back to center.",
                    )),
            );

        ComponentDocPage::new(&TOAST_DOC, preview)
    }
}
