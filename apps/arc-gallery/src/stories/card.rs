//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `card`.

use arc_tokens::{
    ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, Typography, oklab_mix,
};
use arc_ui::{Avatar, AvatarSize, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Card};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, prelude::*, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const CARD_DOC: ComponentDoc = ComponentDoc {
    id: "card",
    stage: "P6",
    registry_id: "card",
    name: Bilingual::new("信息卡片 Card", "Card"),
    description: Bilingual::new(
        "集媒体封面、正文插槽、状态行与可选快速查看（Quick-Look）弹窗于一体的内容卡片。悬停时通过 `motion.spring.snappy` 轻抬 `-2px`、加深边框并微妙放大媒体区域；`status` 文本变更时旧行快速上移淡出，新文本按词错层 `40ms` 渐入；提供 `details` 后点击卡片即可展开居中 `480px` 模态详情面板，详情区延迟 `120ms` 揭示，支持点击遮罩或 `Escape` 关闭。",
        "A media, content, and footer card with hover elevation (`-2px` on `motion.spring.snappy`), subtle media zoom, word-staggered status updates (`40ms` per word), and an optional quick-look modal (`480px` max width, `120ms`-delayed details reveal, dismissible via backdrop or `Escape`).",
    ),
    preview_code: r#"Card::new("release-card", "Arc 2.4 Release")
    .description("Fluid spring layout and semantic OKLCH surfaces.")
    .meta("Design Systems")
    .status("Published 2m ago")
    .details(|_, _| div().child("Full release notes...").into_any_element())"#,
    when_to_use: &[
        Bilingual::new(
            "展示项目、文档、模板或发布卡片，希望在列表中保持紧凑，同时允许用户点击卡片以快速查看补充信息而不离开当前页面。",
            "Presenting projects, articles, or releases in a grid where users benefit from an in-place quick-look preview without navigating away.",
        ),
        Bilingual::new(
            "卡片页脚包含会动态更新的运行状态（如构建状态、同步状态）时，使用 `.status(...)` 可获得词级平滑滚动切换。",
            "Cards whose footer status updates dynamically (build progress, sync state) using word-by-word staggered transitions.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "只需纯 KPI 数值与涨跌幅展示请使用 `MetricCard`；需要在原位展开折行而非弹出居中模态窗时请使用 `ExpandableCard`。",
        "Use `MetricCard` for KPI numbers with trend pills, and `ExpandableCard` when expansion should happen inline rather than in a modal.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Card::new(id, title)` 创建卡片，按需链式配置 `.media(...)`、`.description(...)`、`.body(...)`、`.avatar(...)`、`.meta(...)`、`.status(...)`、`.action(...)` 与 `.details(...)`。",
        "Create a card with `Card::new(id, title)` and compose `.media(...)`, `.description(...)`, `.body(...)`, `.avatar(...)`, `.meta(...)`, `.status(...)`, `.action(...)`, and `.details(...)` as needed.",
    ),
    usage_code: r#"use arc_ui::{Avatar, AvatarSize, Button, ButtonSize, ButtonVariant, Card};
use gpui_kit::{ParentElement, Styled, div};

Card::new("design-card", "Adaptive Motion Tokens")
    .description("Perceptual spring durations tuned for crisp desktop feel.")
    .avatar(|_, _| Avatar::new("ek", "Elia Kuratli").size(AvatarSize::Sm).into_any_element())
    .meta("Elia Kuratli")
    .status("Updated just now")
    .action(|_, _| {
        Button::new("open")
            .label("Inspect")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .into_any_element()
    })
    .details(|_, _| div().child("Extended breakdown...").into_any_element())"#,
    api_props: &[
        ApiPropDoc {
            name: "title / description",
            ty: "SharedString / Option<SharedString>",
            default: "required / None",
            description: Bilingual::new(
                "卡片主标题与二级简介，位于媒体封面下方、正文插槽上方。",
                "Primary heading and secondary summary displayed below the media area.",
            ),
        },
        ApiPropDoc {
            name: "media / body / action / avatar",
            ty: "Option<Fn(&mut Window, &mut App) -> AnyElement>",
            default: "None",
            description: Bilingual::new(
                "四个具名插槽：顶部封面、正文附加区、页脚右侧操作（自动阻止触发卡片弹窗）与页脚左侧头像。",
                "Named render slots for top media, custom body, footer action (stops propagation so clicks do not open quick-look), and footer avatar.",
            ),
        },
        ApiPropDoc {
            name: "meta / status",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "页脚作者/元信息及动态状态行；`status` 变化时自动触发旧行上移退出 + 新词 `40ms` 错层渐入。",
                "Footer byline metadata and live status string; changing `status` triggers a word-staggered roll transition.",
            ),
        },
        ApiPropDoc {
            name: "details / open / default_open / on_open_change",
            ty: "Option<Slot> / Option<bool> / bool / Callback",
            default: "None / None / false / None",
            description: Bilingual::new(
                "提供 `details` 后启用快速查看弹窗；支持受控 `.open(bool)` 或非受控 `.default_open(bool)` 展开状态。",
                "Enables the `480px` quick-look modal when `details` is set; supports controlled `.open(bool)` or uncontrolled `.default_open(bool)` state.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Escape",
        action: Bilingual::new(
            "当快速查看弹窗打开时，按 `Escape` 立即关闭弹窗。",
            "Dismisses the open quick-look modal.",
        ),
    }],
    accessibility: &[
        Bilingual::new(
            "普通卡片带有 `Role::Region`，可展开详情的弹窗暴露 `Role::Dialog` 与语义标题，页脚按钮独立响应避免误触弹窗。",
            "Cards expose `Role::Region`, while the quick-look panel uses `Role::Dialog`; footer action buttons stop propagation so they remain independently clickable.",
        ),
        Bilingual::new(
            "在 `prefers-reduced-motion` 开启时跳过悬停位移动画、状态错层与弹窗弹簧过渡。",
            "Respects `prefers-reduced-motion` by disabling hover translation, word stagger, and modal spring motion.",
        ),
    ],
    motion: &[Bilingual::new(
        "悬停抬升采用 `motion.spring.snappy`（`y: 0 -> -2px`），媒体区缓慢跟随微缩放；状态行旧文案在 `160ms` 内上移淡出，新文案按 `40ms` 词间距渐入；快速查看弹窗采用 `0.30s` / `0.26s` 无过冲弹簧，详情区块延迟 `120ms` 后以 `ease.enter` 揭示。",
        "Hover lift uses `motion.spring.snappy` (`y: 0 -> -2px`) paired with slow media zoom; status updates exit over `160ms` and enter word-by-word at `40ms` stagger; the quick-look modal opens/closes on `0.30s`/`0.26s` critically damped springs with a `120ms`-delayed details reveal.",
    )],
    responsive: &[Bilingual::new(
        "卡片宽度随父容器栅格自适应收缩（`min_w(0)`），快速查看模态面板以 `min(viewport - 32px, 480px)` 居中展示并支持滚动内容。",
        "Cards adapt smoothly to parent grid widths (`min_w(0)`), and the quick-look modal centers within `min(viewport - 32px, 480px)`.",
    )],
    performance: &[Bilingual::new(
        "静止状态下零帧循环；仅在悬停抬升、状态词级切换与快速查看模态进出场期间请求动画帧。",
        "Zero animation frames at rest; schedules frames strictly during hover lift, status swaps, and quick-look modal transitions.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `card.tsx`：导出 `Card`、`card_status_exit_sample`、`card_status_word_sample` 与 `card_details_reveal_sample`。",
        "Faithful port of `card.tsx`, exporting `Card`, `card_status_exit_sample`, `card_status_word_sample`, and `card_details_reveal_sample`.",
    )],
};

const STATUS_CYCLE_ZH: &[&str] = &[
    "刚刚部署到生产环境",
    "正在运行 335 项工作区回归测试",
    "已通过视觉与无障碍核验",
];
const STATUS_CYCLE_EN: &[&str] = &[
    "Deployed to production just now",
    "Running 335 workspace regression checks",
    "Passed visual and accessibility audit",
];

pub struct CardStory {
    status_idx: usize,
    quick_look_open: bool,
    last_action: Option<SharedString>,
}

impl CardStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            status_idx: 0,
            quick_look_open: false,
            last_action: None,
        }
    }
}

