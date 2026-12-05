//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `onboarding-checklist`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, OnboardingChecklist, OnboardingStep,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ONBOARDING_CHECKLIST_DOC: ComponentDoc = ComponentDoc {
    id: "onboarding-checklist",
    stage: "P5",
    registry_id: "onboarding-checklist",
    name: Bilingual::new("新手引导清单 Onboarding checklist", "Onboarding checklist"),
    description: Bilingual::new(
        "适用于新账户、新工作区或云项目初始化的渐进式新手引导清单：顶部配备由 `motion.spring.morph` 驱动的 `40x40px` 圆环进度指示器（`ProgressRing`）与 `AnimatedCounter` 滚轮计数，全部完成时圆环中心手绘对勾（`M13.5 20.5 18 25 l8.5 -9.5`）并切换至完成标题；勾选任意步骤后，`22px` 圆盘沿 `spring.snappy` 弹跳填充、手绘内嵌对勾并自左向右划过 `1px` 删除线（`onboarding_strike_progress`），在原地停留 `720ms`（`ONBOARDING_SETTLE_SECS`）供视线确认后再平滑收纳入底部 `N completed` 折叠组，同时将展开详情面板自动移交至下一项未完成步骤（`onboarding_next_expanded_id`）。",
        "A getting-started checklist for a new account or workspace: features a `40x40px` spring-driven `ProgressRing` (`motion.spring.morph`) that self-draws a center checkmark (`M13.5 20.5 18 25 l8.5 -9.5`) when all steps are done, paired with a directional `AnimatedCounter`; checking a step fills the `22px` disc (`spring.snappy`), draws a `1px` strikethrough across the title (`onboarding_strike_progress`), holds in place for `720ms` (`ONBOARDING_SETTLE_SECS`), and then folds into the bottom `N completed` disclosure row while handing the open panel to the next unfinished step (`onboarding_next_expanded_id`).",
    ),
    preview_code: r#"OnboardingChecklist::new(
    "workspace-onboarding",
    "Set up your workspace",
    [
        OnboardingStep::new("domain", "Connect a custom domain")
            .description("Point your DNS CNAME record to edge.uiarc.dev so traffic routes through TLS.")
            .action_label("Verify DNS record"),
        OnboardingStep::new("webhook", "Configure deployment webhook")
            .description("Receive real-time build and release events in your Slack or Discord channel.")
            .action_label("Send test payload"),
        OnboardingStep::new("team", "Invite engineering teammates")
            .description("Grant role-based access to repositories, design tokens, and audit logs.")
            .action_label("Send invitations"),
    ],
)
.done_title("You’re all set")
.default_completed(["domain"])"#,
    when_to_use: &[
        Bilingual::new(
            "新工作区、SaaS 控制台或开发者工具的 3～8 步一次性初始化引导，允许用户按任意顺序完成或随时从已完成折叠组中重新打开某一步。",
            "Short, one-time workspace setup of 3 to 8 steps where users can complete items in any order or reopen finished steps from the completed row.",
        ),
        Bilingual::new(
            "每个引导步骤包含简短说明与内联一键执行动作（支持失败错误提示与重试），完成后希望收纳归档以保持界面整洁的场景。",
            "Tasks where each step carries a short description and an inline action button (with inline error alerts on failure) that folds away once done.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "顺序严格锁死、每一步包含大型表单的多页向导请使用 `Stepper`；长期日常待办事项列表请使用常规复选框列表。",
        "When step order is strictly sequential with multi-field forms, use `Stepper`; for recurring daily to-do lists, use standard checkboxes.",
    )],
    usage_intro: Bilingual::new(
        "通过 `OnboardingChecklist::new(id, title, steps)` 传入 `OnboardingStep` 列表。每个 `OnboardingStep` 支持 `.description(...)`、`.action_label(...)` 以及返回 `Result<(), SharedString>` 的 `.on_action(...)` 处理器（返回 `Ok(())` 自动勾选并在 `720ms` 后归档，返回 `Err(msg)` 则保持展开并展示红色错误提示）。",
        "Construct with `OnboardingChecklist::new(id, title, steps)`. Each `OnboardingStep` accepts `.description(...)`, `.action_label(...)`, and `.on_action(...)` returning `Result<(), SharedString>` (`Ok(())` checks the step off and settles after `720ms`; `Err(msg)` keeps the panel open and shows an inline error alert).",
    ),
    usage_code: r#"use arc_ui::{OnboardingChecklist, OnboardingStep};

