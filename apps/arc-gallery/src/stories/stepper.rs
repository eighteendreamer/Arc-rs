//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `stepper`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Stepper, StepperDetails,
    StepperOrientation, StepperStep,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const STEPPER_DOC: ComponentDoc = ComponentDoc {
    id: "stepper",
    stage: "P5",
    registry_id: "stepper",
    name: Bilingual::new("步骤指示器 Stepper", "Stepper"),
    description: Bilingual::new(
        "适用于新用户引导（Onboarding）、结账付款与多阶段部署流程的步骤进度指示器：支持水平（`Horizontal`）与垂直（`Vertical`）两种排列方向；当跨越多步跳转时，连接线按 `45ms`（`STEPPER_LINE_STAGGER_SECS`）依次级联填充或回退，并在进度抵达目标节点后延迟绽放当前步骤的 `4px` 光晕环（`stepper_ring_delay`）；已完成节点自动手绘写出对勾轨迹（`M5.5 12.5 l4.25 4.25 L18.5 8`），报错节点切换为感叹号告警标记并以红色文案替代描述；传入 `on_step_select` 后支持点击或方向键回跳任意已完成步骤。",
        "A steps indicator for onboarding, checkout, and multi-stage setup flows: supports `Horizontal` and `Vertical` orientations; jumping across multiple steps fills or drains connectors in a `45ms` cascade (`STEPPER_LINE_STAGGER_SECS`) before blooming the `4px` halo ring (`stepper_ring_delay`) behind the new active disc; completed markers draw a checkmark stroke, error steps morph into an exclamation alert, and passing `on_step_select` makes completed steps navigable via pointer or arrow keys.",
    ),
    preview_code: r#"Stepper::new(
    "deploy-stepper",
    [
        StepperStep::new("workspace", "Workspace").description("Region & cluster quota"),
        StepperStep::new("secrets", "Secrets & TLS").description("mTLS certificates verified"),
        StepperStep::new("migrations", "Schema migration").description("Zero-downtime DDL check"),
        StepperStep::new("rollout", "Canary rollout").description("10% -> 50% -> 100% traffic"),
    ],
    current_step,
)
.orientation(StepperOrientation::Horizontal)
.on_step_select(cx.listener(|this, index: &usize, _, cx| {
    this.current_step = *index;
    cx.notify();
}))"#,
    when_to_use: &[
        Bilingual::new(
            "包含 3～6 个有明确先后顺序的向导、工作空间初始化、云服务开通或订单结算流程，需要让用户一眼看清“已完成、当前所在、剩余步骤”。",
            "3–6 ordered stages in onboarding, workspace provisioning, or checkout where users need clear visibility into completed, active, and upcoming steps.",
        ),
        Bilingual::new(
            "允许用户随时点击回退到先前已完成的步骤修改配置，同时锁定尚未到达的未来步骤。",
            "Allowing people to revisit and edit previously completed steps while keeping upcoming steps locked.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "步骤之间无先后依赖的平级视图切换请使用 `Tabs` 或 `SegmentedControl`；展示页面层级路径请使用 `Breadcrumb`。",
        "For non-sequential peer views use `Tabs` or `SegmentedControl`; for hierarchical location paths use `Breadcrumb`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Stepper::new(id, steps, current)` 传入步骤列表与当前进行中的索引（当 `current == steps.len()` 时代表全流程完成）；某个步骤出错时可在 `StepperStep` 上调用 `.error(\"...\")` 标记告警态；通过 `.on_step_select(...)` 开启已完成步骤点击与键盘回跳。",
        "Construct with `Stepper::new(id, steps, current)` (setting `current == steps.len()` marks every step complete). Call `.error(\"...\")` on any `StepperStep` to surface a failure state, and wire `.on_step_select(...)` to allow revisiting completed steps.",
    ),
    usage_code: r#"use arc_ui::{Stepper, StepperDetails, StepperOrientation, StepperStep};

let steps = [
    StepperStep::new("account", "Account").description("Work email & SSO"),
    StepperStep::new("billing", "Billing").description("Card & tax ID"),
    StepperStep::new("verify", "Verification").error("Webhook signature timed out"),
    StepperStep::new("launch", "Launch").description("Ready for production"),
];

Stepper::new("setup-stepper", steps, 2)
    .orientation(StepperOrientation::Vertical)
    .details(StepperDetails::All)
    .on_step_select(|index, _window, _cx| {})"#,
    api_props: &[
        ApiPropDoc {
            name: "steps",
            ty: "Vec<StepperStep>",
            default: "required",
            description: Bilingual::new(
                "步骤数组，每项包含唯一 `id`、`label` 标题、可选 `description` 说明与可选 `error` 报错信息。",
                "Ordered step definitions (`id`, `label`, optional `description`, and optional `error`).",
            ),
        },
        ApiPropDoc {
            name: "current",
            ty: "usize",
            default: "required",
            description: Bilingual::new(
                "当前正在进行的步骤索引（`0..steps.len()`）；设为 `steps.len()` 时标志全部步骤均已完成。",
                "Zero-based index of the step in progress; set to `steps.len()` once every step is complete.",
            ),
        },
        ApiPropDoc {
            name: "orientation",
            ty: "StepperOrientation",
            default: "StepperOrientation::Horizontal",
            description: Bilingual::new(
                "布局方向：`Horizontal`（水平等分列 + 顶部连接轨道）或 `Vertical`（垂直堆叠 + 左侧连接线）。",
                "Layout axis: `Horizontal` or `Vertical`.",
            ),
        },
        ApiPropDoc {
            name: "details",
            ty: "StepperDetails",
            default: "StepperDetails::All",
            description: Bilingual::new(
                "描述文案展示策略：`All` 显示所有步骤的描述，`Current` 仅显示当前步骤的描述（错误文案始终显示）。",
                "`All` shows every step's description; `Current` shows only the active step's description (errors always show).",
            ),
        },
        ApiPropDoc {
            name: "compact",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "紧凑标记模式：仅渲染圆盘与连接线，水平模式下在底部汇总展示当前步骤标题与描述。",
                "Compact markers-only layout; horizontal steppers render a shared caption underneath for the active step.",
            ),
        },
        ApiPropDoc {
            name: "on_step_select",
            ty: "Fn(&usize, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击或用键盘确认某个已完成步骤（`index < current`）时触发；不传时为只读进度指示器。",
                "Called with the index of a completed step (`index < current`) when chosen; omit for a read-only indicator.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowUp",
            action: Bilingual::new(
                "在可交互模式下向前回溯聚焦已完成的步骤。",
                "Moves focus backward across reachable steps when interactive.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowRight / ArrowDown",
            action: Bilingual::new(
                "在可交互模式下向后移动焦点（最远至当前步骤）。",
                "Moves focus forward up to the current active step.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "直接跳转到第 1 步或当前正在进行的步骤。",
                "Jumps directly to the first step or the current active step.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "触发 `on_step_select` 跳转到当前聚焦的已完成步骤。",
                "Invokes `on_step_select` for the focused completed step.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "每个步骤节点通过圆盘形状/颜色、内部符号（数字 vs 手绘对勾 vs 感叹号）以及外圈 `4px` 光晕环三重视觉线索区分状态，绝不单靠颜色传递进度。",
            "Step states combine disc fill/border, inner glyph (number vs drawn checkmark vs exclamation mark), and a `4px` halo ring so status never relies on color alone.",
        ),
        Bilingual::new(
            "遵循 `prefers-reduced-motion`：开启减弱动画时跳过级联延迟、连接线弹簧与描边动画，直接呈现终态。",
            "Honors `prefers-reduced-motion` by zeroing cascade delays, connector springs, and stroke drawing.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "级联连接线（Cascading Connectors）：跨越多步前进或后退时，各段连接线按 `45ms`（`STEPPER_LINE_STAGGER_SECS`）依次触发 `motion.spring.smooth` 填充或排空。",
            "Cascading connectors: jumping across multiple steps staggers each connector by `45ms` (`STEPPER_LINE_STAGGER_SECS`) along `motion.spring.smooth`.",
        ),
        Bilingual::new(
            "抵达光晕环（Arrival Halo Ring）：新当前步骤的 `4px` 强调色光晕环在连接线抵达后（`stepper_ring_delay`）才从圆盘背后绽放，引导视线落位。",
            "Arrival halo ring: the active step's `4px` halo ring waits for the incoming connector cascade (`stepper_ring_delay`) before blooming out from behind the disc.",
        ),
        Bilingual::new(
            "自绘对勾与告警叹号（Drawn Glyph）：完成态对勾与错误态感叹号先以 `0.5 -> 1.0` 弹出，随后在 `40ms` 延迟后沿 `ease.enter` 描边写出。",
            "Self-drawing glyph: completed checkmarks and error exclamation marks pop from `0.5 -> 1.0` and draw their stroke along `ease.enter` after a `40ms` lead-in.",
        ),
    ],
    responsive: &[Bilingual::new(
        "水平模式（`Horizontal`）自适应容器全宽等分轨道，窄空间可开启 `.compact(true)` 折叠为单行标记 + 底部共享说明，或切换为 `.orientation(StepperOrientation::Vertical)`。",
        "Horizontal steppers flex evenly across container width; enable `.compact(true)` for narrow toolbars or switch to `StepperOrientation::Vertical`.",
    )],
    performance: &[Bilingual::new(
        "仅在步骤切换后的弹簧与描边过渡窗口（约 `450ms`）内请求动画帧，静止时零重绘消耗。",
        "Requests animation frames only during the ~`450ms` transition window after a step change; zero idle redraw cost.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/stepper/stepper.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/stepper/stepper.tsx` & `.module.css`.",
    )],
};

pub struct StepperStory {
    current: usize,
    simulate_error: bool,
    compact: bool,
    last_event_zh: SharedString,
    last_event_en: SharedString,
}

impl StepperStory {
    pub fn new() -> Self {
        Self {
            current: 1,
            simulate_error: false,
            compact: false,
            last_event_zh: SharedString::from(
                "点击「下一步 / 跳至完成」或直接点击已完成的蓝色对勾节点体验级联连接线与光晕环",
            ),
            last_event_en: SharedString::from(
                "Click Next / Complete All or click any completed checkmark disc to see the cascading connector fill and arrival halo",
            ),
        }
    }

    fn build_steps(&self, locale: arc_tokens::Locale) -> Vec<StepperStep> {
        let mut s2 = StepperStep::new("migrations", locale.text("数据库迁移", "Schema migration"))
            .description(locale.text(
                "零停机 DDL 预检与回滚快照",
                "Zero-downtime DDL check & snapshot",
            ));
        if self.simulate_error {
            s2 = s2.error(locale.text(
                "迁移脚本 #042 外键锁等待超时（ERR_LOCK_TIMEOUT）",
                "Migration #042 foreign-key lock timed out (ERR_LOCK_TIMEOUT)",
            ));
        }

        vec![
            StepperStep::new("workspace", locale.text("集群配额", "Cluster quota")).description(
                locale.text(
                    "ap-singapore · 16 vCPU 已就绪",
                    "ap-singapore · 16 vCPU ready",
                ),
            ),
            StepperStep::new("secrets", locale.text("密钥与证书", "Secrets & mTLS")).description(
                locale.text("签发边缘节点 TLS 1.3 证书", "Issue edge node TLS 1.3 certs"),
            ),
            s2,
            StepperStep::new("rollout", locale.text("金丝雀放量", "Canary rollout")).description(
                locale.text(
                    "10% -> 50% -> 100% 流量切换",
                    "10% -> 50% -> 100% traffic shift",
                ),
            ),
        ]
    }
}

impl Render for StepperStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let steps_h = self.build_steps(locale);
        let steps_v = self.build_steps(locale);
        let step_count = steps_h.len();

        let status_text = match locale {
            arc_tokens::Locale::ZhCn => self.last_event_zh.clone(),
            arc_tokens::Locale::EnUs => self.last_event_en.clone(),
        };

        let progress_badge = match locale {
            arc_tokens::Locale::ZhCn => {
                if self.current >= step_count {
                    SharedString::from("全部 4 步已完成")
                } else {
                    SharedString::from(format!("当前：第 {} / {} 步", self.current + 1, step_count))
                }
            }
            arc_tokens::Locale::EnUs => {
                if self.current >= step_count {
                    SharedString::from("All 4 steps complete")
                } else {
                    SharedString::from(format!("Step {} of {}", self.current + 1, step_count))
                }
            }
        };

        let controls = div()
            .w_full()
            .max_w(px(720.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            // Toolbar
            .child(
                div()
                    .w_full()
                    .px(Spacing::S3)
                    .py(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Badge::new("story-stepper-badge", progress_badge).tone(
                                    if self.simulate_error {
                                        BadgeTone::Danger
                                    } else if self.current >= step_count {
                                        BadgeTone::Success
                                    } else {
                                        BadgeTone::Info
                                    },
                                ),
                            )
                            .child(
                                Button::new("story-stepper-prev")
                                    .label(locale.text("上一步", "Back"))
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .disabled(self.current == 0)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.current = this.current.saturating_sub(1);
                                        this.last_event_zh = SharedString::from(format!(
                                            "回退至第 {} 步",
                                            this.current + 1
                                        ));
                                        this.last_event_en = SharedString::from(format!(
                                            "Moved back to step {}",
                                            this.current + 1
                                        ));
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-stepper-next")
                                    .label(locale.text("下一步", "Next step"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .disabled(self.current >= step_count)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.current = (this.current + 1).min(step_count);
                                        this.last_event_zh = if this.current >= step_count {
                                            SharedString::from("全部部署步骤已完成！")
                                        } else {
                                            SharedString::from(format!(
                                                "推进至第 {} 步",
                                                this.current + 1
                                            ))
                                        };
                                        this.last_event_en = if this.current >= step_count {
                                            SharedString::from("All deployment steps completed!")
                                        } else {
                                            SharedString::from(format!(
                                                "Advanced to step {}",
                                                this.current + 1
                                            ))
                                        };
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-stepper-complete-all")
                                    .label(locale.text("跳至全部完成", "Complete all"))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.current = step_count;
                                        this.last_event_zh = SharedString::from(
                                            "跨步级联填充至全部完成（45ms 错峰连接线）",
                                        );
                                        this.last_event_en = SharedString::from(
                                            "Cascaded across all connectors to completion (45ms stagger)",
                                        );
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-stepper-toggle-err")
                                    .label(if self.simulate_error {
                                        locale.text("清除第 3 步错误", "Clear step 3 error")
                                    } else {
                                        locale.text("模拟第 3 步失败", "Simulate step 3 error")
                                    })
                                    .variant(if self.simulate_error {
                                        ButtonVariant::Danger
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.simulate_error = !this.simulate_error;
                                        if this.simulate_error && this.current < 2 {
                                            this.current = 2;
                                        }
                                        this.last_event_zh = if this.simulate_error {
                                            SharedString::from("第 3 步「数据库迁移」进入告警态")
                                        } else {
                                            SharedString::from("已解除第 3 步告警态")
                                        };
                                        this.last_event_en = if this.simulate_error {
                                            SharedString::from(
                                                "Step 3 'Schema migration' entered Error state",
                                            )
                                        } else {
                                            SharedString::from("Cleared Step 3 error state")
                                        };
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-stepper-toggle-compact")
                                    .label(if self.compact {
                                        locale.text("显示全部标签", "Full labels")
                                    } else {
                                        locale.text("紧凑模式 Compact", "Compact mode")
                                    })
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.compact = !this.compact;
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        let preview = div()
            .w_full()
            .max_w(px(720.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            // Card 1: Horizontal Stepper
            .child(
                div()
                    .w_full()
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_semibold()
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "水平步骤指示器（Horizontal · 点击已完成节点可回跳）",
                                "Horizontal Stepper (click any completed disc to revisit)",
                            )),
                    )
                    .child(
                        Stepper::new("story-stepper-horizontal", steps_h, self.current)
                            .orientation(StepperOrientation::Horizontal)
                            .compact(self.compact)
                            .complete_label(locale.text(
                                "所有生产环境发布步骤已完成",
                                "All production rollout steps complete",
                            ))
                            .on_step_select(cx.listener(|this, index: &usize, _, cx| {
                                this.current = *index;
                                this.last_event_zh = SharedString::from(format!(
                                    "点击回跳至已完成步骤 #{}",
                                    index + 1
                                ));
                                this.last_event_en = SharedString::from(format!(
                                    "Revisited completed step #{}",
                                    index + 1
                                ));
                                cx.notify();
                            })),
                    ),
            )
            // Card 2: Vertical Stepper
            .child(
                div()
                    .w_full()
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .font_semibold()
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "垂直步骤指示器（Vertical · 同步联动进度）",
                                "Vertical Stepper (synchronized with current step)",
                            )),
                    )
                    .child(
                        Stepper::new("story-stepper-vertical", steps_v, self.current)
                            .orientation(StepperOrientation::Vertical)
                            .details(StepperDetails::All)
                            .compact(self.compact)
                            .on_step_select(cx.listener(|this, index: &usize, _, cx| {
                                this.current = *index;
                                this.last_event_zh = SharedString::from(format!(
                                    "从垂直步骤条回跳至步骤 #{}",
                                    index + 1
                                ));
                                this.last_event_en = SharedString::from(format!(
                                    "Revisited step #{} from vertical stepper",
                                    index + 1
                                ));
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(status_text),
            );

        ComponentDocPage::new(&STEPPER_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
