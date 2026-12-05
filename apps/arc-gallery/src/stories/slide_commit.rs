//! React Bits SlideCommit 原生展示（滑动确认胶囊）。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ColorPicker, ScrubInput, Select, SelectOption, SlideCommit, SlideCommitConfig,
    SlideCommitConfirm, Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    AnyElement, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, div, prelude::*,
};
use std::time::Duration;

const DOC: ComponentDoc = ComponentDoc {
    id: "slide-commit",
    stage: "P5",
    registry_id: "slide-commit",
    name: Bilingual::new("移动端滑动确认胶囊 Slide commit", "Slide commit"),
    description: Bilingual::new(
        "手机端「滑动确认」胶囊：把手柄拖到行程末端触发确认，异步结果期间手柄转 spinner，成功后绿色胶囊 unfurl 并停留，失败时抖动回弹并显示错误文案。与长按确认（HoldToConfirm）互补：滑动适合支付/删除等强意图操作。",
        "A mobile slide-to-confirm pill: dragging the handle to the end of travel triggers the commit; async results spin the handle, success unfurls a green pill that holds, and failure shakes home with an error label. Complements HoldToConfirm for high-intent actions like payments.",
    ),
    preview_code: r#"SlideCommit::new("pay")
    .label("滑动支付")
    .done_label("已支付")
    .error_label("支付失败")
    .on_confirm(|_, _| SlideCommitConfirm::PendingOk(Duration::from_millis(1200)))
    .on_done(|_, _| println!("paid"))"#,
    when_to_use: &[
        Bilingual::new(
            "支付、下单、删除、退出登录等需要用户主动表达意图的移动端确认操作。",
            "Mobile confirmations where the user must express intent: payments, orders, deletion, sign-out.",
        ),
        Bilingual::new(
            "异步结果需要等待（网络请求）：pending spinner、成功停留与失败抖动全部内建。",
            "Async results that take time: pending spinner, done hold and error shake are built in.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "只需要按住即可确认的场景请改用 HoldToConfirm；本组件不替代它。",
        "Use HoldToConfirm when holding is enough; this component does not replace it.",
    )],
    usage_intro: Bilingual::new(
        "通过 `SlideCommit::new(id)` 构建，`.label/.done_label/.error_label` 设置三段文案，`.config(SlideCommitConfig)` 控制几何与动效，`.on_confirm` 返回 `SlideCommitConfirm`（同步 Ok/Err 或异步 PendingOk/PendingErr）驱动状态机。",
        "Build with `SlideCommit::new(id)`, set the three labels via `.label/.done_label/.error_label`, tune geometry and motion via `.config(SlideCommitConfig)`, and drive the state machine by returning `SlideCommitConfirm` from `.on_confirm` (sync Ok/Err or async PendingOk/PendingErr).",
    ),
    usage_code: r#"use arc_ui::{SlideCommit, SlideCommitConfig, SlideCommitConfirm};
use std::time::Duration;

SlideCommit::new("pay")
    .label("Slide to pay")
    .done_label("Paid")
    .error_label("Payment failed")
    .config(SlideCommitConfig { speed: 60., ..Default::default() })
    .on_confirm(|_, _| SlideCommitConfirm::PendingOk(Duration::from_millis(1200)))
    .on_done(|_, _| println!("paid"))
    .on_error(|reason, _, _| eprintln!("declined: {reason}"))"#,
    api_props: &[
        ApiPropDoc {
            name: "label / done_label / error_label",
            ty: "SharedString",
            default: "Slide to pay / Paid / Payment failed",
            description: Bilingual::new(
                "中央提示文案（随拖拽擦除）、成功文案（对勾旁）与失败文案（danger 色）。",
                "Centered instruction (wiped by drag), done label beside the check, and error label in danger colour.",
            ),
        },
        ApiPropDoc {
            name: "on_confirm",
            ty: "Fn(&mut Window, &mut App) -> SlideCommitConfirm",
            default: "Ok",
            description: Bilingual::new(
                "到达末端时调用；Ok 直接 unfurl，Err 直接抖动，PendingOk/PendingErr 先转 spinner（最短 min_pending_ms）。",
                "Called at end of travel; Ok unfurls immediately, Err shakes home, PendingOk/PendingErr spin for at least min_pending_ms first.",
            ),
        },
        ApiPropDoc {
            name: "on_done / on_error",
            ty: "callback",
            default: "None",
            description: Bilingual::new(
                "成功 unfurl 时通知 on_done；失败把拒绝原因交给 on_error（不吞异常）。",
                "on_done fires when the done pill unfurls; on_error receives the rejection reason.",
            ),
        },
        ApiPropDoc {
            name: "config.track_color / handle_color / success_color / danger_color",
            ty: "Option<Hsla>",
            default: "theme surface_muted / foreground / success / danger",
            description: Bilingual::new(
                "轨道、手柄、成功胶囊与错误色调；示例使用 React Bits 参考配色，手柄上的前景按背景亮度自动取黑白。",
                "Track, handle, success and danger tones; the demo uses the React Bits reference palette with luminance-based ink.",
            ),
        },
        ApiPropDoc {
            name: "config.width / height / radius",
            ty: "f32 px",
            default: "280 / 56 / 28",
            description: Bilingual::new(
                "轨道尺寸与圆角；手柄圆角比轨道小 4px 保持同心，行程随宽度缩放。",
                "Track size and radius; the handle radius stays 4px smaller so the two stay concentric and travel scales with width.",
            ),
        },
        ApiPropDoc {
            name: "config.speed / return_bounce / landing_dip",
            ty: "f32 / f32 / f32",
            default: "50 / 0.38 / 0.026",
            description: Bilingual::new(
                "speed 0–100 映射弹簧刚度 260–900；return_bounce 控制回程能量；landing_dip 是成功落地时轨道下沉比例（0 关闭）。",
                "speed 0–100 maps to stiffness 260–900; return_bounce is the energy kept on the way home; landing_dip dips the track as the done pill lands (0 disables).",
            ),
        },
        ApiPropDoc {
            name: "config.hold_ms / min_pending_ms",
            ty: "f64 ms",
            default: "1500 / 300",
            description: Bilingual::new(
                "完成胶囊停留时长（0 = 保持到组件重建）；异步结果最短 pending 时长，避免 spinner 闪烁。",
                "How long the done pill stands (0 = until remount); minimum pending duration so the spinner never flickers.",
            ),
        },
        ApiPropDoc {
            name: "config.disabled",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "透明度 0.55 并忽略指针与键盘输入。",
                "Dims to opacity 0.55 and ignores pointer and keyboard input.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab",
            action: Bilingual::new(
                "聚焦胶囊手柄（slider 语义）。",
                "Focus the pill handle (slider semantics).",
            ),
        },
        KeyBindingDoc {
            key: "Right / Up / Left / Down",
            action: Bilingual::new(
                "按行程 1/10 步进；到达末端立即提交。",
                "Step by 1/10 of travel; reaching the end commits immediately.",
            ),
        },
        KeyBindingDoc {
            key: "End",
            action: Bilingual::new(
                "直接提交（键盘提交不播放落地下沉）。",
                "Commit directly (keyboard commits skip the landing dip).",
            ),
        },
        KeyBindingDoc {
            key: "Home / Escape",
            action: Bilingual::new("手柄回到起点。", "Send the handle home."),
        },
    ],
    accessibility: &[Bilingual::new(
        "手柄为 slider 语义，携带名称与百分比 aria 值；禁用时退出 Tab 序。状态文本并入可访问名称。",
        "The handle is a slider with a name and percentage aria value; disabled leaves the Tab order. Status text joins the accessible name.",
    )],
    motion: &[
        Bilingual::new(
            "拖拽即时跟手；松手回弹由 return_bounce 控制的欠阻尼弹簧驱动，负向过冲时手柄按 React squash 公式压扁保体积。成功 unfurl 为临界阻尼弹簧 + 落地下沉关键帧，失败为 450ms 七关键帧抖动 + 300ms 延迟回弹。",
            "Dragging tracks the pointer directly; release returns on an underdamped spring scaled by return_bounce, with React's squash formula preserving volume on negative overshoot. Success unfurls on a critically damped spring with landing-dip keyframes; failure shakes over seven keyframes (450ms) then springs home after 300ms.",
        ),
        Bilingual::new(
            "pending spinner 以 1s/圈旋转；减弱动画下改为静态弧 + 呼吸透明度，所有跃迁改为 200ms 内落位。",
            "The pending spinner rotates once per second; under reduced motion it swaps to a static arc with breathing opacity and all transitions snap within 200ms.",
        ),
    ],
    responsive: &[Bilingual::new(
        "宽度 160–640px 自适应，行程随宽度缩放；触屏横向平移由框架合成滚动接管，纵向滚动完整交还宿主列表。",
        "Width adapts 160–640px with travel scaling accordingly; touch pans ride synthesized scrolls horizontally while vertical scrolling passes through to the host list.",
    )],
    performance: &[Bilingual::new(
        "只在动画或交互期间出帧，静止零唤醒；spinner 弧线用折线描边绘制，无图片资源。",
        "Frames only during animation or interaction; the spinner arc is stroked from a polyline with no image assets.",
    )],
    ai_notes: &[
        Bilingual::new(
            "on_confirm 是同步签名但表达 React 的 Promise 语义：PendingOk/PendingErr 相当于返回 thenable。不要在 pending 期间重复触发；hold_ms=0 时完成态一直保持。",
            "on_confirm is synchronous but expresses React's Promise semantics: PendingOk/PendingErr stand in for thenables. Never re-trigger during pending; hold_ms=0 keeps the done state indefinitely.",
        ),
        Bilingual::new(
            "独立组件，不替换 HoldToConfirm / ConfirmMorph。与 React 版差异：悬停 1.03 膨胀省略；x.stop 后的原地冻结改为送手柄回家。",
            "Standalone component; does not replace HoldToConfirm / ConfirmMorph. Divergences from React: the 1.03 hover swell is omitted, and the frozen mid-flight handle after x.stop now springs home instead of sticking.",
        ),
    ],
};

