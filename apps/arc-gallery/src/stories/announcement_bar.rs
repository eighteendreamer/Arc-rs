//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `announcement-bar`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography};
use arc_ui::{
    Announcement, AnnouncementAction, AnnouncementBar, AnnouncementBarTone, AnnouncementCountdown,
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, clear_announcement_dismissal,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ANNOUNCEMENT_BAR_DOC: ComponentDoc = ComponentDoc {
    id: "announcement-bar",
    stage: "P5",
    registry_id: "announcement-bar",
    name: Bilingual::new("顶部公告栏 Announcement bar", "Announcement bar"),
    description: Bilingual::new(
        "置顶于页面或应用窗口顶部的纤细公告横幅：支持多条公告按设定的间隔（默认 `6.0s`）自动垂直轮播（下一条自下升入、上一条反向切换），内置 `20x20` 环形进度时钟（`r=8`）直观展示剩余轮播时间并在鼠标悬停或暂停点击时无缝停驻；每条公告均可附带实时秒级倒计时（`AnnouncementCountdown`）与带箭头行动按钮（`AnnouncementAction`），提供 `Neutral` 与 `Inverted` 两种反色表面，并支持按活动 `storage_id` 持久化记住用户关闭状态。",
        "A slim top-of-page announcement banner that rotates multiple messages vertically with a live `20x20` circular progress ring (`r=8`) that pauses on hover or user toggle; each message supports an optional inline countdown timer (`AnnouncementCountdown`) and call-to-action button (`AnnouncementAction`), ships in `Neutral` and `Inverted` tones, and remembers dismissal per campaign `storage_id` (`clear_announcement_dismissal`).",
    ),
    preview_code: r#"AnnouncementBar::new(
    "top-banner",
    [
        Announcement::new("v2", "Arc-rs 1.0 release candidate is live with 93 native GPUI components.")
            .action(AnnouncementAction::new("Read release notes")),
        Announcement::new("sale", "Early-access Pro workspace license")
            .countdown(AnnouncementCountdown::from_remaining_secs(86400.0 * 2.0 + 3600.0 * 4.0).label("Ends in"))
            .action(AnnouncementAction::new("Claim offer")),
    ],
)
.tone(AnnouncementBarTone::Inverted)
.controls(true)
.interval_secs(6.0)"#,
    when_to_use: &[
        Bilingual::new(
            "全站或桌面应用顶部的新版本发布通知、系统维护窗口预告、限时促销倒计时或多条简短运营公告轮播。",
            "Top-of-page release announcements, scheduled maintenance notices, time-limited offers with a countdown, or short rotating updates.",
        ),
        Bilingual::new(
            "用户可随时手动关闭且同一活动 ID（`storage_id`）不应在同一会话内反复打扰的场景。",
            "Dismissible campaigns where closing once should stay dismissed under a campaign `storage_id` until a new campaign ships.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "表单校验错误或页面局部块级告警请使用 `Alert`；操作完成后的瞬时反馈提示请使用 `Toast` / `ToastStack`。",
        "Use `Alert` for inline form or section warnings, and `Toast` / `ToastStack` for transient action feedback.",
    )],
    usage_intro: Bilingual::new(
        "通过 `AnnouncementBar::new(id, messages)` 传入一条或多条 `Announcement`，使用 `.tone(AnnouncementBarTone::Inverted)` 切换反色强调横幅，`.controls(true)` 开启上下条切换与环形暂停时钟，`.storage_id(\"campaign-id\")` 记住关闭状态。",
        "Build with `AnnouncementBar::new(id, messages)`. Toggle `.tone(AnnouncementBarTone::Inverted)` for high-contrast banners, `.controls(true)` for prev/pause-ring/next controls, and `.storage_id(\"campaign-id\")` to remember dismissal.",
    ),
    usage_code: r#"use arc_ui::{
    Announcement, AnnouncementAction, AnnouncementBar, AnnouncementBarTone,
    AnnouncementCountdown,
};

