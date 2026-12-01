//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `timeline`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{
    Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Timeline, TimelineEvent, TimelineTone,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TIMELINE_DOC: ComponentDoc = ComponentDoc {
    id: "timeline",
    stage: "P6",
    registry_id: "timeline",
    name: Bilingual::new("时间轴 Timeline", "Timeline"),
    description: Bilingual::new(
        "按自然日自动分组（`Today` / `Yesterday` / 日期标题）的垂直动态流组件，适用于发布记录、审计日志与项目变更轨迹。按时间倒序排列并显示各日更新计数；左侧时间线节点按语义色调（中性/成功/危险）或人员缩写区分，连接竖线按 `60ms` 错层向下绘制；带详情的事件支持原地点击或 `Enter`/`Space` 展开，新推入的事件从顶部滑入。",
        "A vertical day-grouped activity feed (`Today` / `Yesterday` / formatted date) ordered newest-first with per-day count pills, semantic status or actor-initial markers, staggered connector rails, in-place expandable details, and keyboard navigation (`ArrowUp`/`ArrowDown`/`Home`/`End`/`Enter`/`Space`).",
    ),
    preview_code: r#"Timeline::new("deploy-feed", "Deploy activity", events, now_ms)
    .default_expanded(["ev-deploy"])"#,
    when_to_use: &[
        Bilingual::new(
            "按发生时间倒序呈现部署流、审计事件、PR 合并记录与系统告警轨迹。",
            "Chronological activity streams such as deployment history, audit trails, and incident timelines.",
        ),
        Bilingual::new(
            "部分事件附带长日志或差异摘要，希望默认紧凑展示、按需原地展开细节。",
            "Feeds where select rows hold deeper logs or diff summaries that expand in place on demand.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要按多列属性排序对比时请使用 `SortableDataTable`；用于多步引导流程状态时请使用 `Stepper`。",
        "Use `SortableDataTable` for multi-column comparisons and `Stepper` for linear workflow progress.",
    )],
    usage_intro: Bilingual::new(
        "用 `TimelineEvent::new(id, at_ms, title)` 构建事件列表，可选配置 `.actor(...)`、`.meta(...)`、`.detail(...)` 和 `.tone(TimelineTone)`，传入 `Timeline::new(id, label, events, now_ms)` 即可自动按日分组并格式化相对时间。",
        "Construct events via `TimelineEvent::new(id, at_ms, title)` with optional `.actor`, `.meta`, `.detail`, and `.tone`, then pass them with `now_ms` to `Timeline::new`.",
    ),
    usage_code: r#"use arc_ui::{Timeline, TimelineEvent, TimelineTone};

let now_ms = 1_750_000_000_000_i64;
let events = vec![
    TimelineEvent::new("deploy", now_ms - 180_000, "Production deploy succeeded")
        .tone(TimelineTone::Success)
        .meta("v0.12.4 · ap-east-1")
        .detail("Zero-downtime rollout finished across 6 instances in 42s."),
    TimelineEvent::new("pr", now_ms - 2_400_000, "merged P6 data display components")
        .actor("Lin Chen")
        .meta("PR #418 · +1,840 −112"),
];

Timeline::new("release-timeline", "Release activity", events, now_ms)
    .default_expanded(["deploy"])"#,
    api_props: &[
        ApiPropDoc {
            name: "events / now_ms",
            ty: "Vec<TimelineEvent> / i64",
            default: "required",
            description: Bilingual::new(
                "事件列表（任意顺序输入均按 `at_ms` 倒序排列）及用于计算 `Today`/`Yesterday` 与相对时间的基准毫秒时间戳。",
                "Events in any order (sorted newest-first) and reference epoch milliseconds for day grouping and relative timestamps.",
            ),
        },
        ApiPropDoc {
            name: "default_expanded",
            ty: "Vec<SharedString>",
            default: "[]",
            description: Bilingual::new(
                "首次渲染时默认展开详情面板的事件 ID 列表。",
                "Event IDs whose detail panel starts expanded on mount.",
            ),
        },
        ApiPropDoc {
            name: "TimelineEvent::tone / actor / detail",
            ty: "TimelineTone / Option<SharedString>",
            default: "Neutral / None",
            description: Bilingual::new(
                "控制节点语义图标（成功对勾/危险叹号/中性圆点）、人员缩写头像与可展开详情文本。",
                "Controls semantic marker glyph, actor initials avatar, and optional expandable detail body.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown / Home / End",
            action: Bilingual::new(
                "在所有可展开事件行之间移动焦点。",
                "Moves focus across expandable timeline rows.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "原地展开或收起当前聚焦事件的详情面板。",
                "Toggles the focused row's detail panel in place.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "容器标注 `Role::List` 与 `aria_label`，每条事件使用 `Role::ListItem`，状态不只依赖颜色还辅以图形符号与标题文案。",
            "Uses `Role::List`, `aria_label`, and `Role::ListItem`, pairing tone colors with distinct vector glyphs.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 后直接显示全长连接线与展开态，跳过错层渐显与滑入。",
            "Honors `prefers-reduced-motion` by skipping connector draw-in and row entrance offsets.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "首次挂载时每条事件按 `60ms` 错层显露，连接竖线从上到下自绘；动态插入的新事件从上方 `-10px` 轻柔滑入。",
            "Initial rows reveal with a `60ms` stagger while connector rails draw downward; newly appended events glide in from `-10px`.",
        ),
        Bilingual::new(
            "右侧展开箭头通过临界阻尼弹簧（`0.22s`）在 `0°` 与 `180°` 之间平滑旋转。",
            "Disclosure chevrons rotate smoothly between `0°` and `180°` with a critically damped `0.22s` spring.",
        ),
    ],
    responsive: &[Bilingual::new(
        "单列纵向自适应父容器宽度，标题与元信息支持自动折行，时间戳与展开箭头固定在右端。",
        "Fluid single-column layout where titles wrap gracefully while timestamps and chevrons stay right-aligned.",
    )],
    performance: &[Bilingual::new(
        "纯函数 `group_timeline_events` 使用 `BTreeMap` 按天稳定分桶，零外部日期库依赖。",
        "`group_timeline_events` buckets events by civil day using a zero-dependency UTC algorithm.",
    )],
    ai_notes: &[Bilingual::new(
        "传入稳定递增的事件 `id`，即可在实时流追加新事件时自动触发新行顶部入场动效。",
        "Keep event IDs stable so newly pushed events are automatically detected as fresh entries.",
    )],
};

const BASE_NOW_MS: i64 = 1_750_000_000_000;
const DAY_MS: i64 = 86_400_000;

pub struct TimelineStory {
    extra_pushed: usize,
}

impl TimelineStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { extra_pushed: 0 }
    }
}

