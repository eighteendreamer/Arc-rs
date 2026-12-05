//! React Bits Commit 原生展示，© David Haz，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Commit, CommitFile, Switch};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    base::StyledExt as _, div, prelude::*,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "commit",
    stage: "P6",
    registry_id: "commit",
    name: Bilingual::new("变更摘要卡片 Commit", "Commit summary card"),
    description: Bilingual::new(
        "Git 变更摘要：文件按目录分组折叠、头部总增删统计、可整体收起；Open diff 交给宿主。",
        "Git change summary: files group and fold by folder, header totals additions and deletions, the card collapses; Open diff is delegated to the host.",
    ),
    preview_code: r#"Commit::new("working-tree", [
    CommitFile::new("src/auth/verify.ts", 3, 2),
    CommitFile::new("README.md", 1, 0),
])
.on_open_diff(|_, _| { /* 打开 diff 视图 */ })"#,
    when_to_use: &[Bilingual::new(
        "AI 助手汇报改动、代码评审待办、工作区变更面板等需要「文件 × 增删」概览的场景。",
        "Agent change reports, review queues and worktree panels that need a files-times-deltas overview.",
    )],
    when_not_to_use: &[Bilingual::new(
        "需要真实 diff 内容展示时用 CodeBlock；逐行审阅用 TreeTable。",
        "Use CodeBlock for inline diff content and TreeTable for line-by-line review.",
    )],
    usage_intro: Bilingual::new(
        "输入一组 CommitFile 即得卡片：目录分组、折叠状态内部管理（可用 expanded 受控），增删合计与逐文件统计自动计算。",
        "Feed a list of CommitFile and the card handles the rest: folder groups, internal fold state (or controlled via expanded), automatic totals.",
    ),
    usage_code: r#"use arc_ui::{Commit, CommitFile};
Commit::new("commit-card", files)
    .heading("3 changed files")
    .expanded(false)
    .on_open_diff(|_, _| open_diff())"#,
    api_props: &[
        ApiPropDoc {
            name: "files",
            ty: "Vec<CommitFile>",
            default: "—",
            description: Bilingual::new(
                "变更文件列表：路径 + 增删行数；目录取最后一级 `/` 之前的部分。",
                "Changed files: path plus additions and deletions; the folder is everything before the last `/`.",
            ),
        },
        ApiPropDoc {
            name: "heading",
            ty: "Option<SharedString>",
            default: "N changed files",
            description: Bilingual::new(
                "头部标题；缺省按文件数生成单复数文案。",
                "Header title; defaults to a singular/plural count.",
            ),
        },
        ApiPropDoc {
            name: "open_label",
            ty: "SharedString",
            default: "Open diff",
            description: Bilingual::new(
                "Open diff 按钮文案；无回调时按钮降透明度并禁点。",
                "Open diff label; without a callback the button dims and ignores clicks.",
            ),
        },
        ApiPropDoc {
            name: "expanded",
            ty: "Option<bool>",
            default: "None",
            description: Bilingual::new(
                "受控展开态；缺省由内部状态管理折叠。",
                "Controlled expansion; leave out to let the card manage its own fold state.",
            ),
        },
        ApiPropDoc {
            name: "on_expanded_change",
            ty: "Fn(&mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "整卡展开/收起时回调，便于宿主同步状态。",
                "Fires when the card folds, so hosts can mirror the state.",
            ),
        },
        ApiPropDoc {
            name: "on_open_diff",
            ty: "Fn(&mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "Open diff 点击回调；diff 内容渲染由宿主决定。",
                "Open diff click callback; the host owns the diff view.",
            ),
        },
    ],
    keyboard: &[KeyBindingDoc {
        key: "Tab / Enter / Space",
        action: Bilingual::new(
            "Tab 聚焦目录、整卡折叠和 Open diff；Enter / Space 激活当前按钮。",
            "Tab focuses folders, the card toggle and Open diff; Enter / Space activates the focused button.",
        ),
    }],
    accessibility: &[Bilingual::new(
        "Region 语义 + data-test-id；文件夹行与 Open diff 均为可聚焦按钮。",
        "Region semantics with data-test-id; folder rows and Open diff are focusable buttons.",
    )],
    motion: &[Bilingual::new(
        "整卡和目录箭头均为收起向右、展开向下；旋转走共享 snappy 弹簧，支持反向续接；整卡内容 150ms 淡入，减弱动画时瞬时切换。",
        "Card and folder arrows point right when closed and down when open, using interruptible shared snappy springs; card content fades 150ms and reduced motion snaps instantly.",
    )],
    responsive: &[Bilingual::new(
        "卡片宽随容器，文件名截断显示、增删统计右对齐固定宽度。",
        "The card fills its container; names truncate and the +/- counts stay right-aligned.",
    )],
    performance: &[Bilingual::new(
        "静态卡片零动画帧；仅箭头弹簧未收敛或内容淡入时重绘，角度在渲染期采样。",
        "Idle cards request no frames; only active chevron springs or content fades repaint, with angles sampled at render time.",
    )],
    ai_notes: &[Bilingual::new(
        "GPUI 无 grid-rows 过渡，折叠为瞬时高度切换 + 150ms 内容淡入；文件类型图标着色复用 TreeView 的映射表。",
        "GPUI lacks grid-rows transitions so folding snaps with a 150ms content fade; file-type icon tones reuse the TreeView mapping.",
    )],
};

