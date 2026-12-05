//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `countdown`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Countdown, CountdownUnit, CountdownVariant,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const COUNTDOWN_DOC: ComponentDoc = ComponentDoc {
    id: "countdown",
    stage: "P5",
    registry_id: "countdown",
    name: Bilingual::new("倒计时牌 Countdown", "Countdown"),
    description: Bilingual::new(
        "适用于发布会开场、限时活动截止与维护窗口的倒计时组件：支持 `Days / Hours / Minutes / Seconds` 任意子集组合（最大单位自动吸收溢出值，例如省去 `Days` 时 `Hours` 可超过 `24`）；每位数字运行在按列定制模数的最短路径滚轮上（`countdown_wheel_bases`：分/秒十位采用 `6` 进制滚轮、时十位采用 `3` 进制滚轮），使 `00 -> 59` 或 `00 -> 23` 的跨界借位仅需向下单步滚动而非跨越整圈；提供大字陈列版（`Large`）与 `32px` 紧凑胶囊版（`Compact`），归零时自动变形为带 `2.0s` 脉冲绿点的完成标识并触发 `on_complete`。",
        "A countdown timer for launches, live events, and deadlines: splits remaining seconds across any subset of `Days / Hours / Minutes / Seconds` (the largest unit absorbs overflow); each column turns on a shortest-path modular wheel (`countdown_wheel_bases`: base `6` for minute/second tens, base `3` for hour tens, base `10` for ones) so wraps like `00 -> 59` step cleanly in one tick; supports `Large` display digits and a `32px` `Compact` pill that morphs into `complete_label` with a pulsing green live indicator at zero.",
    ),
    preview_code: r#"// 1. Large display countdown (Days : Hours : Minutes : Seconds)
Countdown::new("keynote-countdown", 93_784)
    .variant(CountdownVariant::Large)
    .complete_label("Keynote is live")

