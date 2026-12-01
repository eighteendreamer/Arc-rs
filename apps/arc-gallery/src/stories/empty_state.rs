//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `empty-state`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing};
use arc_ui::{Button, ButtonSize, ButtonVariant, EmptyState};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, assets::IconName, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const EMPTY_STATE_DOC: ComponentDoc = ComponentDoc {
    id: "empty-state",
    stage: "P6",
    registry_id: "empty-state",
    name: Bilingual::new("空状态 Empty state", "Empty state"),
    description: Bilingual::new(
        "用于列表无数据、搜索无命中或尚未配置数据源时的居中空态容器。当图标、标题或说明动态切换（例如从「收件箱已清空」切换为「未找到匹配结果」或「工作区尚无文件」）时，容器高度通过 `motion.spring.smooth` 平滑形变，图标缩放交叉淡入，标题与描述文案垂直微移替换，避免突兀跳变。",
        "A centered placeholder for empty lists, zero search results, or first-run states. When icon, title, or description swaps dynamically, the container height morphs on `motion.spring.smooth`, the icon cross-fades with subtle scale, and copy slides smoothly into place.",
    ),
    preview_code: r#"EmptyState::new(
    "projects-empty",
    "No projects yet",
    "Create your first workspace to start tracking releases.",
)
.icon(IconName::Folder)
.action(|_, _| Button::new("create").label("New project").into_any_element())"#,
    when_to_use: &[
        Bilingual::new(
            "首次使用引导、筛选/搜索结果为空、权限不足或网络离线时的占位反馈，可附带明确的下一步引导按钮。",
            "First-run onboarding, empty search/filter results, or offline placeholders with a clear next action.",
        ),
        Bilingual::new(
            "同一块内容区域会在多种空态原因之间切换（例如搜索关键词改变导致文案变化）并希望保持高度平滑过渡的场景。",
            "Regions that transition between distinct empty reasons while preserving smooth container height.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "需要常驻页面顶部或行内警示的错误/提示条请使用 `Alert`；正在加载尚未返回结果时请使用 `Skeleton`。",
        "Use `Alert` for inline banners or errors, and `Skeleton` while data is still loading.",
    )],
    usage_intro: Bilingual::new(
        "调用 `EmptyState::new(id, title, description)` 创建空态，链式补充 `.icon(IconName)`、`.action(...)` 与 `.label(...)`（无障碍区域名）。",
        "Instantiate via `EmptyState::new(id, title, description)` and attach `.icon(IconName)`, `.action(...)`, and `.label(...)`.",
    ),
    usage_code: r#"use arc_ui::{Button, EmptyState};
use gpui_kit::assets::IconName;

EmptyState::new(
    "search-empty",
    "No matching results",
    "Try clearing one or more filters.",
)
.icon(IconName::Search)
.action(|_, _| Button::new("reset").label("Clear filters").into_any_element())"#,
    api_props: &[
        ApiPropDoc {
            name: "title / description",
            ty: "SharedString / SharedString",
            default: "required",
            description: Bilingual::new(
                "主标题与补充说明文案（最大行宽 `380px`）；内容变更时触发平滑垂直替换。",
                "Primary headline and secondary copy (max `380px` measure) with smooth swap transitions.",
            ),
        },
        ApiPropDoc {
            name: "icon",
            ty: "IconName",
            default: "IconName::Folder",
            description: Bilingual::new(
                "渲染在 `48x48px` 圆角图标容器中的矢量图标；切换图标时自动触发缩放交叉淡入。",
                "Vector icon rendered inside the `48x48px` badge; swapping icons triggers a scale cross-fade.",
            ),
        },
        ApiPropDoc {
            name: "action",
            ty: "Option<Fn(&mut Window, &mut App) -> AnyElement>",
            default: "None",
            description: Bilingual::new(
                "底部主操作或次级操作按钮组插槽。",
                "Bottom CTA button or action row slot.",
            ),
        },
        ApiPropDoc {
            name: "label",
            ty: "Option<SharedString>",
            default: "title",
            description: Bilingual::new(
                "覆盖 `Role::Region` 的无障碍标签，默认回退至 `title`。",
                "Accessible region label overriding the default `title`.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[
        Bilingual::new(
            "根节点带有 `Role::Region` 与语义标签；操作区按钮保持自然 Tab 焦序。",
            "Root carries `Role::Region` with an accessible label; action controls remain in natural keyboard focus order.",
        ),
        Bilingual::new(
            "开启 `prefers-reduced-motion` 时跳过图标缩放、文案位移动画与高度弹簧过渡。",
            "Skips icon scale, text slide, and spring height morph under `prefers-reduced-motion`.",
        ),
    ],
    motion: &[Bilingual::new(
        "图标切换在 `240ms` 内缩放交叉淡入；标题与说明文案以 `200ms` 升降切换；整体高度借助 `on_children_prepainted` 实测并由 `motion.spring.smooth` 平滑插值。",
        "Icon swaps cross-fade with scale over `240ms`; title and description slide over `200ms`; container height is measured via `on_children_prepainted` and interpolated with `motion.spring.smooth`.",
    )],
    responsive: &[Bilingual::new(
        "说明文本自动约束在 `380px` 舒适阅读行宽内，在不同容器宽度下均居中排版。",
        "Description copy constrains to a `380px` measure and stays centered across all container widths.",
    )],
    performance: &[Bilingual::new(
        "仅在图标或文案切换期间驱动高度弹簧与交叉淡入，静止时零帧调度。",
        "Animates only during icon/copy swaps; idle state schedules zero animation frames.",
    )],
    ai_notes: &[Bilingual::new(
        "完整移植自 `empty-state.tsx`：导出 `EmptyState`、`empty_state_copy_sample` 与 `empty_state_icon_sample`。",
        "Faithful port of `empty-state.tsx`, exporting `EmptyState`, `empty_state_copy_sample`, and `empty_state_icon_sample`.",
    )],
};

pub struct EmptyStateStory {
    mode: usize,
}

impl EmptyStateStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self { mode: 0 }
    }
}