pub struct CommitStory {
    /// 预览集 A：多目录嵌套样例（默认展示）。
    rich_files: Vec<CommitFile>,
    /// 预览集 B：根级单文件（演示单复数标题与无分组形态）。
    single_file: Vec<CommitFile>,
    use_single: bool,
    force_collapsed: bool,
    message: SharedString,
}

impl CommitStory {
    pub fn new() -> Self {
        Self {
            rich_files: vec![
                CommitFile::new("src/components/ai/permission-grant.tsx", 42, 0),
                CommitFile::new("src/components/ai/trace-node.tsx", 18, 6),
                CommitFile::new("src/auth/verify-options.ts", 5, 2),
                CommitFile::new("src/auth/revocation-cache.ts", 18, 0),
                CommitFile::new("tests/auth/adversarial.test.ts", 7, 1),
                CommitFile::new("README.md", 1, 0),
            ],
            single_file: vec![CommitFile::new("DESIGN.md", 1, 0)],
            use_single: false,
            force_collapsed: false,
            message: "Toggle folders to fold groups · Open diff reports to the message line".into(),
        }
    }
}

impl Render for CommitStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;

        let expanded_host = cx.entity().clone();
        let diff_host = cx.entity().clone();
        let card = Commit::new(
            "commit-preview",
            if self.use_single {
                self.single_file.clone()
            } else {
                self.rich_files.clone()
            },
        )
        .expanded(!self.force_collapsed)
        .on_expanded_change(move |_, cx| {
            expanded_host.update(cx, |this, cx| {
                this.force_collapsed = !this.force_collapsed;
                cx.notify();
            });
        })
        .on_open_diff(move |_, cx| {
            diff_host.update(cx, |this, cx| {
                this.message = "Open diff requested · 预览仅演示回调，未打开真实仓库 diff".into();
                cx.notify();
            });
        });
        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S5)
            .p(Spacing::S4)
            .child(card);

        let panel = div()
            .id("commit-panel")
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
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_end()
                    .gap(Spacing::S3)
                    .child(
                        div().flex_1().min_w_0().child(
                            Switch::new("commit-dataset")
                                .label("Single-file sample")
                                .checked(self.use_single)
                                .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.use_single = *v;
                                    this.message = if *v {
                                        "One root file: plural-free heading, no folder groups"
                                            .into()
                                    } else {
                                        "Nested folders: groups fold independently".into()
                                    };
                                    cx.notify();
                                })),
                        ),
                    )
                    .child(
                        div().flex_1().min_w_0().child(
                            Switch::new("commit-collapsed")
                                .label("Start collapsed")
                                .checked(self.force_collapsed)
                                .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                                    this.force_collapsed = *v;
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::{ElementId, TestAppContext, test::TestWindowExt as _};

    fn part(name: &str) -> ElementId {
        ElementId::NamedChild(
            ElementId::from("commit-preview").into(),
            name.to_string().into(),
        )
    }

    #[gpui_kit::test]
    fn commit_preview_controls_and_diff_are_connected(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            arc_tokens::install_arc_theme(
                arc_tokens::ThemeMode::Light,
                arc_tokens::Accent::Neutral,
                cx,
            );
            arc_motion::set_reduced_motion(arc_motion::ReducedMotionChoice::Reduce, cx);
        });
        let (view, window) = cx.add_window_view(|_, _| CommitStory::new());
        window.update(|w, cx| {
            w.render_frame(cx);
            assert!(
                w.try_find("commit-preview").is_some(),
                "预览只能有一张接线后的卡片"
            );
            w.click(part("folder-src/auth"), cx);
            assert!(
                w.try_find(part("file-src/auth/verify-options.ts"))
                    .is_none()
            );
            assert!(
                w.try_find(part("file-src/components/ai/trace-node.tsx"))
                    .is_some()
            );
            w.click(part("folder-src/auth"), cx);
            assert!(
                w.try_find(part("file-src/auth/verify-options.ts"))
                    .is_some()
            );
            w.click(part("open-diff"), cx);
            assert_eq!(
                view.read(cx).message.as_ref(),
                "Open diff requested · 预览仅演示回调，未打开真实仓库 diff"
            );
            w.click(part("chevron"), cx);
            assert!(view.read(cx).force_collapsed);
            assert!(w.try_find(part("folder-src/auth")).is_none());
            w.click("commit-collapsed", cx);
            assert!(!view.read(cx).force_collapsed);
            assert!(w.try_find(part("folder-src/auth")).is_some());
            w.click("commit-dataset", cx);
            assert!(view.read(cx).use_single);
            assert!(w.try_find(part("file-DESIGN.md")).is_some());
            assert!(w.try_find(part("folder-src/auth")).is_none());
        });
    }
}
