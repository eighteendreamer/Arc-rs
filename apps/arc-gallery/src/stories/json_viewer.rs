//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P6 `json-viewer`.

use arc_tokens::{ActiveArcLocale as _, Locale, Spacing};
use arc_ui::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, JsonValue, JsonViewer};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const JSON_VIEWER_DOC: ComponentDoc = ComponentDoc {
    id: "json-viewer",
    stage: "P6",
    registry_id: "json-viewer",
    name: Bilingual::new("JSON 查看器 JSON viewer", "JSON viewer"),
    description: Bilingual::new(
        "面向 API 调试、配置检视与日志负载分析的可折叠 JSON 树。按值类型自动语义着色（字符串绿、数字琥珀、布尔强调色、空值灰）；搜索时自动展开命中路径的所有祖先分支并高亮命中项；长数组/对象支持分页“Show more”按需展开；选中行支持一键复制值（`Copy val`）或完整路径（`Path`）至系统剪贴板，底部常驻当前路径栏并支持完整 WAI-ARIA Tree 键盘导航。",
        "A collapsible JSON tree with type-colored values, search matching that automatically opens ancestor branches, paginated `Show more` rows for long arrays/objects, per-row clipboard copy for both value and dotted/bracketed path, a bottom path bar, and WAI-ARIA tree keyboard navigation.",
    ),
    preview_code: r#"JsonViewer::new("payload-tree", payload)
    .root_name("response")
    .default_expand_depth(2)
    .page_size(4)
    .query(query)"#,
    when_to_use: &[
        Bilingual::new(
            "接口响应调试、Webhook 负载分析、设计令牌或配置树的结构化探索。",
            "API response inspection, webhook payloads, token trees, and nested structured configuration.",
        ),
        Bilingual::new(
            "负载较大、包含深层嵌套与数十上百条数组元素，需要折叠分页与路径复制。",
            "Large nested payloads where branch folding, pagination, and exact path copying speed up debugging.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "只需展示简短静态源码并整体复制时，请使用更轻量的 `CodeBlock`。",
        "Use `CodeBlock` for short static snippets copied as a whole.",
    )],
    usage_intro: Bilingual::new(
        "使用内置无外部依赖的 `JsonValue::{object, array, string, number, bool, null}` 构造数据树，传入 `JsonViewer::new(id, data)` 并可选配置 `.query(...)` 与 `.page_size(...)`。",
        "Build trees with the zero-dependency `JsonValue` AST and render with `JsonViewer::new(id, data)` plus optional `.query` and `.page_size`.",
    ),
    usage_code: r#"use arc_ui::{JsonValue, JsonViewer};

let data = JsonValue::object([
    ("service", JsonValue::string("arc-gateway")),
    ("healthy", JsonValue::bool(true)),
    ("latencyMs", JsonValue::number(18.4)),
]);

JsonViewer::new("api-json", data)
    .root_name("response")
    .default_expand_depth(2)"#,
    api_props: &[
        ApiPropDoc {
            name: "data / root_name",
            ty: "JsonValue / SharedString",
            default: "required / \"root\"",
            description: Bilingual::new(
                "JSON 数据树及路径前缀名（如 `response.items[0].id`）。",
                "JSON value tree and root prefix used when formatting paths.",
            ),
        },
        ApiPropDoc {
            name: "default_expand_depth / page_size",
            ty: "usize / usize",
            default: "2 / 50",
            description: Bilingual::new(
                "首次挂载自动展开的深度层数，以及长数组/对象每页展示的子项数量。",
                "Initial expansion depth and number of children shown per page before a `Show more` row.",
            ),
        },
        ApiPropDoc {
            name: "query",
            ty: "SharedString",
            default: "\"\"",
            description: Bilingual::new(
                "搜索关键词：不区分大小写匹配键名或原始值，自动展开并高亮命中的所有祖先分支。",
                "Case-insensitive search needle that highlights matches and auto-opens ancestor branches.",
            ),
        },
        ApiPropDoc {
            name: "copyable / show_path / on_copy",
            ty: "bool / bool / Callback",
            default: "true / true / None",
            description: Bilingual::new(
                "控制选中行右侧 `Copy val`/`Path` 按钮、底部路径条及复制完成回调。",
                "Controls row copy actions, bottom path readout, and copy notifications.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowUp / ArrowDown / Home / End",
            action: Bilingual::new(
                "在可见 JSON 行之间移动当前选中路径。",
                "Moves selection across visible JSON rows.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowRight / ArrowLeft / Enter / Space",
            action: Bilingual::new(
                "右键展开节点或进入子项；左键收起节点或返回父节点；`Enter`/`Space` 切换分支展开。",
                "Right expands or descends; Left collapses or ascends; `Enter`/`Space` toggles branches.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "树体标注 `Role::Tree`，每行标注 `Role::TreeItem`，底部实时播报当前选中节点的完整路径。",
        "Uses `Role::Tree` and `Role::TreeItem` with a persistent current-path readout bar.",
    )],
    motion: &[Bilingual::new(
        "分支展开箭头以 `0.22s` 临界阻尼弹簧在 `0°` 与 `90°` 之间旋转。",
        "Branch disclosure chevrons rotate smoothly between `0°` and `90°` via a `0.22s` critically damped spring.",
    )],
    responsive: &[Bilingual::new(
        "每行固定 `30px` 高并按深度每级缩进 `18px`，选中行右侧动态呈现复制按钮而不干扰浏览视野。",
        "Compact `30px` rows with `18px` depth indentation and contextual copy actions on the selected row.",
    )],
    performance: &[Bilingual::new(
        "折叠子树与超页元素不展开布局，配合 `page_size` 可轻松浏览数百项数组。",
        "Collapsed branches and unpaged tail entries are skipped during flattening.",
    )],
    ai_notes: &[Bilingual::new(
        "可直接使用导出的 `search_json_tree` 与 `json_child_path` 函数在外部构建搜索导航器。",
        "Exported helpers `search_json_tree` and `json_child_path` can drive external match counters.",
    )],
};

fn sample_json() -> JsonValue {
    JsonValue::object([
        ("service", JsonValue::string("arc-telemetry")),
        ("version", JsonValue::string("0.12.4")),
        ("healthy", JsonValue::bool(true)),
        ("canary", JsonValue::null()),
        (
            "metrics",
            JsonValue::object([
                ("p50Ms", JsonValue::number(9.4)),
                ("p95Ms", JsonValue::number(18.4)),
                ("errorRate", JsonValue::number(0.002)),
            ]),
        ),
        (
            "nodes",
            JsonValue::array([
                JsonValue::object([
                    ("id", JsonValue::string("ap-east-1a")),
                    ("status", JsonValue::string("ready")),
                    ("load", JsonValue::number(0.42)),
                ]),
                JsonValue::object([
                    ("id", JsonValue::string("us-west-2b")),
                    ("status", JsonValue::string("ready")),
                    ("load", JsonValue::number(0.58)),
                ]),
                JsonValue::object([
                    ("id", JsonValue::string("eu-central-1c")),
                    ("status", JsonValue::string("degraded")),
                    ("load", JsonValue::number(0.91)),
                ]),
                JsonValue::object([
                    ("id", JsonValue::string("ap-northeast-1a")),
                    ("status", JsonValue::string("warming")),
                    ("load", JsonValue::number(0.15)),
                ]),
                JsonValue::object([
                    ("id", JsonValue::string("us-east-1d")),
                    ("status", JsonValue::string("ready")),
                    ("load", JsonValue::number(0.37)),
                ]),
            ]),
        ),
    ])
}

pub struct JsonViewerStory {
    query: SharedString,
    last_copy: Option<SharedString>,
}

impl JsonViewerStory {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            query: SharedString::from(""),
            last_copy: None,
        }
    }
}

impl Render for JsonViewerStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let is_zh = matches!(locale, Locale::ZhCn);

        let e_q1 = cx.entity().clone();
        let e_q2 = cx.entity().clone();
        let e_q3 = cx.entity().clone();
        let e_copy = cx.entity().clone();

        let preview = div()
            .w_full()
            .max_w(px(680.0))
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
                                Button::new("jv-q-none")
                                    .label(if is_zh { "全部" } else { "No filter" })
                                    .variant(if self.query.is_empty() {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_q1.update(cx, |this, cx| {
                                            this.query = SharedString::from("");
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("jv-q-degraded")
                                    .label(if is_zh {
                                        "搜索 \"degraded\""
                                    } else {
                                        "Find \"degraded\""
                                    })
                                    .variant(if self.query.as_ref() == "degraded" {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_q2.update(cx, |this, cx| {
                                            this.query = SharedString::from("degraded");
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::new("jv-q-ms")
                                    .label(if is_zh {
                                        "搜索 \"Ms\""
                                    } else {
                                        "Find \"Ms\""
                                    })
                                    .variant(if self.query.as_ref() == "Ms" {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_, _, cx| {
                                        e_q3.update(cx, |this, cx| {
                                            this.query = SharedString::from("Ms");
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        Badge::new(
                            "jv-copy-badge",
                            self.last_copy.clone().unwrap_or_else(|| {
                                SharedString::from(if is_zh {
                                    "点击行后可复制值/路径"
                                } else {
                                    "Select a row to copy value/path"
                                })
                            }),
                        )
                        .tone(BadgeTone::Info),
                    ),
            )
            .child(
                JsonViewer::new("json-viewer-preview", sample_json())
                    .root_name("response")
                    .default_expand_depth(2)
                    .page_size(3)
                    .query(self.query.clone())
                    .on_copy(move |kind, path, _, cx| {
                        let msg = SharedString::from(format!("{kind}: {path}"));
                        e_copy.update(cx, |this, cx| {
                            this.last_copy = Some(msg);
                            cx.notify();
                        });
                    }),
            );

        ComponentDocPage::new(&JSON_VIEWER_DOC, preview)
    }
}