impl Render for EmptyStateStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let states: &[(&str, &str, &str, &str, IconName)] = &[
            (
                "收件箱已清空",
                "All caught up",
                "所有待处理的评审与提及都已经完成，稍后有新动态时会出现在这里。",
                "Every review and mention has been resolved. New activity will appear here automatically.",
                IconName::Check,
            ),
            (
                "未找到匹配的组件",
                "No matching components",
                "没有找到符合当前关键词与筛选条件的记录，试试清空筛选条件或换个关键词。",
                "Nothing matched the active query and filters. Try broadening your search or clearing filters.",
                IconName::Search,
            ),
            (
                "工作区尚无文件",
                "No files in workspace",
                "拖入设计资源或点击下方按钮新建第一个组件文档。",
                "Drop assets here or create your first component document using the action below.",
                IconName::Folder,
            ),
        ];

        let (title_zh, title_en, desc_zh, desc_en, icon_name) = states[self.mode % states.len()];

        let mut switcher = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(Spacing::S2);
        for (idx, (t_zh, t_en, _, _, _)) in states.iter().enumerate() {
            let entity = cx.entity().clone();
            let active = idx == self.mode;
            switcher = switcher.child(
                Button::new(format!("empty-mode-{idx}"))
                    .label(if is_zh { *t_zh } else { *t_en })
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ButtonSize::Sm)
                    .on_click(move |_, _, cx| {
                        entity.update(cx, |this, cx| {
                            this.mode = idx;
                            cx.notify();
                        });
                    }),
            );
        }

        let entity_reset = cx.entity().clone();
        let empty = EmptyState::new(
            "empty-state-preview",
            if is_zh { title_zh } else { title_en },
            if is_zh { desc_zh } else { desc_en },
        )
        .icon(icon_name)
        .action(move |_, _| {
            let e = entity_reset.clone();
            Button::new("empty-next-state")
                .label(if is_zh {
                    "切换下一个空态"
                } else {
                    "Next state"
                })
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(move |_, _, cx| {
                    e.update(cx, |this, cx| {
                        this.mode = (this.mode + 1) % 3;
                        cx.notify();
                    });
                })
                .into_any_element()
        });

        let preview = div()
            .w_full()
            .max_w(px(560.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(switcher)
            .child(
                div()
                    .w_full()
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(empty),
            )
            .child(
                div()
                    .w_full()
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(
                        EmptyState::new(
                            "empty-state-minimal",
                            if is_zh {
                                "暂无运行日志"
                            } else {
                                "No activity logs"
                            },
                            if is_zh {
                                "当工作流开始执行后，实时日志会显示在此处。"
                            } else {
                                "Live execution logs will stream here once a run starts."
                            },
                        )
                        .icon(IconName::File),
                    ),
            );

        ComponentDocPage::new(&EMPTY_STATE_DOC, preview)
    }
}