pub struct SlideCommitStory {
    config: SlideCommitConfig,
    track: SharedString,
    handle: SharedString,
    success: SharedString,
    danger: SharedString,
    mode: SharedString,
    message: SharedString,
}

impl SlideCommitStory {
    pub fn new() -> Self {
        Self {
            config: SlideCommitConfig::default(),
            track: "#262626".into(),
            handle: "#f5f5f5".into(),
            success: "#22c55e".into(),
            danger: "#e5484d".into(),
            mode: "async".into(),
            message: "拖拽手柄到最右提交 · 键盘 End 直接提交".into(),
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

impl Render for SlideCommitStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));
        let mut c = self.config.clone();
        c.track_color = parse(&self.track);
        c.handle_color = parse(&self.handle);
        c.success_color = parse(&self.success);
        c.danger_color = parse(&self.danger);
        let mode = self.mode.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S5)
            .p(Spacing::S6)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                SlideCommit::new("sc-demo-pay")
                    .label("滑动支付 Slide to pay")
                    .done_label("已支付 Paid")
                    .error_label("支付失败 Failed")
                    .config(c.clone())
                    .on_confirm(move |_, _| match mode.as_ref() {
                        "sync" => SlideCommitConfirm::Ok,
                        "fail" => SlideCommitConfirm::Err("卡片已冻结 card frozen".into()),
                        "async_fail" => SlideCommitConfirm::PendingErr(
                            Duration::from_millis(900),
                            "超时 timeout".into(),
                        ),
                        _ => SlideCommitConfirm::PendingOk(Duration::from_millis(1100)),
                    })
                    .on_done(cx.listener(|this, _: &(), _, cx| {
                        this.message = "✓ 已支付 Paid · 1.5s 后收拢".into();
                        cx.notify();
                    }))
                    .on_error(cx.listener(|this, reason: &SharedString, _, cx| {
                        this.message = format!("✗ 支付失败：{reason}").into();
                        cx.notify();
                    })),
            )
            .child(
                SlideCommit::new("sc-demo-delete")
                    .label("滑动删除 Slide to delete")
                    .done_label("已删除 Deleted")
                    .error_label("删除失败 Failed")
                    .config(SlideCommitConfig {
                        width: 240.,
                        height: 48.,
                        radius: 24.,
                        speed: 70.,
                        return_bounce: 0.2,
                        track_color: parse("#3f1d21"),
                        handle_color: parse("#fda4af"),
                        success_color: parse("#e5484d"),
                        danger_color: parse("#e5484d"),
                        ..Default::default()
                    })
                    .on_confirm(|_, _| SlideCommitConfirm::Ok)
                    .on_done(cx.listener(|this, _: &(), _, cx| {
                        this.message = "✓ 已删除 Deleted".into();
                        cx.notify();
                    })),
            )
            .child(
                SlideCommit::new("sc-demo-disabled")
                    .label("滑动手势已禁用 Disabled")
                    .done_label("已确认 Done")
                    .error_label("失败 Failed")
                    .config(SlideCommitConfig {
                        width: 240.,
                        height: 48.,
                        radius: 24.,
                        disabled: true,
                        ..Default::default()
                    }),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );

        macro_rules! num {
            ($f:ident, $label:literal, $lo:expr, $hi:expr, $step:expr, $precision:expr, $unit:literal) => {
                cell(
                    ScrubInput::new(concat!("sc-", stringify!($f)), $label)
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
            ($f:ident, $label:literal) => {
                cell(
                    ColorPicker::new(concat!("sc-", stringify!($f)))
                        .label($label)
                        .value(self.$f.clone())
                        .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.$f = v.clone();
                            cx.notify();
                        })),
                )
            };
        }
        let mode = Select::new("sc-mode", "on_confirm")
            .options([
                SelectOption::new("sync", "同步成功 Sync OK"),
                SelectOption::new("async", "异步 1.1s Async OK"),
                SelectOption::new("fail", "同步失败 Sync Err"),
                SelectOption::new("async_fail", "异步失败 0.9s Async Err"),
            ])
            .value(self.mode.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.mode = v.clone();
                this.message = "配置已更新 · 重新滑动查看结果".into();
                cx.notify();
            }));
        let panel = div()
            .id("slide-commit-panel")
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
                num!(width, "Width", 160., 640., 4., 0, "px"),
                num!(height, "Height", 40., 120., 1., 0, "px"),
            ]))
            .child(row(vec![
                num!(radius, "Radius", 0., 60., 1., 0, "px"),
                num!(speed, "Speed", 0., 100., 5., 0, ""),
                num!(return_bounce, "Return Bounce", 0., 0.5, 0.02, 2, ""),
            ]))
            .child(row(vec![
                num!(landing_dip, "Landing Dip", 0., 0.2, 0.005, 3, ""),
                cell(
                    ScrubInput::new("sc-hold", "Hold")
                        .value(self.config.hold_ms)
                        .min(0.)
                        .max(5000.)
                        .step(100.)
                        .precision(0)
                        .unit("ms")
                        .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                            this.config.hold_ms = *v;
                            cx.notify();
                        })),
                ),
                cell(
                    Switch::new("sc-disabled")
                        .label("Disabled")
                        .checked(self.config.disabled)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.config.disabled = *v;
                            cx.notify();
                        })),
                ),
            ]))
            .child(row(vec![
                color!(track, "Track"),
                color!(handle, "Handle"),
                color!(success, "Success"),
            ]))
            .child(row(vec![color!(danger, "Danger")]))
            .child(
                Button::new("sc-reset")
                    .label("Reset config")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.config = SlideCommitConfig::default();
                        this.track = "#262626".into();
                        this.handle = "#f5f5f5".into();
                        this.success = "#22c55e".into();
                        this.danger = "#e5484d".into();
                        this.message = "已恢复默认配置".into();
                        cx.notify();
                    })),
            );
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