// 2. Compact pill countdown for banners & table cells
Countdown::new("flash-sale-pill", 5)
    .variant(CountdownVariant::Compact)
    .units([CountdownUnit::Minutes, CountdownUnit::Seconds])
    .complete_label("Live now")
    .on_complete(|_, _window, _cx| {})"#,
    when_to_use: &[
        Bilingual::new(
            "产品发布会主页、直播开场、黑客松提交截止或工单 SLA 剩余时长等人们共同等待的固定时刻。",
            "Fixed moments people wait for together: product keynotes, livestreams, hackathon submission deadlines, or SLA timers.",
        ),
        Bilingual::new(
            "需要在顶部公告栏（`AnnouncementBar`）或表格行内嵌入单行倒计时胶囊（`CountdownVariant::Compact`），并在倒计时结束时无缝切换为“直播中 / 已上线”状态徽章。",
            "Inline banners or table cells (`CountdownVariant::Compact`) that need to morph smoothly into a 'Live now' badge once time expires.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "按钮二次确认的短促几秒圆环排空请使用 `ConfirmMorph`（`ConfirmMorphMode::Countdown`）；不定期后台任务的耗时预估请使用 `Progress`。",
        "For a few-second cancelable confirmation ring inside a button use `ConfirmMorph` (`ConfirmMorphMode::Countdown`); for indeterminate or task progress use `Progress`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Countdown::new(id, initial_seconds)` 创建自走时倒计时（或通过 `.remaining_seconds(secs)` 完全受控驱动），使用 `.units([...])` 指定要显示的单位列表，搭配 `.variant(CountdownVariant::Large | Compact)` 与 `.on_complete(...)` 处理到期事件。",
        "Construct a self-ticking timer with `Countdown::new(id, initial_seconds)` (or drive it externally via `.remaining_seconds(secs)`), pick `.units([...])` and `.variant(CountdownVariant::Large | Compact)`, and handle expiration via `.on_complete(...)`.",
    ),
    usage_code: r#"use arc_ui::{Countdown, CountdownUnit, CountdownVariant};

Countdown::new("launch-timer", 3_665)
    .units([
        CountdownUnit::Hours,
        CountdownUnit::Minutes,
        CountdownUnit::Seconds,
    ])
    .variant(CountdownVariant::Large)
    .complete_label("Live now")
    .on_complete(|_, _window, _cx| {})"#,
    api_props: &[
        ApiPropDoc {
            name: "initial_seconds / remaining_seconds",
            ty: "u64 / Option<u64>",
            default: "required / None",
            description: Bilingual::new(
                "初始倒计时总秒数（自走时模式），或通过 `.remaining_seconds(secs)` 传入外部受控秒数。",
                "Initial duration in seconds for self-ticking mode, or an explicit controlled override via `.remaining_seconds(secs)`.",
            ),
        },
        ApiPropDoc {
            name: "units",
            ty: "Vec<CountdownUnit>",
            default: "[Days, Hours, Minutes, Seconds]",
            description: Bilingual::new(
                "要显示的单位集合（自动按从大到小排序）；最大单位自动吸收全部高位余量（如不显示 `Days` 时，`Hours` 可超过 `24`）。",
                "Units to display (sorted largest-first); the largest unit absorbs all higher remainder so `Hours` can exceed `24` when `Days` is omitted.",
            ),
        },
        ApiPropDoc {
            name: "variant",
            ty: "CountdownVariant",
            default: "CountdownVariant::Large",
            description: Bilingual::new(
                "视觉尺寸变体：`Large`（大字陈列滚轮 + 冒号分隔 + 底部单位名）或 `Compact`（`32px` 单行胶囊 + `d/h/m/s` 后缀）。",
                "Visual variant: `Large` display digits with unit captions or `Compact` `32px` pill with inline `d/h/m/s` letters.",
            ),
        },
        ApiPropDoc {
            name: "complete_label",
            ty: "Option<SharedString>",
            default: "\"Live now\"",
            description: Bilingual::new(
                "倒计时归零后替换数字展示的完成文案，前置 `2.0s` 循环呼吸的绿色状态圆点。",
                "Label shown once the countdown reaches zero, paired with a `2.0s` pulsing green live dot.",
            ),
        },
        ApiPropDoc {
            name: "on_complete",
            ty: "Fn(&(), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "倒计时首次归零时触发一次的回调。",
                "Fires once when the countdown reaches zero.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "N/A",
        action: Bilingual::new(
            "倒计时牌属于只读时间状态展示组件（`Role::Group`），不拦截键盘焦点。",
            "Read-only timer display (`Role::Group`); does not trap keyboard focus.",
        ),
    }],
    accessibility: &[
        Bilingual::new(
            "采用等宽数字排版并保持稳定的列宽基线，防止每秒跳动时引起周围文本布局抖动。",
            "Uses tabular digit columns with fixed slot widths so ticking seconds never jitter surrounding layout.",
        ),
        Bilingual::new(
            "遵循 `prefers-reduced-motion`：开启减弱动画时跳过数字滚轮弹簧与完成态绿点呼吸波纹，直接切换数字。",
            "Honors `prefers-reduced-motion` by jumping digit wheels directly and disabling the expanding pulse ring.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "最短路径定制进制滚轮（`countdown_wheel_bases` + `countdown_wheel_shortest_target`）：分/秒的十位运行在 `6` 进制滚轮（`0..=5`）上，当从 `00` 借位变为 `59` 时，十位 `0 -> 5` 与个位 `0 -> 9` 均沿 `motion.spring.snappy` 向下单步滚动一格，避免反向飞转。",
            "Shortest-path modular wheels: tens columns for minutes/seconds turn on a base-`6` wheel (`0..=5`), so wrapping `00 -> 59` steps downward by a single tick on `motion.spring.snappy` instead of spinning backward across the wheel.",
        ),
        Bilingual::new(
            "完成态脉冲绿点：归零后切换为 `complete_label`，左侧绿色圆点以 `2.0s` 周期向外扩散 `1.0x -> 2.6x` 渐隐波纹，紧凑胶囊边框同步着色为成功绿。",
            "Completion live pulse: at zero, digits give way to `complete_label` with a `2.0s` expanding green ripple (`1.0x -> 2.6x`), while the compact pill tints its border and surface with `colors.success`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "`Large` 变体适合英雄卡片与活动着陆页居中陈列；窄屏顶栏或表格单元格请切换为 `CountdownVariant::Compact`。",
        "`Large` centers cleanly inside hero cards; switch to `CountdownVariant::Compact` for narrow banners, toolbars, or table cells.",
    )],
    performance: &[Bilingual::new(
        "暂停（`paused(true)`）或外部受控静止时不请求动画帧；运行中按帧平滑插值滚轮偏移。",
        "Requests zero animation frames when paused or controlled at rest; smoothly interpolates active wheel offsets while running.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/countdown/countdown.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/countdown/countdown.tsx` & `.module.css`.",
    )],
};

pub struct CountdownStory {
    reset_nonce: u64,
    short_seconds: u64,
    paused: bool,
    completed_count: usize,
    last_event_zh: SharedString,
    last_event_en: SharedString,
}

impl CountdownStory {
    pub fn new() -> Self {
        Self {
            reset_nonce: 1,
            short_seconds: 6,
            paused: false,
            completed_count: 0,
            last_event_zh: SharedString::from(
                "观察下方 6 秒紧凑胶囊倒计时归零后自动变形为「直播已开始 Live now」绿点徽章，或点击「重置 6 秒冲刺」再次体验",
            ),
            last_event_en: SharedString::from(
                "Watch the 6-second compact pill count down to zero and morph into 'Live now', or click Reset 6s Sprint to replay",
            ),
        }
    }
}

