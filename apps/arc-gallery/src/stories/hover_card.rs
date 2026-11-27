//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `hover-card`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    ArcHoverCard, Button, ButtonSize, ButtonVariant, HoverCardAlign, HoverCardProfile,
    HoverCardSide, HoverCardStat,
};
use gpui_kit::{App, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const HOVER_CARD_DOC: ComponentDoc = ComponentDoc {
    id: "hover-card",
    stage: "P3",
    registry_id: "hover-card",
    name: Bilingual::new("悬停卡片 Hover card", "Hover card"),
    description: Bilingual::new(
        "悬停半秒后展开人物或链接的只读预览卡片，让点击保留给导航；指针滑入卡片保持打开，移开后 140ms 收起。",
        "A rich read-only preview of a person or link that opens after a 500ms hover so a click stays free for navigation; stays open while the pointer enters it and closes 140ms after leave.",
    ),
    preview_code: r#"ArcHoverCard::new("mention-elia", |elapsed, _, _| {
    HoverCardProfile::new("Elia Kuratli", elapsed)
        .role("Product designer, Arc")
        .bio("Designing quiet interfaces and natural spring motion.")
        .stats([HoverCardStat::new("Components", "129")])
        .meta("Zürich · UTC+1")
        .into_any_element()
})
.trigger(Button::new("mention-btn").label("@elia"))"#,
    when_to_use: &[Bilingual::new(
        "@提及、作者头像、引用链接等需要悬停查看简介、同时保留点击跳转的场景。",
        "Mentions, avatars, and references where a hover preview helps while clicking still navigates.",
    )],
    when_not_to_use: &[Bilingual::new(
        "单行文字提示用 Tooltip；包含表单、开关或操作按钮的交互面板用 Popover。",
        "One-line labels belong in Tooltip; interactive controls or actions belong in Popover.",
    )],
    usage_intro: Bilingual::new(
        "`ArcHoverCard::new(id, |elapsed, window, cx| ...)` 把当前打开时长 `elapsed` 传给内容闭包；配合 `HoverCardProfile` 自动完成 4 行（头像/简介/指标/脚注）40ms 错层入场。",
        "`ArcHoverCard::new(id, |elapsed, window, cx| ...)` hands the open elapsed seconds to its builder; pass `elapsed` into `HoverCardProfile` for the 40ms four-row stagger.",
    ),
    usage_code: r#"use arc_ui::{ArcHoverCard, HoverCardAlign, HoverCardProfile, HoverCardSide, HoverCardStat};