impl Render for CardStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let status_text = if is_zh {
            STATUS_CYCLE_ZH[self.status_idx % STATUS_CYCLE_ZH.len()]
        } else {
            STATUS_CYCLE_EN[self.status_idx % STATUS_CYCLE_EN.len()]
        };

        let media_bg = oklab_mix(colors.accent, colors.surface_muted, 0.14);
        let entity_cycle = cx.entity().clone();
        let entity_action = cx.entity().clone();
        let entity_open = cx.entity().clone();

        let primary_card = Card::new(
            "card-preview-main",
            if is_zh {
                "Arc 语义色彩与动效体系"
            } else {
                "Arc Semantic Color & Motion"
            },
        )
        .description(if is_zh {
            "基于 OKLCH 感知色域与物理弹簧打造的桌面组件卡片，点击卡片任意区域即可展开快速查看详情。"
        } else {
            "Perceptual OKLCH surfaces paired with damped springs. Click anywhere on the card to open the quick-look modal."
        })
        .media(move |_, _| {
            div()
                .w_full()
                .h(px(136.0))
                .px(Spacing::S5)
                .py(Spacing::S4)
                .bg(media_bg)
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            Badge::new(
                                "card-media-badge",
                                if is_zh { "P6 数据展示" } else { "P6 Data Display" },
                            )
                            .tone(BadgeTone::Info),
                        )
                        .child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_muted)
                                .child("v2.4.0"),
                        ),
                )
                .child(
                    div()
                        .text_size(Typography::TEXT_SM)
                        .font_medium()
                        .text_color(colors.foreground)
                        .child(if is_zh {
                            "悬停抬升 · 词级状态切换 · 快速查看弹窗"
                        } else {
                            "Hover lift · Word-staggered status · Quick-look modal"
                        }),
                )
                .into_any_element()
        })
        .avatar(|_, _| {
            Avatar::new("card-story-avatar", "Elia Kuratli")
                .size(AvatarSize::Sm)
                .into_any_element()
        })
        .meta("Elia Kuratli")
        .status(status_text)
        .action(move |_, _| {
            let e = entity_action.clone();
            Button::new("card-footer-btn")
                .label(if is_zh { "收藏" } else { "Bookmark" })
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(move |_, _, cx| {
                    e.update(cx, |this, cx| {
                        this.last_action = Some(SharedString::from(if is_zh {
                            "已点击页脚按钮（未误触卡片弹窗）"
                        } else {
                            "Footer action clicked (did not open quick-look)"
                        }));
                        cx.notify();
                    });
                })
                .into_any_element()
        })
        .open(self.quick_look_open)
        .on_open_change(move |open, _, cx| {
            let next = *open;
            entity_open.update(cx, |this, cx| {
                this.quick_look_open = next;
                cx.notify();
            });
        })
        .details(move |_, _| {
            div()
                .flex()
                .flex_col()
                .gap(Spacing::S2)
                .child(
                    div()
                        .font_medium()
                        .text_color(colors.foreground)
                        .child(if is_zh {
                            "快速查看补充说明"
                        } else {
                            "Quick-look notes"
                        }),
                )
                .child(if is_zh {
                    "详情区会在模态面板展开 120ms 后再沿 ease.enter 渐入，让标题与封面先完成空间过渡。按 Escape 或点击遮罩任意处即可平滑收起。"
                } else {
                    "Details wait 120ms before revealing on ease.enter so the panel finishes settling first. Press Escape or click the backdrop to dismiss."
                })
                .into_any_element()
        });

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .child(
                div()
                    .w_full()
                    .max_w(px(440.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(primary_card)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("card-cycle-status")
                                    .label(if is_zh {
                                        "切换状态文案（触发词级动效）"
                                    } else {
                                        "Cycle status (word stagger)"
                                    })
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        entity_cycle.update(cx, |this, cx| {
                                            this.status_idx = this.status_idx.wrapping_add(1);
                                            cx.notify();
                                        });
                                    }),
                            )
                            .when_some(self.last_action.clone(), |el, note| {
                                el.child(
                                    div()
                                        .text_size(Typography::TEXT_XS)
                                        .text_color(colors.text_muted)
                                        .child(note),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(Spacing::S4)
                    .child(
                        div().flex_1().min_w(px(260.0)).child(
                            Card::new(
                                "card-ex-minimal",
                                if is_zh { "极简静态卡片" } else { "Minimal static card" },
                            )
                            .description(if is_zh {
                                "不传 details 时仅保留悬停抬升与轻阴影反馈，适合展示摘要与外链。"
                            } else {
                                "Without details, the card stays inline with hover lift and subtle shadow."
                            })
                            .body(move |_, _| {
                                div()
                                    .mt(Spacing::S3)
                                    .p(Spacing::S3)
                                    .rounded(Radii::CONTROL)
                                    .bg(colors.surface_muted)
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_secondary)
                                    .child(if is_zh {
                                        "正文插槽支持任意 GPUI 元素组合。"
                                    } else {
                                        "Body slot accepts any GPUI element subtree."
                                    })
                                    .into_any_element()
                            }),
                        ),
                    )
                    .child(
                        div().flex_1().min_w(px(260.0)).child(
                            Card::new(
                                "card-ex-quick",
                                if is_zh { "带快速查看详情" } else { "With quick-look details" },
                            )
                            .description(if is_zh {
                                "点击卡片可预览长文本与清单，无需跳转二级路由。"
                            } else {
                                "Click to inspect extended copy and metadata in place."
                            })
                            .meta(if is_zh { "架构评审" } else { "Architecture Review" })
                            .status(if is_zh { "待审阅 · 3 条批注" } else { "In review · 3 notes" })
                            .details(move |_, _| {
                                div()
                                    .child(if is_zh {
                                        "已验证亮暗主题、减动效模式与键盘 Escape 关闭。"
                                    } else {
                                        "Verified in light/dark themes, reduced motion, and Escape dismissal."
                                    })
                                    .into_any_element()
                            }),
                        ),
                    ),
            );

        ComponentDocPage::new(&CARD_DOC, preview)
    }
}