impl Render for CountdownStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let status_text = match locale {
            arc_tokens::Locale::ZhCn => self.last_event_zh.clone(),
            arc_tokens::Locale::EnUs => self.last_event_en.clone(),
        };

        let complete_badge = match locale {
            arc_tokens::Locale::ZhCn => {
                SharedString::from(format!("归零触发 {} 次", self.completed_count))
            }
            arc_tokens::Locale::EnUs => {
                SharedString::from(format!("Completed {}×", self.completed_count))
            }
        };

        let controls = div()
            .w_full()
            .max_w(px(700.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            // Control bar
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
                                Badge::new("story-cd-complete-badge", complete_badge)
                                    .tone(BadgeTone::Success),
                            )
                            .child(
                                Button::new("story-cd-pause")
                                    .label(if self.paused {
                                        locale.text("继续走时", "Resume")
                                    } else {
                                        locale.text("暂停走时", "Pause")
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.paused = !this.paused;
                                        this.last_event_zh = if this.paused {
                                            SharedString::from("已暂停全部倒计时器")
                                        } else {
                                            SharedString::from("已恢复倒计时走时")
                                        };
                                        this.last_event_en = if this.paused {
                                            SharedString::from("Paused all countdown timers")
                                        } else {
                                            SharedString::from("Resumed countdown timers")
                                        };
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
                                Button::new("story-cd-replay-6s")
                                    .label(locale.text("重置 6 秒冲刺", "Reset 6s sprint"))
                                    .variant(ButtonVariant::Primary)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.short_seconds = 6;
                                        this.reset_nonce = this.reset_nonce.wrapping_add(1);
                                        this.paused = false;
                                        this.last_event_zh = SharedString::from(
                                            "已重置为 6 秒倒计时（即将演示 00:06 -> 00:00 归零变形）",
                                        );
                                        this.last_event_en = SharedString::from(
                                            "Reset to 6-second sprint (00:06 -> 00:00 live morph)",
                                        );
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-cd-replay-wrap")
                                    .label(locale.text("演示 01:00 -> 00:59 跨界", "Test 01:00 -> 00:59 wrap"))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.short_seconds = 62;
                                        this.reset_nonce = this.reset_nonce.wrapping_add(1);
                                        this.paused = false;
                                        this.last_event_zh = SharedString::from(
                                            "已设为 01:02，2 秒后观察 01:00 -> 00:59 六进制十位单步下滚",
                                        );
                                        this.last_event_en = SharedString::from(
                                            "Set to 01:02 — watch 01:00 -> 00:59 single-step base-6 wheel wrap in 2s",
                                        );
                                        cx.notify();
                                    })),
                            ),
                    ),
            );
        let preview = div().w_full().flex().flex_col().gap(Spacing::S4)
            // Card 1: Large Keynote Countdown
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
                    .items_center()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_semibold()
                                    .text_color(colors.foreground)
                                    .child(locale.text(
                                        "1. 发布会大字陈列倒计时（Large · Days : Hours : Minutes : Seconds）",
                                        "1. Keynote display countdown (Large · Days : Hours : Minutes : Seconds)",
                                    )),
                            )
                            .child(
                                Badge::new("story-cd-large-tag", "Large · 4 units")
                                    .tone(BadgeTone::Info),
                            ),
                    )
                    .child(
                        Countdown::new("story-cd-large-keynote", 93_784)
                            .variant(CountdownVariant::Large)
                            .paused(self.paused)
                            .reset_nonce(self.reset_nonce),
                    ),
            )
            // Card 2: Short Sprint (Large + Compact side-by-side)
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
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .font_semibold()
                                            .text_color(colors.foreground)
                                            .child(locale.text(
                                                "2. 归零变形与紧凑胶囊（Compact Pill & Zero-crossing Morph）",
                                                "2. Compact pill & zero-crossing live morph",
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_XS)
                                            .text_color(colors.text_muted)
                                            .child(locale.text(
                                                "倒计时归零瞬间，滚轮原地变形为带 2.0s 呼吸波纹绿点的完成状态。",
                                                "When remaining time reaches zero, the wheels morph into complete_label with a 2.0s pulsing green live dot.",
                                            )),
                                    ),
                            )
                            .child(
                                Countdown::new("story-cd-compact-sprint", self.short_seconds)
                                    .variant(CountdownVariant::Compact)
                                    .units([CountdownUnit::Minutes, CountdownUnit::Seconds])
                                    .paused(self.paused)
                                    .reset_nonce(self.reset_nonce)
                                    .complete_label(locale.text("直播进行中 Live now", "Live now"))
                                    .on_complete(cx.listener(|this, _, _, cx| {
                                        this.completed_count += 1;
                                        this.last_event_zh = SharedString::from(
                                            "倒计时已归零！已触发 on_complete 并切换为呼吸绿点状态",
                                        );
                                        this.last_event_en = SharedString::from(
                                            "Countdown reached zero! Fired on_complete and morphed into live badge",
                                        );
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        Countdown::new("story-cd-large-sprint", self.short_seconds)
                            .variant(CountdownVariant::Large)
                            .units([CountdownUnit::Minutes, CountdownUnit::Seconds])
                            .paused(self.paused)
                            .reset_nonce(self.reset_nonce)
                            .complete_label(locale.text(
                                "发布会已正式开始 Live now",
                                "Keynote is live now",
                            )),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(status_text),
            );

        ComponentDocPage::new(&COUNTDOWN_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
