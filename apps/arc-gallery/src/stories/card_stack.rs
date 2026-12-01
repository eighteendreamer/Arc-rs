//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `card-stack`.

use arc_tokens::{
    ActiveArcLocale as _, ActiveArcTheme as _, Locale, Spacing, Typography, oklab_mix,
};
use arc_ui::{Badge, BadgeTone, CardDecision, CardStack, CardStackItem};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CARD_STACK_DOC: ComponentDoc = ComponentDoc {
    id: "card-stack",
    stage: "P6",
    registry_id: "card-stack",
    name: Bilingual::new("卡片栈 Card stack", "Card stack"),
    description: Bilingual::new(
        "逐张审阅决策的交互卡片堆叠：支持左右拖拽或快速轻甩（`500 px/s`）将顶层卡片标为 `Pass`（左）或 `Keep`（右），也可通过底部按钮与方向键完成操作并随时撤销（`Undo` / `Backspace` / `Ctrl+Z`）。拖拽期间后方最多 3 张卡片同步抬升显露，垂直移动在 `48px` 自由区外施加渐近橡胶阻力，左右印章随水平位移渐显。",
        "A triage deck of cards reviewed one at a time: drag or flick the top card left (`Pass`) or right (`Keep`), or drive it with buttons and keyboard shortcuts including undo (`Backspace` / `Ctrl+Z`). Background cards peek below and smoothly rise during drag while decision stamps fade in with horizontal travel.",
    ),
    preview_code: r#"CardStack::new("candidate-triage", items)
    .labels("Pass", "Keep")
    .on_decide(|id, decision, _, _| ...)
    .on_undo(|id, prev, _, _| ...)"#,
    when_to_use: &[
        Bilingual::new(
            "逐个快速筛选（候选人初筛、设计稿入围、目的地收藏、待办分诊），每条内容只需一次二元判定。",
            "Fast one-by-one binary triage (shortlisting candidates, design options, destinations, or inbox items).",
        ),
        Bilingual::new(
            "希望用强物理反馈和可随时撤销的轻松交互替代枯燥的表单勾选。",
            "Replacing tedious checkbox triage with tactile drag-and-undo review.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "用户需要并排对比多个条目的具体字段时，请使用 `Sortable data table` 或卡片网格。",
        "Use `Sortable data table` or a card grid when users need to compare multiple items side by side.",
    )],
    usage_intro: Bilingual::new(
        "为每张卡片构造 `CardStackItem::new(id, label, render_fn)`，配合 `.on_decide`、`.on_undo` 与 `.on_reset` 同步外部入围统计。",
        "Build cards via `CardStackItem::new(id, label, render_fn)` and subscribe to `.on_decide`, `.on_undo`, and `.on_reset`.",
    ),
    usage_code: r#"use arc_ui::{CardDecision, CardStack, CardStackItem};

let items = vec![
    CardStackItem::new("lisbon", "Lisbon", |_, _| card_view("Lisbon")),
    CardStackItem::new("kyoto", "Kyoto", |_, _| card_view("Kyoto")),
];
CardStack::new("trips", items)
    .labels("Skip", "Shortlist")
    .on_decide(|id, decision, _, _| match decision {
        CardDecision::Right => shortlist(id),
        CardDecision::Left => skip(id),
    })"#,
    api_props: &[
        ApiPropDoc {
            name: "items",
            ty: "Vec<CardStackItem>",
            default: "required",
            description: Bilingual::new(
                "卡片队列，每项包含唯一 `id`、无障碍名称 `label` 与面渲染闭包。",
                "Ordered deck items with unique `id`, accessible `label`, and face renderer.",
            ),
        },
        ApiPropDoc {
            name: "labels(left, right)",
            ty: "(SharedString, SharedString)",
            default: "(\"Pass\", \"Keep\")",
            description: Bilingual::new(
                "左右决策按钮与拖拽印章文案。",
                "Labels for the left/right action buttons and drag stamps.",
            ),
        },
        ApiPropDoc {
            name: "on_decide / on_undo / on_reset",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "顶卡判定、撤销上一步及全部重置回调。",
                "Callbacks fired on card decision, undo, and full deck reset.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "分别触发左侧（Pass）与右侧（Keep）决策。",
                "Triggers the left (Pass) or right (Keep) decision on the top card.",
            ),
        },
        KeyBindingDoc {
            key: "Backspace / Ctrl+Z",
            action: Bilingual::new(
                "撤销最近一次判定并将卡片恢复至栈顶。",
                "Undoes the last decision and restores the card to the top of the deck.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "舞台暴露 `Role::Group`，顶层卡片带 `\"名称, i of N\"` 无障碍标签；所有拖拽操作均可通过底部按钮和方向键/退格键无障碍完成。",
        "Stage exposes `Role::Group` with indexed top-card labels; every drag gesture has full button and keyboard equivalents.",
    )],
    motion: &[
        Bilingual::new(
            "未达判定阈值松手时顶卡沿弹簧回弹居中；拖动时后方 3 张卡片随位移按 `LIFT = 0.4` 顺滑抬升。",
            "Releases below threshold spring back to center; background cards rise smoothly (`LIFT = 0.4`) as the top card moves away.",
        ),
        Bilingual::new(
            "垂直方向通过 `card_stack_resist_y` 施加 `48px` 自由区外的橡胶阻力，避免误判垂直滚动。",
            "Vertical travel applies rubber-band damping beyond the `48px` free zone (`card_stack_resist_y`).",
        ),
    ],
    responsive: &[Bilingual::new(
        "舞台预留顶卡高度与底部 `24px` 窥视余量，卡片切入切出不引起外层布局跳动。",
        "Reserves card height plus `24px` peek allowance so decisions never cause outer layout shift.",
    )],
    performance: &[Bilingual::new(
        "无论队列总长多少，仅渲染栈顶最多 4 张可见卡片（`CARD_STACK_VISIBLE = 4`）。",
        "Renders at most 4 stacked cards (`CARD_STACK_VISIBLE = 4`) regardless of total queue length.",
    )],
    ai_notes: &[Bilingual::new(
        "左右动作标签保持 1–2 个短词（如 Pass/Keep 或 Skip/Save），确保拖拽印章在卡片顶角不换行。",
        "Keep left/right labels to 1–2 short words so drag stamps stay crisp in the top corners.",
    )],
};

