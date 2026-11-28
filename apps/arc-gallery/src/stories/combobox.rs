//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `combobox`.

use arc_tokens::{ActiveArcLocale as _, Spacing};
use arc_ui::{Combobox, ComboboxOption};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const COMBOBOX_DOC: ComponentDoc = ComponentDoc {
    id: "combobox",
    stage: "P4",
    registry_id: "combobox",
    name: Bilingual::new("可搜索下拉框 Combobox", "Combobox"),
    description: Bilingual::new(
        "支持关键词实时过滤的单值下拉选择器：展开搜索时已选文案退居为静音 `placeholder` 而不凭空消失；过滤结果数量变化时，浮层列表容器通过 `AutoHeight`（`spring.smooth` 临界阻尼弹簧）平滑跟随高度；确认选中后文案从 `+0.35em` 与 `blur(4px)` 清晰落位，清空按钮 (`22×22px`) 沿 `spring.snappy` 在 `scale(0.6) ↔ 1.0` 之间缩放进退。",
        "Searchable single-value selector: while typing, the chosen label stays visible as muted placeholder copy; the floating listbox tracks its filtered height on `spring.smooth` (`AutoHeight`) so filtering never snaps; committing an option settles the label from `+0.35em` with `4px` blur sharpen, and the `22×22px` clear button springs between `scale(0.6)` and `1.0`.",
    ),
    preview_code: r#"Combobox::new("framework-combobox", "前端或桌面框架")
    .description("支持按名称或关键词（如 gpui、rust、react）实时过滤。")
    .placeholder("搜索或选择框架…")
    .value(selected_framework.clone())
    .options([
        ComboboxOption::new("gpui", "GPUI Kit (Rust 原生 GPU 界面)").keywords(["rust", "zed", "metal"]),
        ComboboxOption::new("nextjs", "Next.js (App Router)").keywords(["react", "ssr", "vercel"]),
        ComboboxOption::new("svelte", "SvelteKit").keywords(["compiler", "vite"]),
        ComboboxOption::new("solid", "SolidStart").keywords(["signals", "jsx"]),
    ])
    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
        this.framework = next.clone();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "选项列表较长（10–100+ 项）或带有别名/拼音/标签关键词，用户直接输入几个字符比滚动查找更快时。",
            "Choosing one item from a larger list (10–100+ items) or options tagged with alias keywords where typing is faster than scrolling.",
        ),
        Bilingual::new(
            "需要提供一键清空已选值并立即重新打开候选列表的表单字段。",
            "Fields that benefit from a one-click clear button that reopens the filtered candidate list.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "仅有 3–6 个一目了然的固定选项——请改用 `Select` 或 `SegmentedControl`，避免弹出输入光标干扰。",
            "Short lists of 3–6 obvious choices — use `Select` or `SegmentedControl` instead.",
        ),
        Bilingual::new(
            "需要多选并以标签胶囊展示——请改用 `MultiSelect` 或 `TagInput`。",
            "Selecting multiple tags at once — use `MultiSelect` or `TagInput`.",
        ),
    ],
    usage_intro: Bilingual::new(
        "通过 `Combobox::new(id, label)` 创建可搜索下拉框，使用 `ComboboxOption::new(value, label).keywords([...])` 注册展示文案与隐藏检索关键词；支持 `.value(...)` 受控与 `.default_value(...)` 非受控两种模式。",
        "Create with `Combobox::new(id, label)` and register options via `ComboboxOption::new(value, label).keywords([...])`. Supports both controlled (`.value(...)`) and uncontrolled (`.default_value(...)`) modes.",
    ),
    usage_code: r#"use arc_ui::{Combobox, ComboboxOption};