OnboardingChecklist::new(
    "cloud-setup",
    "Launch production cluster",
    [
        OnboardingStep::new("key", "Generate API signing key")
            .description("Create an Ed25519 keypair for authenticating edge requests.")
            .action_label("Generate key"),
        OnboardingStep::new("webhook", "Verify billing webhook")
            .description("Ensure invoice events reach your accounting endpoint.")
            .action_label("Ping endpoint")
            .on_action(|_id, _window, _cx| {
                // Return Err("Endpoint returned 503".into()) to display an inline alert
                Ok(())
            }),
        OnboardingStep::new("invite", "Invite team members")
            .description("Add collaborators with viewer or admin permissions."),
    ],
)
.done_title("Cluster ready for traffic")
.default_completed(["key"])"#,
    api_props: &[
        ApiPropDoc {
            name: "title / done_title",
            ty: "SharedString",
            default: "required / \"You’re all set\"",
            description: Bilingual::new(
                "未全部完成时的清单主标题，以及所有步骤均勾选完成后的庆祝标题。",
                "Heading shown while steps remain, and the heading swapped in once every step is complete.",
            ),
        },
        ApiPropDoc {
            name: "steps",
            ty: "Vec<OnboardingStep>",
            default: "required",
            description: Bilingual::new(
                "引导步骤数组（`id`、`title`、可选 `description`、可选 `action_label` 与 `on_action` 回调）。",
                "Ordered setup steps (`id`, `title`, optional `description`, optional `action_label` and `on_action` callback).",
            ),
        },
        ApiPropDoc {
            name: "default_completed / completed",
            ty: "Vec<SharedString>",
            default: "[]",
            description: Bilingual::new(
                "初始已完成步骤的 `id` 列表（或受控覆盖列表），初始化时直接归入底部 `N completed` 折叠组。",
                "Initial or controlled completed step IDs; initially completed steps start folded inside the `N completed` row.",
            ),
        },
        ApiPropDoc {
            name: "default_hidden / hidden",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "是否收起清单主体区域，仅保留顶部带进度环与计数器的紧凑横条。",
                "Whether the checklist body is collapsed, leaving only the evenly padded header bar.",
            ),
        },
        ApiPropDoc {
            name: "on_completed_change / on_hidden_change",
            ty: "Fn(&Vec<SharedString>, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "已完成步骤集合或折叠状态变化时触发的回调。",
                "Callbacks fired whenever the completed step ID list or hidden state changes.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "在未归档的活动步骤之间循环移动焦点并展开对应详情面板。",
                "Walks through active step titles and expands the focused step's detail panel.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "直接跳转到第 1 个或最后 1 个未归档的活动步骤。",
                "Jumps to the first or last active step in the checklist.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "卡片根节点具备 `Role::Region` 语义，顶部圆环实时反映 `done / total` 完成比例，状态变化同步触发回调通知。",
            "Root card exposes `Role::Region` semantics while the header progress ring and counter track `done / total` progress.",
        ),
        Bilingual::new(
            "开启系统的 `prefers-reduced-motion` 后，删除线、圆盘填充与 `720ms` 归档等待会自动缩短为瞬时过渡。",
            "Respects `prefers-reduced-motion` by replacing spring and strikethrough draws with instant state updates.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "圆环进度（`ProgressRing`）采用 `motion.spring.morph` 平滑推进弧长；当 `done == total` 时，延迟 `120ms` 后以 `240ms ease.enter` 在圆环中心手绘对勾（`M13.5 20.5 18 25 l8.5 -9.5`）。",
            "`ProgressRing` advances its arc length on `motion.spring.morph`; reaching `done == total` draws the center tick (`M13.5 20.5 18 25 l8.5 -9.5`) after a `120ms` delay over `240ms ease.enter`.",
        ),
        Bilingual::new(
            "勾选步骤时，`22px` 复选圆盘以 `motion.spring.snappy` 从中心放大填充并手绘内嵌对勾，同时延迟 `80ms` 以 `320ms ease.enter` 自左向右划出 `1px` 删除线（`onboarding_strike_progress`）；停留 `720ms`（`ONBOARDING_SETTLE_SECS`）后收纳入底部 `N completed` 折叠行，并自动展开下一项未完成步骤。",
            "Checking a step scales the `22px` fill disc on `motion.spring.snappy`, draws the inner tick, and wipes a `1px` strikethrough across the title (`80ms` delay, `320ms ease.enter`); after `720ms` (`ONBOARDING_SETTLE_SECS`) it folds into the `N completed` group and opens the next unfinished step.",
        ),
    ],
    responsive: &[Bilingual::new(
        "卡片自适应父容器宽度，顶部栏采用左侧进度环 + 标题与右侧 `Hide / Show` 折叠按钮的弹性布局。",
        "Card adapts to container width with a flexible header bar pairing the progress ring and title with the `Hide / Show` disclosure button.",
    )],
    performance: &[Bilingual::new(
        "仅在存在处于 `720ms` 停留窗口的步骤或圆环弹簧运动期间按需请求动画帧（`request_animation_frame`），静止状态下零后台重绘开销。",
        "Requests animation frames only while a step is within its `720ms` settle window or while the progress ring spring is in flight; zero idle redraw cost.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `onboarding-checklist.tsx`：包含 `onboarding_ordered_ids`、`onboarding_next_expanded_id`、`onboarding_strike_progress` 与 `ONBOARDING_SETTLE_SECS = 0.72` 全部状态机逻辑。",
        "Faithful port of `onboarding-checklist.tsx`, including `onboarding_ordered_ids`, `onboarding_next_expanded_id`, `onboarding_strike_progress`, and the `ONBOARDING_SETTLE_SECS = 0.72` settle state machine.",
    )],
};

