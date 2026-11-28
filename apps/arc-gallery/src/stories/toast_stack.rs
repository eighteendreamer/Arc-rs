//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P1 `toast-stack`.

use arc_motion::motion_now;
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ToastAction, ToastOptions, ToastPatch, ToastPosition, ToastStack, ToastStackStore, ToastType,
};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, TestSupportExt as _,
    Window, div, prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TOAST_STACK_DOC: ComponentDoc = ComponentDoc {
    id: "toast-stack",
    stage: "P1",
    registry_id: "toast-stack",
    name: Bilingual::new("通知堆叠 Toast stack", "Toast stack"),
    description: Bilingual::new(
        "应用级异步结果与撤销反馈堆叠：默认紧凑叠放于角落、悬停/聚焦平滑展开、支持右滑抛掷关闭与原地 Morph 更新。",
        "Compact edge-anchored notification stack that fans out on hover/focus, supports swipe-right dismissal, and morphs loading toasts into results in place.",
    ),
    preview_code: r#"let store = cx.new(|_| ToastStackStore::default());

// 入队通知（支持成功 / 信息 / 警告 / 错误 / 加载中与动作按钮）
store.update(cx, |s, _| {
    s.toast(
        ToastOptions::new("会话已归档")
            .kind(ToastType::Info)
            .description("已从活跃收件箱移出。")
            .action(ToastAction::new("撤销", move |id, _, cx| { /* ... */ })),
        motion_now(cx),
    );
});

ToastStack::new("app-toasts", store)
    .position(ToastPosition::BottomRight)
    .visible_toasts(3)"#,
    when_to_use: &[
        Bilingual::new(
            "异步任务完成、同步状态流转（加载中 → 原地变形为成功）或可撤销操作（如归档后提供「撤销」按钮）。",
            "Async outcomes, loading-to-success morphs, and undoable actions (e.g. archive with an Undo button).",
        ),
        Bilingual::new(
            "短时间内可能连续产生多条通知，需要在不遮挡主画面的前提下自动叠放收纳。",
            "Bursts of multiple notifications that should tuck cleanly into a stack instead of flooding the screen.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "必须阻断操作并要求用户做出危险确认的场景——应使用 Alert dialog。",
            "Blocking confirmations for destructive actions — use an Alert dialog.",
        ),
        Bilingual::new(
            "与具体输入框强绑定的持久表单校验错误——应直接内联显示在字段下方。",
            "Persistent inline form validation errors — display those directly beside the field.",
        ),
    ],
    usage_intro: Bilingual::new(
        "由独立状态实体 `Entity<ToastStackStore>` 管理队列（支持 `toast` / `update` / `dismiss` / `dismiss_all`），视图层挂载 `ToastStack::new(id, store)` 即可；在预览容器内演示时传入 `.contained(true)`。",
        "Hold queue state in an `Entity<ToastStackStore>` (`toast`, `update`, `dismiss`, `dismiss_all`) and mount `ToastStack::new(id, store)`. Pass `.contained(true)` to anchor inside a preview frame.",
    ),
    usage_code: r#"use arc_motion::motion_now;
use arc_ui::{ToastOptions, ToastPatch, ToastPosition, ToastStack, ToastStackStore, ToastType};

// 1. 推送 Loading 通知
let id = store.update(cx, |s, _| {
    s.toast(ToastOptions::new("正在同步…").kind(ToastType::Loading), motion_now(cx))
});

// 2. 完成后原地 Morph 为 Success
store.update(cx, |s, _| {
    s.update(
        id.as_ref(),
        ToastPatch {
            kind: Some(ToastType::Success),
            title: Some("同步完成".into()),
            ..Default::default()
        },
        motion_now(cx),
    );
});"#,
    api_props: &[
        ApiPropDoc {
            name: "ToastStack::new(id, store)",
            ty: "ElementId, Entity<ToastStackStore>",
            default: "必填",
            description: Bilingual::new(
                "绑定通知队列实体与实例 ID。",
                "Binds the notification store entity and stable element ID.",
            ),
        },
        ApiPropDoc {
            name: ".position(ToastPosition)",
            ty: "BottomRight | BottomCenter | BottomLeft",
            default: "BottomRight",
            description: Bilingual::new(
                "通知堆叠锚定在视口或容器的底角/底中位置。",
                "Anchors the stack to bottom-right, bottom-center, or bottom-left.",
            ),
        },
        ApiPropDoc {
            name: ".visible_toasts(usize)",
            ty: "usize",
            default: "3",
            description: Bilingual::new(
                "最多同时展示的卡片层数，超出部分自动透明隐藏并在顶部卡片关闭后补位。",
                "Maximum simultaneously visible stacked cards; older ones wait invisibly until promoted.",
            ),
        },
        ApiPropDoc {
            name: ".contained(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "是否限制在当前相对定位容器内渲染（用于画廊与分屏预览）。",
                "Pins the stack inside its relative parent container rather than viewport edges.",
            ),
        },
        ApiPropDoc {
            name: ".hotkey(bool)",
            ty: "bool",
            default: "true",
            description: Bilingual::new(
                "启用 `Alt + T` 快捷键将焦点跳转至通知区域。",
                "Enables the `Alt + T` global shortcut to focus the toast region.",
            ),
        },
        ApiPropDoc {
            name: ".label(text)",
            ty: "SharedString",
            default: "通知 / Notifications",
            description: Bilingual::new(
                "无障碍区域名称，未显式传参时自动随中英语言包切换。",
                "Accessible landmark label; automatically localized when using the default.",
            ),
        },
        ApiPropDoc {
            name: "ToastStackStore::toast / update / dismiss",
            ty: "Store methods",
            default: "—",
            description: Bilingual::new(
                "入队、按 ID 原地 Morph 更新（自动递增 `version` 并重置计时）以及关闭通知。",
                "Enqueue, in-place morph by ID (bumping `version` and resetting timers), or dismiss toasts.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Alt + T",
            action: Bilingual::new(
                "将键盘焦点快速移入通知堆叠区域并展开列表。",
                "Focuses the toast stack landmark and fans out stacked cards.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "聚焦在通知区域内时，立即关闭最前方的通知卡片。",
                "Dismisses the front-most toast while focus is inside the stack.",
            ),
        },
        KeyBindingDoc {
            key: "Tab / Enter",
            action: Bilingual::new(
                "在通知动作按钮（如「撤销」）与关闭按钮之间切换并激活。",
                "Navigates and activates toast action buttons (e.g. Undo) and dismiss buttons.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "堆叠容器暴露 `Role::Region` 并带本地化区域标题（附带 `Alt+T` 提示），每条关闭按钮暴露 `Role::Button` 与本地化关闭标签。",
            "Exposes `Role::Region` with localized landmark label (and `Alt+T` hint); each close control exposes `Role::Button`.",
        ),
        Bilingual::new(
            "悬停、聚焦或拖拽期间自动暂停所有倒计时定时器，避免读屏用户或慢速点击者错失操作窗口。",
            "Hovering, focusing, or dragging automatically pauses all auto-dismiss timers.",
        ),
        Bilingual::new(
            "`Warning` / `Error` 通知自动采用 1.6× 停留时长，`Loading` 通知默认不自动过期。",
            "`Warning` and `Error` toasts use 1.6× duration; `Loading` toasts stay sticky until updated or dismissed.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "新通知从底边下方起跳，以 `motion.spring.morph` 升入前方；旧通知按 `PEEK = 14px` 与 `STEP = 0.05` 缩进叠放。",
            "New toasts rise from below the bottom edge via `motion.spring.morph`; older cards tuck behind with `PEEK = 14px` and `STEP = 0.05` scale.",
        ),
        Bilingual::new(
            "悬停或聚焦时堆叠以 `GAP = 12px` 弹簧扇形展开；右滑超过阈值触发 `project_deceleration` 惯性抛掷关闭，左拉应用橡胶阻力。",
            "Hover/focus fans out with `GAP = 12px`; swiping right projects velocity via `project_deceleration`, while pulling left applies rubber-band resistance.",
        ),
        Bilingual::new(
            "原地 `update` 时以 `BlurFallback` 轻淡入微移切换图标与文案，Loading 图标以 800ms 线性旋转（减弱动画下静止）。",
            "In-place `update` morphs content with `BlurFallback`, and the loading spinner rotates linearly over 800ms (static under Reduce Motion).",
        ),
    ],
    responsive: &[
        Bilingual::new(
            "卡片宽度随当前可见通知的标题、描述与动作按钮文本内容自适应（`200px–420px`，沿 `spring.smooth` 平滑过渡），支持左下 / 底中 / 右下三种锚点，并可通过 `.contained(true)` 嵌入局部面板或抽屉。",
            "Card width adapts smoothly to visible toast copy and action labels (`200px–420px` on `spring.smooth`), supports BottomLeft / BottomCenter / BottomRight placement, and embeds cleanly with `.contained(true)`.",
        ),
        Bilingual::new(
            "堆叠容器高度随展开/折叠与卡片数量动态弹簧过渡，空队列时立即提前返回零高度节点。",
            "List container height springs smoothly between collapsed and expanded states and collapses to an empty node when idle.",
        ),
    ],
    performance: &[
        Bilingual::new(
            "队列为空且无退场卡片时直接返回轻量空 `div`，零定时器轮询、零动画帧开销。",
            "Returns a minimal empty `div` when no active or exiting toasts exist — zero timer ticks or animation frames.",
        ),
        Bilingual::new(
            "动作回调通过 `ToastStackStore::invoke_action` 在释放 `Entity` 借用后执行，彻底杜绝 GPUI 重入借用 panic。",
            "Action callbacks run via `ToastStackStore::invoke_action` outside any mutable `Entity` lease, preventing re-entrant GPUI panics.",
        ),
    ],
    ai_notes: &[
        Bilingual::new(
            "在 `ToastAction` 回调中调用 `store.update(...)` 进行原地 Morph（如「撤销」→「已恢复」）是安全且推荐的模式。",
            "Calling `store.update(...)` inside a `ToastAction` callback for in-place morphing (e.g. Undo -> Restored) is safe and recommended.",
        ),
        Bilingual::new(
            "若动作回调内未调用 `store.update(...)`，组件会在回调返回后自动关闭该通知；若调用了 `update`，则保留并重置停留时间。",
            "If an action callback does not call `store.update(...)`, the toast auto-dismisses; calling `update` keeps it open with a fresh timer.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/toast-stack/toast-stack.tsx`；堆叠几何、展开曲线与 Undo Morph 均有单测覆盖。",
            "Upstream reference: `Arc源码/arc-library/registry/components/toast-stack/toast-stack.tsx`; stack geometry, expand curve, and Undo morph are unit-tested.",
        ),
    ],
};

pub struct ToastStackStory {
    pub store: Entity<ToastStackStore>,
    counter: usize,
    loading_id: Option<SharedString>,
}

impl ToastStackStory {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let store = cx.new(|_| ToastStackStore::default());
        Self {
            store,
            counter: 0,
            loading_id: None,
        }
    }

    fn btn(
        id: &'static str,
        label: &'static str,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;
        let hover_bg = colors.surface_muted;
        div()
            .id(id)
            .test_support()
            .px(Spacing::S3)
            .py(Spacing::S2)
            .rounded(Radii::PILL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .hover(move |s| s.bg(hover_bg))
            .text_size(Typography::TEXT_SM)
            .text_color(colors.foreground)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
            .child(label)
            .into_any_element()
    }
}

impl Render for ToastStackStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let count = self.store.read(cx).count();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(Self::btn(
                        "toast-push-success",
                        locale.text("成功通知", "Success"),
                        |this, _, cx| {
                            this.counter += 1;
                            let n = this.counter;
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(match loc {
                                        arc_tokens::Locale::ZhCn => format!("部署 #{n} 已上线"),
                                        arc_tokens::Locale::EnUs => format!("Deployment #{n} live"),
                                    })
                                    .kind(ToastType::Success)
                                    .description(loc.text(
                                        "边缘节点已在 1.4s 内完成分发。",
                                        "Edge workers propagated in 1.4s.",
                                    )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-info-action",
                        locale.text("信息 + 撤销按钮", "Info + Undo Action"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            let store_for_action = this.store.clone();
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(loc.text("会话已归档", "Thread archived"))
                                        .kind(ToastType::Info)
                                        .description(loc.text(
                                            "已从活跃收件箱移出。",
                                            "Moved out of active inbox.",
                                        ))
                                        .action(ToastAction::new(
                                            loc.text("撤销", "Undo"),
                                            move |id, _, cx| {
                                                let now_a = motion_now(cx);
                                                let loc_a = cx.arc_locale();
                                                let id_owned = id.clone();
                                                store_for_action.update(cx, |s, _| {
                                                    s.update(
                                                        id_owned.as_ref(),
                                                        ToastPatch {
                                                            kind: Some(ToastType::Success),
                                                            title: Some(
                                                                loc_a
                                                                    .text(
                                                                        "已恢复会话",
                                                                        "Thread restored",
                                                                    )
                                                                    .into(),
                                                            ),
                                                            description: Some(Some(
                                                                loc_a
                                                                    .text(
                                                                        "已重新放回收件箱。",
                                                                        "Back in your inbox.",
                                                                    )
                                                                    .into(),
                                                            )),
                                                            action: Some(None),
                                                            ..Default::default()
                                                        },
                                                        now_a,
                                                    );
                                                });
                                            },
                                        )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-warning",
                        locale.text("警告通知", "Warning"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(
                                        loc.text("接近频率上限", "Rate limit approaching"),
                                    )
                                    .kind(ToastType::Warning)
                                    .description(loc.text(
                                        "本小时配额已消耗 85%。",
                                        "85% of hourly quota consumed.",
                                    )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-error",
                        locale.text("错误通知", "Error"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            this.store.update(cx, |s, _| {
                                s.toast(
                                    ToastOptions::new(loc.text("构建失败", "Build failed"))
                                        .kind(ToastType::Error)
                                        .description(loc.text(
                                            "请查看编译器日志排查详情。",
                                            "Check compiler logs for details.",
                                        )),
                                    now,
                                );
                            });
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-push-loading",
                        locale.text("加载中 -> 原地变形", "Loading -> Morph"),
                        |this, _, cx| {
                            let loc = cx.arc_locale();
                            let now = motion_now(cx);
                            if let Some(id) = this.loading_id.take() {
                                this.store.update(cx, |s, _| {
                                    s.update(
                                        id.as_ref(),
                                        ToastPatch {
                                            kind: Some(ToastType::Success),
                                            title: Some(
                                                loc.text("同步完成", "Sync complete").into(),
                                            ),
                                            description: Some(Some(
                                                loc.text(
                                                    "全部 12 个文件已同步。",
                                                    "All 12 files synced.",
                                                )
                                                .into(),
                                            )),
                                            ..Default::default()
                                        },
                                        now,
                                    );
                                });
                            } else {
                                let id =
                                    this.store.update(cx, |s, _| {
                                        s.toast(
                                            ToastOptions::new(
                                                loc.text("正在同步工作区…", "Syncing workspace…"),
                                            )
                                            .kind(ToastType::Loading)
                                            .description(loc.text(
                                                "再次点击将原地变形为成功态。",
                                                "Click again to morph into Success.",
                                            )),
                                            now,
                                        )
                                    });
                                this.loading_id = Some(id);
                            }
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(Self::btn(
                        "toast-dismiss-all",
                        locale.text("全部关闭", "Dismiss All"),
                        |this, _, cx| {
                            let now = motion_now(cx);
                            this.loading_id = None;
                            this.store.update(cx, |s, _| s.dismiss_all(now));
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(
                        div()
                            .pl(Spacing::S2)
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!("{}: {count}", locale.text("当前队列", "Active"))),
                    ),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(360.0))
                    .rounded(Radii::CONTROL)
                    .bg(colors.surface_muted)
                    .border_1()
                    .border_color(colors.border)
                    .child(
                        ToastStack::new("story-toast-stack", self.store.clone())
                            .contained(true)
                            .position(ToastPosition::BottomRight)
                            .visible_toasts(3),
                    ),
            );

        ComponentDocPage::new(&TOAST_STACK_DOC, preview)
    }
}