pub struct CardStackStory {
    kept: Vec<SharedString>,
    passed: Vec<SharedString>,
}

impl CardStackStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            kept: Vec::new(),
            passed: Vec::new(),
        }
    }
}

impl Render for CardStackStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let e_decide = cx.entity().clone();
        let e_undo = cx.entity().clone();
        let e_reset = cx.entity().clone();

        let destinations: [(&str, &str, &str, &str, gpui_kit::Hsla); 4] = [
            (
                "lisbon",
                "Lisbon",
                "Portugal · Atlantic coast",
                "Warm tiled hills, golden tram corridors, and Atlantic sunset light.",
                colors.accent,
            ),
            (
                "kyoto",
                "Kyoto",
                "Japan · Kansai",
                "Cedar temples, quiet gravel gardens, and misty bamboo trails.",
                colors.success,
            ),
            (
                "zurich",
                "Zurich",
                "Switzerland · Lakefront",
                "Swiss grid typography, clear alpine water, and rail precision.",
                colors.warning,
            ),
            (
                "reykjavik",
                "Reykjavik",
                "Iceland · North Atlantic",
                "Volcanic basalt shelves, geothermal pools, and aurora nights.",
                colors.danger,
            ),
        ];

        let items: Vec<CardStackItem> = destinations
            .into_iter()
            .map(|(id, city, region, blurb, tint)| {
                let header_bg = oklab_mix(colors.surface_muted, tint, 0.16);
                CardStackItem::new(id, city, move |_, _| {
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .h(px(148.0))
                                .w_full()
                                .bg(header_bg)
                                .p(Spacing::S5)
                                .flex()
                                .flex_col()
                                .justify_between()
                                .child(
                                    div()
                                        .w(px(10.0))
                                        .h(px(10.0))
                                        .rounded(arc_tokens::Radii::PILL)
                                        .bg(tint),
                                )
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_XL)
                                        .text_color(colors.foreground)
                                        .child(city),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(Spacing::S5)
                                .flex()
                                .flex_col()
                                .gap(Spacing::S2)
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_muted)
                                        .child(region),
                                )
                                .child(
                                    div()
                                        .text_size(Typography::TEXT_SM)
                                        .text_color(colors.text_secondary)
                                        .child(blurb),
                                ),
                        )
                        .into_any_element()
                })
            })
            .collect();

        let stack = CardStack::new("story-card-stack-demo", items)
            .label("Travel shortlist")
            .labels("Pass", "Keep")
            .card_size(312.0, 286.0)
            .on_decide(move |id, dec, _, cx| {
                e_decide.update(cx, |this, cx| {
                    match dec {
                        CardDecision::Right => this.kept.push(id),
                        CardDecision::Left => this.passed.push(id),
                    }
                    cx.notify();
                });
            })
            .on_undo(move |id, dec, _, cx| {
                e_undo.update(cx, |this, cx| {
                    match dec {
                        CardDecision::Right => this.kept.retain(|x| x != &id),
                        CardDecision::Left => this.passed.retain(|x| x != &id),
                    }
                    cx.notify();
                });
            })
            .on_reset(move |_, cx| {
                e_reset.update(cx, |this, cx| {
                    this.kept.clear();
                    this.passed.clear();
                    cx.notify();
                });
            });

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Badge::new(
                            "story-card-stack-kept",
                            format!(
                                "{}: {}",
                                if locale == Locale::ZhCn {
                                    "保留"
                                } else {
                                    "Kept"
                                },
                                self.kept.len()
                            ),
                        )
                        .tone(BadgeTone::Success),
                    )
                    .child(
                        Badge::new(
                            "story-card-stack-passed",
                            format!(
                                "{}: {}",
                                if locale == Locale::ZhCn {
                                    "跳过"
                                } else {
                                    "Passed"
                                },
                                self.passed.len()
                            ),
                        )
                        .tone(BadgeTone::Neutral),
                    ),
            )
            .child(stack);

        ComponentDocPage::new(&CARD_STACK_DOC, preview).into_any_element()
    }
}