Combobox::new("timezone", "工作区时区")
    .placeholder("输入城市、UTC 偏移或缩写…")
    .default_value("asia-shanghai")
    .options([
        ComboboxOption::new("asia-shanghai", "UTC+08:00 · 上海 / 北京 (CST)")
            .keywords(["beijing", "shanghai", "china", "+8"]),
        ComboboxOption::new("asia-tokyo", "UTC+09:00 · 东京 (JST)")
            .keywords(["tokyo", "japan", "+9"]),
        ComboboxOption::new("europe-zurich", "UTC+01:00 · 苏黎世 (CET)")
            .keywords(["zurich", "switzerland", "+1"]),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "—",
            description: Bilingual::new(
                "顶部字段标签与无障碍名称。",
                "Field label rendered above the control and bound as accessible name.",
            ),
        },
        ApiPropDoc {
            name: "options",
            ty: "Vec<ComboboxOption>",
            default: "[]",
            description: Bilingual::new(
                "可检索选项集合；每项支持 `value`、`label`、`.disabled(bool)` 与 `.keywords([...])`。",
                "Searchable options with `value`, `label`, `.disabled(bool)`, and `.keywords([...])`.",
            ),
        },
        ApiPropDoc {
            name: "value / default_value",
            ty: "Option<SharedString>",
            default: "None",
            description: Bilingual::new(
                "受控当前值或非受控初始值；清空时回调传入空字符串 `\"\"`。",
                "Controlled current value or uncontrolled default value; clearing emits `\"\"`.",
            ),
        },
        ApiPropDoc {
            name: "placeholder",
            ty: "SharedString",
            default: "\"Search or select…\"",
            description: Bilingual::new(
                "未选中时的占位文案；若已有选中项，展开搜索时该选中项标签会暂存为静音 `placeholder`。",
                "Placeholder when empty; when an option is already selected, its label stays as muted placeholder copy while searching.",
            ),
        },
        ApiPropDoc {
            name: "empty_message",
            ty: "SharedString",
            default: "\"No matches found\"",
            description: Bilingual::new(
                "过滤结果为空时显示的提示文案。",
                "Status copy rendered when no option matches the current query.",
            ),
        },
        ApiPropDoc {
            name: "description / disabled",
            ty: "Option<SharedString> / bool",
            default: "None / false",
            description: Bilingual::new(
                "底部辅助说明与禁用开关。",
                "Optional bottom helper text and disabled state.",
            ),
        },
        ApiPropDoc {
            name: "on_value_change",
            ty: "Fn(&SharedString, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "选中选项或点击清空按钮时触发。",
                "Invoked when an option is chosen or the selection is cleared.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "未展开时打开候选浮层；已展开时在当前过滤后的可用选项间循环移动高亮。",
                "Opens the popover when closed, or cycles highlight through filtered enabled options.",
            ),
        },
        KeyBindingDoc {
            key: "Enter",
            action: Bilingual::new(
                "确认选中当前高亮项、清空检索词并收起浮层。",
                "Commits the highlighted option, clears the query, and closes the popover.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "放弃当前搜索词并关闭候选浮层，保留原已选值。",
                "Discards the active search query and closes the popover.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "主控容器声明 `Role::ComboBox`，候选列表声明 `Role::ListBox`，各候选项声明 `Role::ListBoxOption`；清空按钮带有 `\"Clear selection\"` 无障碍标签。",
            "Control exposes `Role::ComboBox`, floating list exposes `Role::ListBox` with `Role::ListBoxOption` rows, and the clear button carries `\"Clear selection\"`.",
        ),
        Bilingual::new(
            "减弱动画模式下，`AutoHeight` 高度瞬切，文案落位、清空按钮与空状态提示均省去位移、缩放与模糊。",
            "Under `prefers-reduced-motion`, `AutoHeight` resizes instantaneously and label settle, clear button, and empty state skip travel, scale, and blur.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "AutoHeight 列表高度弹簧：输入过滤导致匹配项增减时，外框高度沿 `spring.smooth (0.40s, bounce 0)` 平滑追随，消除菜单突兀跳变。",
            "`AutoHeight` listbox spring: as typing narrows or widens matches, the container height follows on `spring.smooth (0.40s, bounce 0)`.",
        ),
        Bilingual::new(
            "选中落位与清空按钮：确认选项后文案自 `y = +0.35em`、`blur(4px)` 沿 `duration.standard (240ms)` + `ease.enter` 升起落位；`22×22px` 清空按钮沿 `spring.snappy` 在 `scale(0.6) ↔ 1.0`（按压 `0.96`）之间进退；空状态行自 `y = +4px`、`blur(4px)` 柔和浮现。",
            "Settled label & clear button: chosen labels rise from `+0.35em` with `4px` blur sharpen over `240ms`; the `22×22px` clear button springs between `scale(0.6)` and `1.0` (`0.96` on press); the empty state rises from `+4px`.",
        ),
    ],
    responsive: &[Bilingual::new(
        "浮层锚定在触发框下方 `8px`（`Radii::PANEL` 26px），列表最大高度限制为 `300px` 并在超出时启用内部纵向滚动。",
        "Popover anchors `8px` below the control (`Radii::PANEL` 26px) with a `300px` max height and internal vertical scrolling.",
    )],
    performance: &[Bilingual::new(
        "内置独立 `InputState` 管理 IME 与光标，仅在搜索展开时挂载文本编辑视图，收起态仅渲染静态单行文本。",
        "Manages an internal `InputState` for IME and cursor handling, mounting the live editor only while open.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/combobox/combobox.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/combobox/combobox.tsx` & `.module.css`.",
    )],
};