AnnouncementBar::new(
    "release-banner",
    [
        Announcement::new("rc1", "New node flow canvas now supports 1,000+ nodes at 120 FPS.")
            .action(AnnouncementAction::new("Explore Flow")),
        Announcement::new("conf", "Arc Desktop Summit keynote")
            .countdown(AnnouncementCountdown::from_remaining_secs(7200.0).label("Starts in"))
            .action(AnnouncementAction::new("Reserve seat")),
    ],
)
.storage_id("arc-rc1-2026")
.tone(AnnouncementBarTone::Neutral)
.controls(true)
.auto_play(true)
.interval_secs(5.0)"#,
    api_props: &[
        ApiPropDoc {
            name: "messages",
            ty: "Vec<Announcement>",
            default: "required",
            description: Bilingual::new(
                "公告条目列表（包含 `id`、`message`、可选 `action` 与 `countdown`）。",
                "List of rotating announcements (`id`, `message`, optional `action` and `countdown`).",
            ),
        },
        ApiPropDoc {
            name: "tone",
            ty: "AnnouncementBarTone",
            default: "Neutral",
            description: Bilingual::new(
                "横幅表面配色：`Neutral`（浅底边框）或 `Inverted`（深色反白高对比度）。",
                "Surface tone: `Neutral` (muted surface with bottom border) or `Inverted` (high-contrast foreground fill).",
            ),
        },
        ApiPropDoc {
            name: "controls / auto_play / interval_secs",
            ty: "bool / bool / f64",
            default: "false / true / 6.0",
            description: Bilingual::new(
                "是否显示上一条/环形暂停时钟/下一条控制组，以及自动轮播开关与每条停留秒数。",
                "Controls visibility of prev/pause-ring/next buttons, automatic rotation, and dwell interval in seconds.",
            ),
        },
        ApiPropDoc {
            name: "dismissible / storage_id",
            ty: "bool / Option<SharedString>",
            default: "true / None",
            description: Bilingual::new(
                "是否显示关闭按钮，以及可选的活动持久化键（可通过 `clear_announcement_dismissal` 重置）。",
                "Whether the dismiss button is shown and an optional campaign key remembered across renders (`clear_announcement_dismissal`).",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowLeft",
            action: Bilingual::new(
                "切换到上一条公告并重置自动轮播环形进度时钟。",
                "Switches to the previous announcement and resets the rotation progress ring.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowDown / ArrowRight",
            action: Bilingual::new(
                "切换到下一条公告并重置自动轮播环形进度时钟。",
                "Switches to the next announcement and resets the rotation progress ring.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "横幅容器声明 `Role::Region`，自动轮播会在鼠标悬停、手动暂停或系统开启 `prefers-reduced-motion` 时立即停止，避免干扰阅读。",
            "Exposes `Role::Region` and automatically pauses rotation on pointer hover, manual pause toggle, or `prefers-reduced-motion`.",
        ),
        Bilingual::new(
            "左右两侧使用与右侧控制按钮组等宽的镜像占位列，确保公告文案始终在页面视觉中心对齐。",
            "Balances the right-side controls cluster with an equal-width leading mirror spacer so messages remain optically centered.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "环形倒计时进度条（`r=8`，`20x20` 画布）以线性时间步进至满圆后触发下一条垂直滑入（`slide_y` 自下而上），关闭时通过 `motion.spring.smooth` 平滑淡出收起。",
            "The `20x20` (`r=8`) progress ring advances linearly until full, triggering a vertical directional slide for the next message; dismissal collapses smoothly via `motion.spring.smooth`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "内容区采用 `flex_wrap` 弹性换行布局，窄视口下公告正文、倒计时与 CTA 按钮自动折行且不挤压右侧操作按钮。",
        "Message body, countdown, and CTA wrap gracefully on narrow viewports without crowding the trailing control cluster.",
    )],
    performance: &[Bilingual::new(
        "自动轮播停止且当前公告不含活动倒计时时，不请求后台动画帧；仅在轮播进行、倒计时跳动或关闭弹簧运行期间按需驱动重绘。",
        "Zero idle redraws when rotation is paused and no live countdown is active; animation frames run only during active timers or collapse springs.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `announcement-bar.tsx`：包含 `announcement_countdown_parts`、`format_announcement_countdown`、`announcement_wrap_index` 与 `clear_announcement_dismissal` 活动持久化接口。",
        "Faithful port of `announcement-bar.tsx`, exporting `announcement_countdown_parts`, `format_announcement_countdown`, `announcement_wrap_index`, and `clear_announcement_dismissal`.",
    )],
};

pub struct AnnouncementBarStory {
    tone: AnnouncementBarTone,
    controls: bool,
    auto_play: bool,
    bar_open: bool,
    active_index: usize,
    last_event: SharedString,
    countdown_target_secs: f64,
}

impl AnnouncementBarStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        Self {
            tone: AnnouncementBarTone::Inverted,
            controls: true,
            auto_play: true,
            bar_open: true,
            active_index: 0,
            last_event: "—".into(),
            countdown_target_secs: now + 2.0 * 86_400.0 + 4.0 * 3_600.0 + 18.0 * 60.0 + 42.0,
        }
    }

    fn render_playground(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Div {
        let theme = cx.arc_theme();
        let colors = theme.colors;
        let locale = cx.arc_locale();
        let is_zh = locale == Locale::ZhCn;

        let target_epoch = self.countdown_target_secs;
        let messages = vec![
            Announcement::new(
                "release",
                if is_zh {
                    "Arc-rs 现已包含 P1–P5 全套 93 个原生 GPUI 组件与高性能节点工作流画布"
                } else {
                    "Arc-rs now ships 93 native GPUI components across P1–P5 plus the Node Flow canvas"
                },
            )
            .action(AnnouncementAction::new(if is_zh {
                "查看更新日志"
            } else {
                "Read changelog"
            })),
            Announcement::new(
                "summit",
                if is_zh {
                    "2026 早鸟专业版工作区授权限时优惠"
                } else {
                    "Early-access Pro workspace license offer"
                },
            )
            .countdown(
                AnnouncementCountdown::from_epoch_secs(target_epoch).label(if is_zh {
                    "距结束"
                } else {
                    "Ends in"
                }),
            )
            .action(AnnouncementAction::new(if is_zh {
                "立即领取"
            } else {
                "Claim offer"
            })),
            Announcement::new(
                "motion",
                if is_zh {
                    "提示：点击右上角“慢放 0.25x”可微距观察环形时钟与垂直轮播过渡"
                } else {
                    "Tip: Enable Slow-Mo 0.25x in the toolbar to inspect the timer ring and slide transition"
                },
            )
            .action(AnnouncementAction::new(if is_zh {
                "了解物理动效"
            } else {
                "Explore motion"
            })),
        ];

        let bar = AnnouncementBar::new("story-announcement-bar-main", messages)
            .storage_id("story-announcement-demo")
            .open(self.bar_open)
            .tone(self.tone)
            .controls(self.controls)
            .auto_play(self.auto_play)
            .interval_secs(5.0)
            .rounded_top(Radii::PANEL)
            .on_open_change(cx.listener(|this, open: &bool, _window, cx| {
                this.bar_open = *open;
                this.last_event = if *open { "Opened" } else { "Dismissed" }.into();
                cx.notify();
            }))
            .on_index_change(cx.listener(|this, idx: &usize, _window, cx| {
                this.active_index = *idx;
                cx.notify();
            }))
            .on_action(cx.listener(|this, ann: &Announcement, _window, cx| {
                this.last_event = format!("CTA clicked: {}", ann.id).into();
                cx.notify();
            }));

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(
                div()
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
                                Button::new("story-ann-tone-btn")
                                    .label(match self.tone {
                                        AnnouncementBarTone::Neutral => {
                                            locale.text("风格：浅色 Neutral", "Tone: Neutral")
                                        }
                                        AnnouncementBarTone::Inverted => {
                                            locale.text("风格：反色 Inverted", "Tone: Inverted")
                                        }
                                    })
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.tone = match this.tone {
                                            AnnouncementBarTone::Neutral => {
                                                AnnouncementBarTone::Inverted
                                            }
                                            AnnouncementBarTone::Inverted => {
                                                AnnouncementBarTone::Neutral
                                            }
                                        };
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-ann-controls-btn")
                                    .label(if self.controls {
                                        locale.text("轮播控制组：开", "Controls: ON")
                                    } else {
                                        locale.text("轮播控制组：关", "Controls: OFF")
                                    })
                                    .size(ButtonSize::Sm)
                                    .variant(if self.controls {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.controls = !this.controls;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-ann-reopen-btn")
                                    .label(locale.text("重新显示横幅", "Restore Banner"))
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        clear_announcement_dismissal("story-announcement-demo");
                                        this.bar_open = true;
                                        this.last_event = "Restored".into();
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
                                    "story-ann-slide-badge",
                                    format!("Slide {}/3", self.active_index + 1),
                                )
                                .tone(BadgeTone::Neutral),
                            )
                            .child(
                                Badge::new("story-ann-event-badge", self.last_event.clone())
                                    .tone(BadgeTone::Info),
                            ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(bar)
                    .child(
                        div()
                            .w_full()
                            .p(Spacing::S6)
                            .flex()
                            .flex_col()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_BASE)
                                    .text_color(colors.foreground)
                                    .child(locale.text(
                                        "模拟页面正文区域（关闭顶部横幅后下方内容平滑上移）",
                                        "Simulated page content (eases up smoothly when the bar is dismissed)",
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .text_color(colors.text_muted)
                                    .child(locale.text(
                                        "将鼠标移入公告栏可自动暂停环形倒计时，移出后从原进度继续计时；点击右侧上下箭头可立即切换公告。",
                                        "Hover the banner to pause the progress ring in place; move out to resume from where it stopped.",
                                    )),
                            ),
                    ),
            )
    }
}

impl Render for AnnouncementBarStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let playground = self.render_playground(window, cx);
        ComponentDocPage::new(&ANNOUNCEMENT_BAR_DOC, playground)
    }
}
