//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `tag-input`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::TagInput;
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const TAG_INPUT_DOC: ComponentDoc = ComponentDoc {
    id: "tag-input",
    stage: "P4",
    registry_id: "tag-input",
    name: Bilingual::new("标签输入框 Tag input", "Tag input"),
    description: Bilingual::new(
        "自由输入的多标签胶囊字段：输入词条按 `Enter` 或 `,` 即刻生成胶囊，若输入已存在的重复标签则对该标签触发一次 `1.0 -> 1.06 -> 1.0` (`360ms`) 缩放脉冲回应；点击胶囊或在空草稿开头按 `Backspace` / `ArrowLeft` / `ArrowRight` 先选中标签，一枚强调色选中环 (`.ring`) 沿 `spring.morph` 在标签间滑行，再次按 `Backspace` / `Delete` 将其移除；当标签换行或退回上一行时，外框高度沿 `spring.smooth` 平滑追随。",
        "Freeform multi-tag pill input: pressing `Enter` or `,` mints a new tag pill (or pulses an existing duplicate `1.0 -> 1.06 -> 1.0` over `360ms`); clicking a pill or pressing `Backspace` / `ArrowLeft` / `ArrowRight` at the start of an empty draft picks a tag first, gliding an accent selection ring across pills on `spring.morph` before the next `Backspace` removes it; the shell height follows wrapped rows on `spring.smooth`.",
    ),
    preview_code: r#"TagInput::new("topics-tag-input", "仓库主题标签")
    .description("输入标签后按 Enter 或逗号添加；空草稿下按 Backspace 或左右方向键滑动选中环。")
    .placeholder("添加标签…")
    .value(tags.clone())
    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
        this.topics = next.to_vec();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "用户可以自由输入并创建新标签（如文章关键词、Git 仓库 Topic、收件人别名或环境变量过滤项）时。",
            "When users can type and mint arbitrary freeform tags (repository topics, keywords, recipient handles, filter tokens).",
        ),
        Bilingual::new(
            "需要两步安全退格删除（先高亮选中最后一枚胶囊，再按一次退格才真正删除）以防误删的标签编辑器。",
            "When two-step Backspace deletion (pick first with a gliding ring, delete on second Backspace) prevents accidental tag loss.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "标签只能从封闭的固定枚举列表中勾选——请改用 `MultiSelect` 或 `ChipGroup`。",
            "When tags must be chosen strictly from a closed preset catalog — use `MultiSelect` or `ChipGroup`.",
        ),
        Bilingual::new(
            "只需要输入单个字符串值——请改用 `Input`。",
            "When collecting a single plain text string — use `Input`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `TagInput::new(id, label)` 创建标签输入框，支持 `.default_value([...])` 非受控与 `.value([...])` + `.on_value_change(...)` 受控联动；底部辅助说明通过共享 `FieldMessage` 弹簧展开。",
        "Build with `TagInput::new(id, label)` in uncontrolled (`.default_value([...])`) or controlled (`.value([...])` + `.on_value_change(...)`) mode.",
    ),
    usage_code: r#"use arc_ui::TagInput;