pub struct ComboboxStory {
    framework: SharedString,
    timezone: SharedString,
}

impl ComboboxStory {
    pub fn new() -> Self {
        Self {
            framework: "gpui".into(),
            timezone: "".into(),
        }
    }
}

impl Render for ComboboxStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let framework = self.framework.clone();
        let timezone = self.timezone.clone();

        let preview = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .gap(Spacing::S5)
            .child(
                div().w(px(310.0)).child(
                    Combobox::new(
                        "story-combobox-framework",
                        locale.text("界面与渲染引擎", "UI & rendering engine"),
                    )
                    .description(locale.text(
                        "点击展开后可输入 rust / gpu / react / signals 等关键词过滤，观察 AutoHeight 弹簧高度。",
                        "Click and type keywords like rust / gpu / react / signals to see AutoHeight spring filtering.",
                    ))
                    .placeholder(locale.text("搜索或选择框架…", "Search or select a framework…"))
                    .empty_message(locale.text("未找到匹配的引擎", "No matching engine found"))
                    .value(framework)
                    .options([
                        ComboboxOption::new(
                            "gpui",
                            locale.text(
                                "GPUI Kit · Rust 原生 GPU 渲染",
                                "GPUI Kit · Rust GPU UI",
                            ),
                        )
                        .keywords(["rust", "zed", "metal", "directx", "gpu"]),
                        ComboboxOption::new(
                            "nextjs",
                            locale.text("Next.js · React 全栈框架", "Next.js · App Router"),
                        )
                        .keywords(["react", "vercel", "ssr", "typescript"]),
                        ComboboxOption::new(
                            "svelte",
                            locale.text("SvelteKit · 编译期响应式", "SvelteKit · Compiler UI"),
                        )
                        .keywords(["svelte", "vite", "runes"]),
                        ComboboxOption::new(
                            "solid",
                            locale.text("SolidStart · 细粒度信号", "SolidStart · Fine-grained Signals"),
                        )
                        .keywords(["signals", "jsx", "reactive"]),
                        ComboboxOption::new(
                            "tauri",
                            locale.text("Tauri 2.0 · 轻量系统 WebView", "Tauri 2.0 · Native WebView"),
                        )
                        .keywords(["rust", "desktop", "webview"]),
                        ComboboxOption::new(
                            "legacy-qt",
                            locale.text("Qt5 Legacy（已冻结）", "Qt5 Legacy (Frozen)"),
                        )
                        .keywords(["cpp", "qt"])
                        .disabled(true),
                    ])
                    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                        this.framework = next.clone();
                        cx.notify();
                    })),
                ),
            )
            .child(
                div().w(px(310.0)).child(
                    Combobox::new(
                        "story-combobox-timezone",
                        locale.text("调度时区", "Schedule timezone"),
                    )
                    .description(locale.text(
                        "支持城市名、国家或 UTC 偏移（如 +8、+9、utc）检索。",
                        "Search by city, country, or UTC offset (e.g. +8, +9, utc).",
                    ))
                    .placeholder(locale.text("输入城市或 UTC 偏移…", "Type city or UTC offset…"))
                    .empty_message(locale.text("无匹配时区", "No matching timezone"))
                    .value(timezone)
                    .options([
                        ComboboxOption::new(
                            "asia-shanghai",
                            locale.text(
                                "UTC+08:00 · 上海 / 北京 (CST)",
                                "UTC+08:00 · Shanghai / Beijing (CST)",
                            ),
                        )
                        .keywords(["china", "beijing", "shanghai", "+8", "cst"]),
                        ComboboxOption::new(
                            "asia-tokyo",
                            locale.text("UTC+09:00 · 东京 (JST)", "UTC+09:00 · Tokyo (JST)"),
                        )
                        .keywords(["japan", "tokyo", "+9", "jst"]),
                        ComboboxOption::new(
                            "europe-zurich",
                            locale.text("UTC+01:00 · 苏黎世 (CET)", "UTC+01:00 · Zurich (CET)"),
                        )
                        .keywords(["switzerland", "zurich", "+1", "cet"]),
                        ComboboxOption::new(
                            "america-sf",
                            locale.text(
                                "UTC-08:00 · 旧金山 (PST)",
                                "UTC-08:00 · San Francisco (PST)",
                            ),
                        )
                        .keywords(["usa", "california", "-8", "pst"]),
                    ])
                    .on_value_change(cx.listener(|this, next: &SharedString, _, cx| {
                        this.timezone = next.clone();
                        cx.notify();
                    })),
                ),
            );

        ComponentDocPage::new(&COMBOBOX_DOC, preview).into_any_element()
    }
}