impl Render for TimelineStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);
        let now_ms = BASE_NOW_MS + (self.extra_pushed as i64) * 30_000;

        let mut events = vec![
            TimelineEvent::new(
                "ev-deploy",
                BASE_NOW_MS - 120_000,
                if is_zh {
                    "生产环境灰度发布完成"
                } else {
                    "Production canary rollout succeeded"
                },
            )
            .tone(TimelineTone::Success)
            .meta("v0.12.4 · ap-east-1 · 42s")
            .detail(if is_zh {
                "6 个边缘节点全部通过健康检查，P95 延迟从 48ms 降至 19ms，无错误率波动。"
            } else {
                "All 6 edge nodes passed readiness checks. P95 latency dropped from 48ms to 19ms with 0% error spike."
            }),
            TimelineEvent::new(
                "ev-pr",
                BASE_NOW_MS - 2_700_000,
                if is_zh {
                    "合并了 P6 数据展示与表格组件 PR"
                } else {
                    "merged P6 data display & table components"
                },
            )
            .actor("Lin Chen")
            .meta("PR #418 · +2,410 −138")
            .detail(if is_zh {
                "新增 TreeTable、SortableDataTable、FilterToolbar 与 ReorderableList，全部单元测试与画廊双语文档通过。"
            } else {
                "Added TreeTable, SortableDataTable, FilterToolbar, and ReorderableList with full unit tests and bilingual gallery docs."
            }),
            TimelineEvent::new(
                "ev-alert",
                BASE_NOW_MS - DAY_MS - 3_600_000,
                if is_zh {
                    "向量检索副本延迟短暂超过阈值"
                } else {
                    "Vector search replica latency spiked above SLA"
                },
            )
            .tone(TimelineTone::Danger)
            .meta("eu-central-1 · auto-recovered in 3m")
            .detail(if is_zh {
                "索引快照压缩期间内存压力升高，触发自动只读流量切流并在 3 分钟后恢复。"
            } else {
                "Compaction increased RSS pressure; read traffic failed over automatically and recovered within 3 minutes."
            }),
            TimelineEvent::new(
                "ev-review",
                BASE_NOW_MS - DAY_MS - 10_800_000,
                if is_zh {
                    "批准了暗色主题 Oklab 混色校准方案"
                } else {
                    "approved dark-mode Oklab tint calibration"
                },
            )
            .actor("Maya Patel")
            .meta("Design System · RFC-09"),
        ];

        for i in 1..=self.extra_pushed {
            events.push(
                TimelineEvent::new(
                    format!("ev-live-{i}"),
                    BASE_NOW_MS + (i as i64) * 30_000 - 5_000,
                    if is_zh {
                        format!("收到实时部署事件 #{i}")
                    } else {
                        format!("Live pipeline checkpoint #{i} passed")
                    },
                )
                .tone(TimelineTone::Success)
                .meta("ci-runner · live stream"),
            );
        }

        let e_push = cx.entity().clone();
        let e_reset = cx.entity().clone();

        let preview = div()
            .w_full()
            .max_w(px(640.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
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
                                Button::new("tl-push-live")
                                    .label(if is_zh {
                                        "推送新事件"
                                    } else {
                                        "Push live event"
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_push.update(cx, |this, cx| {
                                            this.extra_pushed += 1;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("tl-reset-live")
                                    .label(if is_zh { "重置" } else { "Reset" })
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_reset.update(cx, |this, cx| {
                                            this.extra_pushed = 0;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        Badge::new(
                            "tl-count-badge",
                            format!(
                                "{}{}",
                                if is_zh { "事件总数：" } else { "Events: " },
                                events.len()
                            ),
                        )
                        .tone(BadgeTone::Info),
                    ),
            )
            .child(
                Timeline::new(
                    "timeline-preview",
                    if is_zh {
                        "发布与审计动态"
                    } else {
                        "Release activity"
                    },
                    events,
                    now_ms,
                )
                .default_expanded(["ev-deploy"]),
            );

        ComponentDocPage::new(&TIMELINE_DOC, preview)
    }
}
