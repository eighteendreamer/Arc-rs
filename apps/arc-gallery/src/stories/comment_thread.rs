//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `comment-thread`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Badge, BadgeTone, CommentAuthor, CommentThread, ThreadComment, count_comment_tree};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const COMMENT_THREAD_DOC: ComponentDoc = ComponentDoc {
    id: "comment-thread",
    stage: "P6",
    registry_id: "comment-thread",
    name: Bilingual::new("评论串 Comment thread", "Comment thread"),
    description: Bilingual::new(
        "面向设计评审、文档批注与代码审查的嵌套讨论串：支持深度受限（默认 `max_depth = 2`）的左侧导轨回复树、可折叠子回复分支（收起时展示参与人头像栈）、`@Full Name` 提及高亮与输入框自动补全建议、表情回应切换、本人评论行内编辑与二次确认删除（含子回复时自动软删除为占位提示），以及将整串评论折叠为单行芯片的 `Resolve / Reopen` 工作流。",
        "A nested discussion thread for design reviews and document annotations: depth-capped replies (`max_depth = 2`) hanging from a quiet rail, collapsible branches with participant avatar stacks, `@Full Name` mention highlighting and composer autocomplete, emoji reactions, author inline edit & two-step delete (soft-deleting when replies exist), and a `Resolve / Reopen` chip fold.",
    ),
    preview_code: r#"CommentThread::new("hero-review", current_user, comments)
    .title("Hero headline contrast")
    .resolved(is_resolved)
    .on_comments_change(|next, _, _| ...)
    .on_resolved_change(|flag, _, _| ...)"#,
    when_to_use: &[
        Bilingual::new(
            "针对文档段落、设计画板元素或 PR 变更的异步评审讨论，需要明确的“已解决”闭环状态。",
            "Asynchronous review threads tied to a document section, canvas node, or PR diff that need a clear resolved state.",
        ),
        Bilingual::new(
            "需要回复嵌套、作者编辑/删除自身评论与 `@提及` 协作者的场景。",
            "Discussions requiring nested replies, author edit/delete, and `@mention` notifications.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "高频率、扁平时间流式的即时聊天或客服窗口请使用 `Chat thread`。",
        "Use `Chat thread` for real-time chronological messaging without nested reply trees.",
    )],
    usage_intro: Bilingual::new(
        "组件以受控方式接收 `comments: Vec<ThreadComment>` 与 `resolved: bool`，所有增删改与表情操作均通过 `on_comments_change` 返回全新不可变树。",
        "Pass controlled `comments: Vec<ThreadComment>` and `resolved: bool`; every mutation returns a fresh tree via `on_comments_change`.",
    ),
    usage_code: r#"use arc_ui::{CommentAuthor, CommentThread, ThreadComment};

let me = CommentAuthor::new("me", "Alex Rivera");
CommentThread::new("review-1", me, comments)
    .title("Navigation spacing")
    .max_depth(2)
    .on_comments_change(|next, _, _| set_comments(next))
    .on_resolved_change(|resolved, _, _| set_resolved(resolved))"#,
    api_props: &[
        ApiPropDoc {
            name: "current_user / comments / title",
            ty: "CommentAuthor / Vec<ThreadComment> / Option<SharedString>",
            default: "required / [] / None",
            description: Bilingual::new(
                "当前编辑者（仅其本人评论显示 Edit/Delete）、评论树数据与顶部讨论主题。",
                "Active user (enables Edit/Delete on own comments), comment tree, and optional thread title.",
            ),
        },
        ApiPropDoc {
            name: "resolved / max_depth / people",
            ty: "bool / usize / Option<Vec<CommentAuthor>>",
            default: "false / 2 / None",
            description: Bilingual::new(
                "是否处于已解决折叠芯片状态、最大嵌套深度及可 `@` 提及的成员名单。",
                "Resolved chip state, maximum reply nesting depth, and mentionable author list.",
            ),
        },
        ApiPropDoc {
            name: "on_comments_change / on_resolved_change",
            ty: "Callbacks",
            default: "None",
            description: Bilingual::new(
                "评论树发生回复、编辑、删除或回应变化时触发，以及解决/重新打开状态切换回调。",
                "Called with the updated comment tree on any mutation, and when toggling resolved state.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Ctrl+Enter / Cmd+Enter",
        action: Bilingual::new(
            "在底部评论输入框中快捷提交当前评论或回复。",
            "Submits the active comment or reply from the composer.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "根容器暴露 `Role::Region`，所有折叠切换、反应胶囊、编辑/删除与 Resolve/Reopen 按钮均暴露 `Role::Button`。",
        "Root exposes `Role::Region` with `Role::Button` on reply toggles, reactions, inline edit/delete, and resolve controls.",
    )],
    motion: &[Bilingual::new(
        "回复分支以高度弹簧和透明度过渡展开/收起，箭头采用 snappy 弹簧旋转；编辑、删除确认与表情面板切换时淡入并平滑调整高度，回应计数滚动更新；Resolve / Reopen 将完整卡片与紧凑摘要之间做高度过渡。统一遵循慢放和减弱动画。原生版使用淡入与裁剪替代网页的内容模糊，尚不包含已删除评论/表情胶囊的保留退场。",
        "Reply branches spring their height and fade with a snappy chevron; editor, delete prompt, and picker fade in while height adapts; reaction counts roll, and Resolve/Reopen morphs the card height. Honors slow motion and reduced motion. Native fades/clips replace web content blur; removed comments/reaction pills do not retain exit presence yet.",
    )],
    responsive: &[Bilingual::new(
        "回复分支沿 `24px` 左侧导轨缩进并限制最大深度为 `2`，避免窄屏出现过度挤压。",
        "Replies indent along a `24px` rail and clamp at `max_depth = 2` so deep discussions stay readable on narrow widths.",
    )],
    performance: &[Bilingual::new(
        "树遍历、计数、软删除与 `@mention` 分词均为纯函数，便于单测验证与状态快照回放。",
        "Tree traversal, counting, soft-deletion, and `@mention` tokenization are pure functions with deterministic outputs.",
    )],
    ai_notes: &[Bilingual::new(
        "删除带有子回复的评论时不要直接抹除子树——保留 `This comment was deleted` 静默占位符以维护上下文连续性。",
        "Deleting a comment that has replies preserves a quiet placeholder instead of orphaning or erasing child replies.",
    )],
};

pub struct CommentThreadStory {
    current_user: CommentAuthor,
    comments: Vec<ThreadComment>,
    resolved: bool,
}

impl CommentThreadStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        let alex = CommentAuthor::new("alex", "Alex Rivera");
        let clara = CommentAuthor::new("clara", "Clara Wu");
        let jonas = CommentAuthor::new("jonas", "Jonas Berg");

        let comments = vec![
            ThreadComment::new(
                "c1",
                clara.clone(),
                "Could we tighten the top padding on the pricing header? @Alex Rivera what do you think?",
                "2h",
            )
            .reaction("👀", vec!["alex"])
            .reply(
                ThreadComment::new(
                    "c2",
                    alex.clone(),
                    "Good catch @Clara Wu — switching from Spacing::S8 to Spacing::S6 aligns it with the cards below.",
                    "1h",
                )
                .reaction("👍", vec!["clara", "jonas"]),
            )
            .reply(ThreadComment::new(
                "c3",
                jonas,
                "Verified in Dark mode too, contrast looks great.",
                "25m",
            )),
        ];

        Self {
            current_user: alex,
            comments,
            resolved: false,
        }
    }
}