TagInput::new("env-tags", "构建目标标签")
    .placeholder("输入平台标签后按 Enter…")
    .description("输入已存在的标签会触发脉冲提示而不会重复添加。")
    .default_value(["windows-x64", "macos-arm64", "linux-wayland"])"#,
    api_props: &[
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "字段顶部标签（`text-sm`, `font-medium`）。",
                "Field label rendered above the control (`text-sm`, `font-medium`).",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<Vec<SharedString>> / Vec<SharedString>",
            default: "None / []",
            description: Bilingual::new(
                "受控当前标签切片或非受控初始标签列表。",
                "Controlled tag slice or uncontrolled initial tag list.",
            ),
        },
        ApiPropDoc {
            name: "placeholder",
            ty: "SharedString",
            default: "\"Add a tag\"",
            description: Bilingual::new(
                "无标签且输入草稿为空时浮现的静音占位文案。",
                "Muted placeholder copy that rises in when both tags and draft text are empty.",
            ),
        },
        ApiPropDoc {
            name: "description",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "底部辅助说明，通过 `FieldMessage` 弹簧高度展开。",
                "Optional helper caption rendered via the spring-animated `FieldMessage` slot.",
            ),
        },
        ApiPropDoc {
            name: "disabled",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "禁用整个标签输入框（50% 不透明度）。",
                "Disables the tag input at 50% opacity.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&[SharedString], &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "新增或移除标签后回传最新的标签列表切片。",
                "Invoked with the updated tag slice whenever a tag is added or removed.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Enter / , (Comma)",
            action: Bilingual::new(
                "将当前草稿去首尾空格后添加为新标签；若大小写不敏感匹配到已有标签，则对该标签触发脉冲动画。",
                "Commits the trimmed draft as a new tag, or pulses the existing tag if it is a case-insensitive duplicate.",
            ),
        },
        KeyBindingDoc {
            key: "Backspace (空草稿)",
            action: Bilingual::new(
                "首次按下选中末尾标签并滑入选中环；已选中标签时再次按 `Backspace` 或 `Delete` 将其移除。",
                "First press picks the last tag with the gliding ring; pressing `Backspace` or `Delete` while picked removes it.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "在已创建的标签之间左右滑行移动选中环（向右越过末尾标签则回到输入框）。",
                "Glides the selection ring left or right across existing tags.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "取消当前标签的选中环高亮。",
                "Clears the active tag selection ring.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "每枚标签的 `22×22px` 删除按钮均声明 `\"Remove <tag>\"` 无障碍标签。",
            "Each tag's `22×22px` remove button carries an explicit `\"Remove <tag>\"` accessible label.",
        ),
        Bilingual::new(
            "减弱动画模式下，外框换行高度与选中环位置瞬切，重复标签省去缩放脉冲。",
            "Under `prefers-reduced-motion`, wrapped row height and selection ring jump directly and duplicate pulses are suppressed.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "跨胶囊滑行选中环 (`.ring`)：测量被选胶囊的实时 `(x, y, width, height)`，沿 `spring.morph (0.42s, bounce 0)` 在不同标签及折行之间平滑滑行。",
            "Gliding pick ring (`.ring`): measures the picked tag's resting box and glides `(x, y, width, height)` across tags and wrapped lines on `spring.morph`.",
        ),
        Bilingual::new(
            "外框折行弹簧与重复脉冲：`.control` 高度沿 `spring.smooth (0.40s, bounce 0)` 追随折行高度；重复输入已有标签时触发 `360ms` `ease.inOut` 的 `1.0 -> 1.06 -> 1.0` 脉冲回应。",
            "Wrapped row spring & duplicate pulse: `.control` height follows wrapped rows on `spring.smooth`, and duplicate entries pulse the existing tag to `1.06x` over `360ms`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "内部采用 `flex-wrap` 自动换行，输入框保留 `min-width: 96px` 弹性余量，标签过多时自动折入下一行并由弹簧撑开外框。",
        "Wraps tags automatically with a `96px` minimum trailing input flex slot, springing the outer frame as rows wrap.",
    )],
    performance: &[Bilingual::new(
        "仅在折行高度过渡、选中环位移或重复标签 `360ms` 脉冲窗口内请求动画帧，静止态零额外重绘。",
        "Requests animation frames only during height wrapping, ring gliding, or the `360ms` duplicate pulse window.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/tag-input/tag-input.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/tag-input/tag-input.tsx` & `.module.css`.",
    )],
};

pub struct TagInputStory {
    topics: Vec<SharedString>,
    empty_tags: Vec<SharedString>,
}

impl TagInputStory {
    pub fn new() -> Self {
        Self {
            topics: vec![
                "rust".into(),
                "gpui-kit".into(),
                "spring-physics".into(),
                "oklab".into(),
            ],
            empty_tags: Vec::new(),
        }
    }
}

impl Render for TagInputStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let topics = self.topics.clone();
        let empty_tags = self.empty_tags.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_start()
            .gap(Spacing::S5)
            .child(
                div().w(px(380.0)).child(
                    TagInput::new(
                        "story-tag-input-topics",
                        locale.text("仓库主题标签", "Repository topics"),
                    )
                    .description(locale.text(
                        "点击任意胶囊或按 Backspace / ← / → 观察强调色选中环滑行；输入 rust 按回车观察重复标签脉冲；添加更多标签观察折行高度弹簧。",
                        "Click any pill or press Backspace / Left / Right to glide the selection ring; type 'rust' + Enter to pulse the existing tag; add more tags to spring open a second row.",
                    ))
                    .placeholder(locale.text("输入标签后按 Enter 或逗号…", "Type a tag and press Enter or comma…"))
                    .value(topics)
                    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.topics = next.to_vec();
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().w(px(320.0)).child(
                    TagInput::new(
                        "story-tag-input-empty",
                        locale.text("空态起始示例", "Empty start example"),
                    )
                    .description(locale.text(
                        "删除全部标签后观察占位符自 +0.3em 柔和升起。",
                        "Remove all tags to watch the placeholder rise in from +0.3em.",
                    ))
                    .placeholder(locale.text("添加首个标签…", "Add your first tag…"))
                    .value(empty_tags)
                    .on_value_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.empty_tags = next.to_vec();
                        cx.notify();
                    })),
                ),
            );

        ComponentDocPage::new(&TAG_INPUT_DOC, preview).into_any_element()
    }
}