pub struct OnboardingChecklistStory {
    simulate_webhook_error: bool,
    completed_count: usize,
    is_hidden: bool,
    reset_epoch: usize,
}

impl OnboardingChecklistStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            simulate_webhook_error: false,
            completed_count: 1,
            is_hidden: false,
            reset_epoch: 0,
        }
    }

    fn render_playground(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (gpui_kit::Div, gpui_kit::Div) {
        let theme = cx.arc_theme();
        let colors = theme.colors;
        let locale = cx.arc_locale();
        let is_zh = locale == arc_tokens::Locale::ZhCn;

        let sim_err = self.simulate_webhook_error;
        let epoch = self.reset_epoch;

        let checklist = OnboardingChecklist::new(
            format!("story-onboarding-checklist-{epoch}"),
            if is_zh {
                "配置生产环境工作区"
            } else {
                "Set up your production workspace"
            },
            [
                OnboardingStep::new(
                    "domain",
                    if is_zh {
                        "1. 绑定自定义域名与 TLS 证书"
                    } else {
                        "1. Connect custom domain & TLS certificate"
                    },
                )
                .description(if is_zh {
                    "将 DNS CNAME 记录指向 edge.uiarc.dev，系统将自动签发零停机边缘证书。"
                } else {
                    "Point your DNS CNAME record to edge.uiarc.dev to provision zero-downtime edge TLS."
                })
                .action_label(if is_zh {
                    "验证 DNS 解析"
                } else {
                    "Verify DNS record"
                }),
                OnboardingStep::new(
                    "tokens",
                    if is_zh {
                        "2. 同步 OKLCH 设计令牌与主题色板"
                    } else {
                        "2. Sync OKLCH design tokens & accent palette"
                    },
                )
                .description(if is_zh {
                    "导入 foundation.css 与 motion-tokens，确保桌面端与 Web 端弹簧曲线完全一致。"
                } else {
                    "Import foundation.css and motion-tokens so desktop and web spring curves match 1:1."
                })
                .action_label(if is_zh {
                    "一键同步令牌"
                } else {
                    "Sync design tokens"
                }),
                OnboardingStep::new(
                    "webhook",
                    if is_zh {
                        "3. 配置构建发布 Webhook 通知"
                    } else {
                        "3. Configure deployment webhook endpoint"
                    },
                )
                .description(if is_zh {
                    "向您的企业微信、飞书或 Slack 频道实时推送 CI/CD 构建产物与审计事件。"
                } else {
                    "Deliver real-time CI/CD build artifacts and audit events to your team channel."
                })
                .action_label(if is_zh {
                    "发送测试载荷"
                } else {
                    "Send test payload"
                })
                .on_action(move |_id, _window, _cx| {
                    if sim_err {
                        Err(SharedString::from(if is_zh {
                            "连接超时：目标 Webhook 端点返回 HTTP 503，请检查网关防火墙后重试。"
                        } else {
                            "Connection timed out: webhook endpoint returned HTTP 503. Check firewall rules and try again."
                        }))
                    } else {
                        Ok(())
                    }
                }),
                OnboardingStep::new(
                    "invite",
                    if is_zh {
                        "4. 邀请研发与设计团队成员"
                    } else {
                        "4. Invite engineering & design teammates"
                    },
                )
                .description(if is_zh {
                    "分配基于角色的访问权限（RBAC），支持共同审阅组件画廊与节点工作流。"
                } else {
                    "Assign role-based permissions to collaborate on component stories and node workflows."
                })
                .action_label(if is_zh {
                    "发送团队邀请"
                } else {
                    "Send invitations"
                }),
            ],
        )
        .done_title(if is_zh {
            "所有引导步骤已全部就绪"
        } else {
            "You’re all set"
        })
        .hide_show_labels(
            if is_zh { "收起" } else { "Hide" },
            if is_zh { "展开" } else { "Show" },
        )
        .completed_suffix(if is_zh {
            "项已完成（点击可展开复查）"
        } else {
            "completed"
        })
        .default_completed(["domain"])
        .on_completed_change(cx.listener(|this, done: &Vec<SharedString>, _window, cx| {
            this.completed_count = done.len();
            cx.notify();
        }))
        .on_hidden_change(cx.listener(|this, hidden: &bool, _window, cx| {
            this.is_hidden = *hidden;
            cx.notify();
        }));

        let controls = div()
            .w_full()
            .p(Spacing::S4)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_muted)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("onboarding-sim-err-btn")
                                    .label(if is_zh {
                                        if self.simulate_webhook_error {
                                            "第 3 步：模拟 503 报错（开启）"
                                        } else {
                                            "第 3 步：模拟 503 报错（关闭）"
                                        }
                                    } else if self.simulate_webhook_error {
                                        "Step 3: Simulate 503 Error (ON)"
                                    } else {
                                        "Step 3: Simulate 503 Error (OFF)"
                                    })
                                    .size(ButtonSize::Sm)
                                    .variant(if self.simulate_webhook_error {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.simulate_webhook_error = !this.simulate_webhook_error;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("onboarding-reset-btn")
                                    .label(if is_zh {
                                        "重置引导清单"
                                    } else {
                                        "Reset Checklist"
                                    })
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reset_epoch += 1;
                                        this.completed_count = 1;
                                        this.is_hidden = false;
                                        this.simulate_webhook_error = false;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new(
                                    "story-onboarding-progress-badge",
                                    format!("{}/4", self.completed_count),
                                )
                                .tone(if self.completed_count == 4 {
                                    BadgeTone::Success
                                } else {
                                    BadgeTone::Neutral
                                }),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(if is_zh {
                                        "提示：勾选步骤后将展示删除线并停留 720ms，随后收纳入底部已完成折叠组"
                                    } else {
                                        "Tip: Checked steps strike through and hold for 720ms before folding into the completed row"
                                    }),
                            ),
                    )
        ;

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S6)
            .child(div().w_full().max_w(px(540.0)).child(checklist));

        (controls, preview)
    }
}

impl Render for OnboardingChecklistStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (controls, preview) = self.render_playground(window, cx);
        ComponentDocPage::new(&ONBOARDING_CHECKLIST_DOC, preview).preview_controls(controls)
    }
}