impl Render for CommentThreadStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let total = count_comment_tree(&self.comments);

        let e_comments = cx.entity().clone();
        let e_resolved = cx.entity().clone();

        let thread = CommentThread::new(
            "story-comment-thread-demo",
            self.current_user.clone(),
            self.comments.clone(),
        )
        .title("Hero headline & spacing")
        .resolved(self.resolved)
        .placeholder(if locale == Locale::ZhCn {
            "输入评论或键入 @ 提及成员（Ctrl+Enter 提交）..."
        } else {
            "Reply, or type @ to mention someone (Ctrl+Enter to send)..."
        })
        .on_comments_change(move |next, _, cx| {
            e_comments.update(cx, |this, cx| {
                this.comments = next;
                cx.notify();
            });
        })
        .on_resolved_change(move |flag, _, cx| {
            e_resolved.update(cx, |this, cx| {
                this.resolved = flag;
                cx.notify();
            });
        });

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Badge::new(
                            "story-comment-count",
                            format!(
                                "{}: {}",
                                if locale == Locale::ZhCn {
                                    "活跃评论"
                                } else {
                                    "Comments"
                                },
                                total
                            ),
                        )
                        .tone(BadgeTone::Info),
                    )
                    .child(
                        Badge::new(
                            "story-comment-status",
                            if self.resolved {
                                if locale == Locale::ZhCn {
                                    "已解决"
                                } else {
                                    "Resolved"
                                }
                            } else if locale == Locale::ZhCn {
                                "讨论中"
                            } else {
                                "Open"
                            },
                        )
                        .tone(if self.resolved {
                            BadgeTone::Success
                        } else {
                            BadgeTone::Neutral
                        }),
                    ),
            )
            .child(thread);

        ComponentDocPage::new(&COMMENT_THREAD_DOC, preview).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{ElementId, TestAppContext, px, size, test::TestWindowExt as _};
    use std::time::Duration;

    fn action(name: &str) -> ElementId {
        ElementId::Name(
            format!(
                "arc-cm-{name}-{:?}",
                ElementId::from("story-comment-thread-demo")
            )
            .into(),
        )
    }

    #[gpui_kit::test]
    fn comment_thread_gallery_resolve_animates_inside_fixed_preview(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::set_locale(Locale::ZhCn, cx);
            arc_tokens::install_arc_theme(
                arc_tokens::ThemeMode::Light,
                arc_tokens::Accent::Neutral,
                cx,
            );
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Allow, cx);
        });
        let (view, window) = cx.add_window_view(|_, cx| CommentThreadStory::new(cx));
        window.simulate_resize(size(px(1000.0), px(1200.0)));
        let shell = ElementId::NamedChild(
            ElementId::from("story-comment-thread-demo").into(),
            "thread-height".into(),
        );
        let (frame, before) = window.update(|w, cx| {
            for _ in 0..5 {
                w.render_frame(cx);
            }
            let frame = w.find("doc-preview-frame-comment-thread").bounds();
            let before = w.find(shell.clone()).bounds().size.height;
            w.click(action("resolve"), cx);
            (frame, before)
        });
        window.executor().advance_clock(Duration::from_millis(100));
        let middle = window.update(|w, cx| {
            w.render_frame(cx);
            assert!(view.read(cx).resolved);
            assert_eq!(w.find("doc-preview-frame-comment-thread").bounds(), frame);
            w.find(shell.clone()).bounds().size.height
        });
        window.executor().advance_clock(Duration::from_millis(1500));
        let after = window.update(|w, cx| {
            w.render_frame(cx);
            w.render_frame(cx);
            let after = w.find(shell.clone()).bounds().size.height;
            w.click(action("reopen"), cx);
            assert!(!view.read(cx).resolved);
            after
        });
        assert!(
            before > middle && middle > after,
            "{before:?} > {middle:?} > {after:?}"
        );
    }
}
