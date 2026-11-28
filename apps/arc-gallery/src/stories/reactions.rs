//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `reactions`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Avatar, AvatarSize, Button, ButtonSize, ButtonVariant, Reaction, ReactionChange,
    ReactionOption, Reactions,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    assets::IconName,
    base::StyledExt as _,
    div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const REACTIONS_DOC: ComponentDoc = ComponentDoc {
    id: "reactions",
    stage: "P5",
    registry_id: "reactions",
    name: Bilingual::new("表情回应栏 Reactions", "Reactions"),
    description: Bilingual::new(
        "适用于评论、动态、版本发布说明与工单讨论的紧凑回应栏：每枚胶囊展示一个回应图标与等宽滚动数字（`RollingCount`），当前用户已点亮的回应采用主题强调色着色（`accent_subtle` 底色 + `45% accent` 边框 + `accent_strong` 文字）；点击胶囊切换自己的回应并触发图标动量脉冲（`KickIcon`，`stiffness: 420, damping: 39`，`+11` 速度叠加），计数归零的胶囊自动退场；尾部 `+` 按钮展开带 `spring.morph` 共享滑行高亮与底部状态说明的浮动选择器。",
        "A reaction bar for comments, posts, and release notes: each pill pairs an icon with a directional rolling count (`RollingCount`), tinting the viewer's own reactions with the active accent; tapping a pill adds an impulse kick (`stiffness: 420, damping: 39`, `+11` velocity) and removes pills whose count reaches zero, while the `+` button opens a compact picker tray with a gliding `spring.morph` highlight and caption.",
    ),
    preview_code: r#"Reactions::new(
    "release-reactions",
    [
        ReactionOption::new("heart", "喜欢", IconName::Heart),
        ReactionOption::new("star", "星标", IconName::Star),
        ReactionOption::new("thumbs-up", "赞同", IconName::ThumbsUp),
        ReactionOption::new("bell", "订阅更新", IconName::Bell),
        ReactionOption::new("check", "已验证", IconName::Check),
    ],
)
.value(reactions.clone())
.on_value_change(cx.listener(|this, (next, change): &(Vec<Reaction>, ReactionChange), _, cx| {
    this.reactions = next.clone();
    cx.notify();
}))"#,
    when_to_use: &[
        Bilingual::new(
            "版本发布日志、PR 评审评论、讨论帖或团队公告下方，让成员以单次点击快速表达“已阅、赞同、庆祝或收藏”，而无需发送大量“+1”回复刷屏。",
            "Below release notes, PR comments, discussion posts, or team announcements so people can acknowledge quickly without noisy '+1' replies.",
        ),
        Bilingual::new(
            "需要清晰区分“他人已点但自己未点”（中性表面）与“包含自己已点”（强调色边框与底色）的协作反馈场景。",
            "Collaborative feedback where the viewer's own reactions must stand out clearly from others' reactions.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "二元点赞/收藏按钮（仅单个动作）请直接使用 `Button` 或 `ToggleGroup`；需要结构化评分请使用 `Rating`。",
        "For a single binary like/bookmark button use `Button` or `ToggleGroup`; for structured star ratings use `Rating`.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Reactions::new(id, options)` 传入可选回应列表（按选择器顺序），搭配 `.default_value([...])`（非受控）或 `.value([...])` + `.on_value_change(...)`（受控）管理当前激活的回应列表。任何 `count == 0` 的回应都会自动从回应栏隐藏。",
        "Construct with `Reactions::new(id, options)` and manage active reactions either uncontrolled via `.default_value([...])` or controlled via `.value([...])` + `.on_value_change(...)`. Any reaction whose `count` drops to `0` automatically leaves the bar.",
    ),
    usage_code: r#"use arc_ui::{Reaction, ReactionOption, Reactions};

Reactions::new(
    "comment-reactions",
    [
        ReactionOption::new("heart", "Love", IconName::Heart),
        ReactionOption::new("thumbs-up", "Thumbs up", IconName::ThumbsUp),
        ReactionOption::new("star", "Star", IconName::Star),
    ],
)
.default_value([
    Reaction::new("heart", 12, true),
    Reaction::new("thumbs-up", 5, false),
])"#,
    api_props: &[
        ApiPropDoc {
            name: "options",
            ty: "Vec<ReactionOption>",
            default: "required",
            description: Bilingual::new(
                "浮动选择器提供的全部回应选项（包含 `id`、`label` 说明文案与 `icon` 图标），按传入顺序排列。",
                "Every reaction the picker offers (`id`, `label`, `icon`), displayed in picker order.",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<Vec<Reaction>> / Vec<Reaction>",
            default: "None / []",
            description: Bilingual::new(
                "受控或非受控的当前回应数组（`{ id, count, reacted }`）；胶囊保持数组顺序，且 `count == 0` 的项自动移除。",
                "Controlled or uncontrolled reactions (`{ id, count, reacted }`); pills preserve array order and leave when `count` hits zero.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&(Vec<Reaction>, ReactionChange), &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "当点击胶囊或从选择器挑选回应时触发，返回更新后的 `Vec<Reaction>` 以及本次变更 `{ id, reacted }`。",
                "Called with the updated `Vec<Reaction>` and the `{ id, reacted }` delta whenever a pill or picker option is toggled.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在已展开的回应选择器（Picker）内循环移动焦点，共享高亮圆盘沿 `spring.morph` 同步滑行。",
                "Cycles focus across options inside the open picker tray while the shared highlight glides on `spring.morph`.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "在回应选择器内跳转到第 1 个或最后 1 个回应选项。",
                "Jumps to the first or last reaction option inside the picker tray.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "切换当前聚焦的回应选项并关闭选择器。",
                "Toggles the focused reaction option and closes the picker.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "关闭浮动回应选择器。",
                "Closes the floating reaction picker tray.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "回应栏声明 `Role::Group`，每枚已选胶囊通过强调色底色 + 高对比边框双重标识（不单靠颜色区分）。",
            "The bar exposes `Role::Group`, and reacted pills pair `accent_subtle` fill with a higher-contrast mixed border.",
        ),
        Bilingual::new(
            "浮动选择器底部带实时状态说明行（`caption`），展示当前悬停/聚焦图标的语义名称，若已回应还会前置勾选图标 `✓`，让图标永远不必靠猜。",
            "A bottom caption inside the picker names the hovered or focused icon and prefixes a checkmark `✓` when already reacted, so an icon never has to explain itself.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "冲量图标弹跳（`KickIcon`）：点亮回应时并非播放死板的关键帧，而是向物理弹簧（`stiffness: 420, damping: 39`）注入 `+11` 的缩放初速度冲量，过冲后回落到 `1.0`；连续快速点击会叠加动量而非重置。",
            "Impulse `KickIcon`: adding a reaction injects `+11` scale velocity into a `stiffness: 420, damping: 39` spring so rapid taps add momentum instead of restarting a keyframe.",
        ),
        Bilingual::new(
            "方向性数字滚轮（`RollingCount`）：数字随增减方向上下滚入，同时计数槽位宽度在位数变化（如 `9 -> 10`）时沿 `motion.spring.morph` 平滑伸缩。",
            "Directional `RollingCount`: digits slide in the direction the count moved while the count slot width springs on `motion.spring.morph` when crossing digit boundaries (`9 -> 10`).",
        ),
        Bilingual::new(
            "选择器共享高亮：选择器内的 `40px × 40px` 圆形高亮底板沿 `motion.spring.morph` 在选项间滑行，当前激活图标以 `motion.spring.snappy` 放大至 `1.14x` 并微抬 `-1px`。",
            "Picker highlight glide: the `40px × 40px` highlight disc glides across options on `motion.spring.morph`, while the active icon lifts `-1px` and scales to `1.14x` on `motion.spring.snappy`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "胶囊行支持 `flex_wrap` 自动折行；浮动选择器自动测量触发器屏幕坐标并夹取在视口安全边距（`12px`）内。",
        "The pill bar wraps cleanly across multiple rows; the floating picker measures trigger bounds and clamps within `12px` of the viewport edge.",
    )],
    performance: &[Bilingual::new(
        "浮动选择器仅在 `open == true` 时通过 `deferred` 挂载；静止状态下无后台定时器。",
        "The floating picker mounts via `deferred` only while open; zero background timers at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/reactions/reactions.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/reactions/reactions.tsx` & `.module.css`.",
    )],
};

pub struct ReactionsStory {
    reactions: Vec<Reaction>,
    last_event_zh: SharedString,
    last_event_en: SharedString,
}

impl ReactionsStory {
    pub fn new() -> Self {
        Self {
            reactions: Self::default_reactions(),
            last_event_zh: SharedString::from("点击已有回应胶囊或点击 + 从选择器添加新回应（体验 9 ↔ 10 位数弹簧变形）"),
            last_event_en: SharedString::from("Click any pill to toggle your reaction, or click + to pick from the tray (try crossing 9 ↔ 10)"),
        }
    }

    fn default_reactions() -> Vec<Reaction> {
        vec![
            Reaction::new("heart", 9, false),
            Reaction::new("thumbs-up", 14, true),
            Reaction::new("star", 4, false),
            Reaction::new("bell", 1, true),
        ]
    }
}

impl Render for ReactionsStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let options = [
            ReactionOption::new("heart", locale.text("喜欢", "Love"), IconName::Heart),
            ReactionOption::new(
                "thumbs-up",
                locale.text("赞同", "Thumbs up"),
                IconName::ThumbsUp,
            ),
            ReactionOption::new("star", locale.text("星标收藏", "Star"), IconName::Star),
            ReactionOption::new(
                "bell",
                locale.text("订阅跟进", "Subscribe"),
                IconName::Bell,
            ),
            ReactionOption::new(
                "check",
                locale.text("已验证通过", "Verified"),
                IconName::Check,
            ),
            ReactionOption::new(
                "thumbs-down",
                locale.text("有疑问", "Question"),
                IconName::ThumbsDown,
            ),
        ];

        let status_text = match locale {
            arc_tokens::Locale::ZhCn => self.last_event_zh.clone(),
            arc_tokens::Locale::EnUs => self.last_event_en.clone(),
        };

        let preview = div()
            .w_full()
            .max_w(px(540.0))
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .w_full()
                    .p(Spacing::S4)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(Spacing::S2)
                                    .child(
                                        Avatar::new("story-reactions-avatar", "Elia Kuratli")
                                            .size(AvatarSize::Sm),
                                    )
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_SM)
                                            .font_semibold()
                                            .text_color(colors.foreground)
                                            .child("Elia Kuratli"),
                                    )
                                    .child(
                                        div()
                                            .text_size(Typography::TEXT_XS)
                                            .text_color(colors.text_muted)
                                            .child(locale.text("发布于 12 分钟前", "12m ago")),
                                    ),
                            )
                            .child(
                                Button::new("story-reactions-reset")
                                    .label(locale.text("重置计数", "Reset"))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reactions = Self::default_reactions();
                                        this.last_event_zh =
                                            SharedString::from("已重置回应计数");
                                        this.last_event_en =
                                            SharedString::from("Reset reaction counts");
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .text_color(colors.text_secondary)
                            .child(locale.text(
                                "Arc-rs P5 阶段现已支持长按确认按钮（Hold to confirm）、收件箱式滑动操作列表（Swipe actions）与冲量表情回应栏（Reactions）。试试点击「喜欢 (9)」观察 9 → 10 的宽度弹簧与数字滚轮！",
                                "Arc-rs P5 now includes Hold to confirm, Swipe actions, and Reactions. Try clicking Love (9) to see the 9 -> 10 width spring and rolling digits, or click Subscribe (1) to see a zero-count pill leave!",
                            )),
                    )
                    .child(
                        Reactions::new("story-reactions-bar", options)
                            .label(locale.text("发布说明回应", "Release note reactions"))
                            .value(self.reactions.clone())
                            .on_value_change(cx.listener(
                                |this, (next, change): &(Vec<Reaction>, ReactionChange), _, cx| {
                                    this.reactions = next.clone();
                                    this.last_event_zh = SharedString::from(format!(
                                        "{}了「{}」（当前共 {} 类回应）",
                                        if change.reacted { "添加" } else { "移除" },
                                        change.id,
                                        this.reactions.len()
                                    ));
                                    this.last_event_en = SharedString::from(format!(
                                        "{} \"{}\" ({} active reaction types)",
                                        if change.reacted { "Added" } else { "Removed" },
                                        change.id,
                                        this.reactions.len()
                                    ));
                                    cx.notify();
                                },
                            )),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(status_text),
            );

        ComponentDocPage::new(&REACTIONS_DOC, preview).into_any_element()
    }
}