ArcHoverCard::new("author-card", |elapsed, _, _| {
    HoverCardProfile::new("Mina Solis", elapsed)
        .role("Staff engineer, Runtime")
        .bio("GPUI rendering, shaders, and layout performance.")
        .stats([
            HoverCardStat::new("Commits", "1,482"),
            HoverCardStat::new("Reviews", "640"),
        ])
        .meta("San Francisco · UTC-8")
        .into_any_element()
})
.side(HoverCardSide::Bottom)
.align(HoverCardAlign::Start)
.trigger(trigger_element)"#,
    api_props: &[
        ApiPropDoc {
            name: "ArcHoverCard::new(id, content)",
            ty: "Fn(f64, &mut Window, &mut App) -> AnyElement",
            default: "—",
            description: Bilingual::new(
                "卡片内容构建闭包，首参为打开以来的秒数（用于内部错层动画）。",
                "Card builder receiving elapsed seconds since open for inner stagger.",
            ),
        },
        ApiPropDoc {
            name: ".trigger(element)",
            ty: "impl IntoElement",
            default: "—",
            description: Bilingual::new(
                "悬停触发元素（如 @提及按钮、头像或链接）。",
                "Hover target such as a mention button, avatar, or link.",
            ),
        },
        ApiPropDoc {
            name: ".side(HoverCardSide) / .align(HoverCardAlign)",
            ty: "Top | Bottom | Left | Right / Start | Center | End",
            default: "Bottom / Start",
            description: Bilingual::new(
                "卡片相对触发器的方位与对齐边，默认间距 8px。",
                "Preferred side and edge alignment with an 8px gap.",
            ),
        },
        ApiPropDoc {
            name: ".open_delay(Duration) / .close_delay(Duration)",
            ty: "Duration",
            default: "500ms / 140ms",
            description: Bilingual::new(
                "首次悬停打开等待时长，以及移开后允许滑入卡片的宽限时长。",
                "Hover delay before opening and grace window to move into the card.",
            ),
        },
        ApiPropDoc {
            name: "HoverCardProfile",
            ty: "name / role / avatar_src / bio / stats / meta",
            default: "—",
            description: Bilingual::new(
                "人物预览模板：48px 圆形头像（或双字母缩写）、姓名职位、简介、数值在前标签在后的指标栏、底部元信息。",
                "Person preview template: 48px pill avatar (or initials), name & role, bio, value-first stats row, and footer meta.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Pointer hover",
        action: Bilingual::new(
            "悬停 500ms 打开卡片；移入卡片保持打开；离开 140ms 关闭。",
            "Hovers 500ms to open; entering the card keeps it open; leaving closes after 140ms.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "卡片面板以 `Role::Tooltip` 暴露给辅助技术；内容保持只读，不抢占触发器焦点。",
        "The card surface is exposed with `Role::Tooltip`; content stays read-only and never steals focus from the trigger.",
    )],
    motion: &[Bilingual::new(
        "卡片 `160ms` / `ease.enter` 淡入，同时从触发器边沿 `4px` 平滑浮起；`HoverCardProfile` 四行按 `40ms + order * 40ms` 延迟依次上浮 `4px`（`240ms` / `ease.enter`）。减弱动画下直接静止呈现。",
        "Card fades in over `160ms` / `ease.enter` with a `4px` rise from the trigger edge; `HoverCardProfile` staggers its 4 rows by `40ms + order * 40ms` (`240ms` / `ease.enter`, `4px` rise). Reduced motion renders settled immediately.",
    )],
    responsive: &[Bilingual::new(
        "卡片固定 `18.5rem`（296px）宽，靠近窗口边缘时由定位器夹取在视口内。",
        "Fixed `18.5rem` (296px) card width, clamped inside the window viewport.",
    )],
    performance: &[Bilingual::new(
        "关闭时不挂载卡片子树；打开后仅在卡片淡入与 4 行错层收敛前请求动画帧。",
        "Unmounted while closed; requests animation frames only until the card rise and four staggered rows settle.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/hover-card/hover-card.tsx`；行为层复用 `gpui_kit::base::HoverCard`（悬停计时 + 移入卡片保持打开）。本地设计：省略 `0.96 -> 1.0` 缩放与关闭退场动画。",
        "Upstream: `Arc源码/arc-library/registry/components/hover-card/hover-card.tsx`; behaviour reuses `gpui_kit::base::HoverCard` (hover timers + pointer-into-card retention). Local design: drops the `0.96 -> 1.0` scale and exit transition.",
    )],
};

pub struct HoverCardStory;

impl HoverCardStory {
    pub fn new() -> Self {
        Self
    }
}

impl Render for HoverCardStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let elia_card = move |elapsed: f64, _: &mut Window, _: &mut App| {
            HoverCardProfile::new("Elia Kuratli", elapsed)
                .role(locale.text("设计系统作者 · Arc", "Design systems · Arc"))
                .bio(locale.text(
                    "专注安静的界面层次、自然的弹簧阻尼与无障碍交互细节。",
                    "Focused on quiet surface hierarchy, natural spring damping, and accessible motion.",
                ))
                .stats([
                    HoverCardStat::new(locale.text("组件", "Components"), "129"),
                    HoverCardStat::new(locale.text("版本", "Release"), "2026.4"),
                ])
                .meta(locale.text("苏黎世 · UTC+1", "Zürich · UTC+1"))
                .into_any_element()
        };

        let mina_card = move |elapsed: f64, _: &mut Window, _: &mut App| {
            HoverCardProfile::new("Mina Solis", elapsed)
                .role(locale.text("首席工程师 · GPUI Runtime", "Staff engineer · GPUI Runtime"))
                .bio(locale.text(
                    "负责 GPU 着色器管线、次像素文本光栅化与高帧率布局引擎。",
                    "Works on GPU shader pipelines, subpixel text rasterization, and layout performance.",
                ))
                .stats([
                    HoverCardStat::new(locale.text("提交", "Commits"), "1,482"),
                    HoverCardStat::new(locale.text("评审", "Reviews"), "640"),
                ])
                .meta(locale.text("旧金山 · UTC-8", "San Francisco · UTC-8"))
                .into_any_element()
        };

        let kenji_card = move |elapsed: f64, _: &mut Window, _: &mut App| {
            HoverCardProfile::new("Kenji Takahashi", elapsed)
                .role(locale.text("动效架构师 · Motion", "Motion architect · Motion"))
                .bio(locale.text(
                    "调校微交互曲线、手势速度继承与 0.25x 慢放时间轴。",
                    "Tunes micro-interaction curves, velocity handoff, and the 0.25x slow-mo clock.",
                ))
                .stats([
                    HoverCardStat::new(locale.text("曲线", "Curves"), "38"),
                    HoverCardStat::new(locale.text("误差", "Max err"), "<1.2%"),
                ])
                .meta(locale.text("东京 · UTC+9", "Tokyo · UTC+9"))
                .into_any_element()
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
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
                        "将指针停留在提及按钮上 500ms 查看资料卡（可滑入卡片内部）",
                        "Hover a mention for 500ms to inspect the profile card (you can move into the card)",
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S3)
                    .child(
                        ArcHoverCard::new("story-hover-elia", elia_card)
                            .side(HoverCardSide::Bottom)
                            .align(HoverCardAlign::Start)
                            .trigger(
                                Button::new("story-hover-elia-btn")
                                    .label("@elia")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm),
                            ),
                    )
                    .child(
                        ArcHoverCard::new("story-hover-mina", mina_card)
                            .side(HoverCardSide::Bottom)
                            .align(HoverCardAlign::Center)
                            .trigger(
                                Button::new("story-hover-mina-btn")
                                    .label("@mina")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm),
                            ),
                    )
                    .child(
                        ArcHoverCard::new("story-hover-kenji", kenji_card)
                            .side(HoverCardSide::Top)
                            .align(HoverCardAlign::Start)
                            .trigger(
                                Button::new("story-hover-kenji-btn")
                                    .label(locale.text("@kenji（上方展开）", "@kenji (Top)"))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm),
                            ),
                    ),
            )
            .child(div().h(px(230.0)));

        ComponentDocPage::new(&HOVER_CARD_DOC, preview)
    }
}
