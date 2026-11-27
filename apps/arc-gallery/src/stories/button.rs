//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `button`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Button, ButtonSize, ButtonVariant};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, Styled, Window, assets::IconName, div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const BUTTON_DOC: ComponentDoc = ComponentDoc {
    id: "button",
    stage: "P2",
    registry_id: "button",
    name: Bilingual::new("按钮 Button", "Button"),
    description: Bilingual::new(
        "支持按宽度自适应按压缩放、文案变更时平滑弹簧变形宽度（spring.morph）与内联加载指示器的基础动作按钮。",
        "Core action button with width-adaptive press scaling, spring-morphed label width transitions, and focus-preserving loading state.",
    ),
    preview_code: r#"Button::new("save-btn")
    .variant(ButtonVariant::Primary)
    .size(ButtonSize::Md)
    .label(if self.saved { "已保存 ✓" } else { "保存更改" })
    .loading(self.loading)
    .on_click(cx.listener(|this, _, _, cx| {
        this.saved = !this.saved;
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "页面、表单或对话框中的标准提交、确认、取消、危险删除等动作。",
            "Standard page, form, or dialog actions such as Save, Continue, Cancel, or Delete.",
        ),
        Bilingual::new(
            "按钮文案会在原地动态切换（如「保存」→「已保存 ✓」），希望按钮宽度柔和弹簧过渡而非生硬跳变时。",
            "Actions whose label changes in place (e.g. Save -> Saved) and should smoothly spring-morph their width.",
        ),
        Bilingual::new(
            "短时异步操作只需在按钮内部显示居中旋转指示器，无需完整成功态流转时。",
            "Short async tasks where an inline loading spinner (`loading = true`) provides sufficient feedback.",
        ),
    ],
    when_not_to_use: &[
        Bilingual::new(
            "需要按钮自身完整流转「空闲 → 加载中 → 成功勾选/错误反馈」多阶段状态——应使用 Action button。",
            "Multi-phase async feedback cycling pending -> success/error — use Action button instead.",
        ),
        Bilingual::new(
            "一个主动作附带 2–5 个相近变体下拉选项——应使用 Split button。",
            "One primary action paired with 2–5 sibling menu options — use Split button.",
        ),
        Bilingual::new(
            "高危破坏性操作需要长按蓄力确认以防误触——应使用 Hold to confirm。",
            "Destructive actions requiring deliberate press-and-hold confirmation — use Hold to confirm.",
        ),
    ],
    usage_intro: Bilingual::new(
        "提供 `Primary` / `Secondary` / `Ghost` / `Danger` 四种视觉层级与 `Sm` / `Md` / `Lg` 三档尺寸；纯图标按钮请务必传入 `.accessibility_label(...)`。",
        "Choose from `Primary`, `Secondary`, `Ghost`, and `Danger` variants across `Sm`, `Md`, and `Lg` sizes. Always pass `.accessibility_label(...)` for icon-only buttons.",
    ),
    usage_code: r#"use arc_ui::{Button, ButtonSize, ButtonVariant};
use gpui_kit::assets::IconName;

Button::new("deploy")
    .variant(ButtonVariant::Primary)
    .size(ButtonSize::Md)
    .icon(IconName::Check)
    .label("部署上线")
    .on_click(cx.listener(|this, _, _, cx| {
        this.deploy(cx);
    }))"#,
    api_props: &[
        ApiPropDoc {
            name: "Button::new(id)",
            ty: "impl Into<ElementId>",
            default: "必填",
            description: Bilingual::new(
                "稳定元素 ID，同时隔离按压缩放、宽度变形与加载态动画通道。",
                "Stable element ID scoping press-scale, width-morph, and loader-presence channels.",
            ),
        },
        ApiPropDoc {
            name: ".variant(ButtonVariant)",
            ty: "Primary | Secondary | Ghost | Danger",
            default: "Primary",
            description: Bilingual::new(
                "视觉权重层级；Secondary / Danger 禁用态保留描边轮廓并仅弱化文字。",
                "Visual weight; disabled Secondary/Danger buttons keep their outline and mute only text.",
            ),
        },
        ApiPropDoc {
            name: ".size(ButtonSize)",
            ty: "Sm | Md | Lg",
            default: "Md",
            description: Bilingual::new(
                "控制高度与水平内边距（Sm 36px / Md 44px / Lg 50px）。",
                "Control height and horizontal padding (Sm 36px / Md 44px / Lg 50px).",
            ),
        },
        ApiPropDoc {
            name: ".label / .icon / .icon_end",
            ty: "SharedString / IconName",
            default: "None",
            description: Bilingual::new(
                "按钮文案与前后置图标；文案或图标变化会自动触发宽度弹簧变形与淡入。",
                "Text label and optional start/end icons; changing them automatically springs width and crossfades.",
            ),
        },
        ApiPropDoc {
            name: ".loading(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "进入加载态：显示居中旋转弧、淡出文字、保持可聚焦但吞掉点击事件。",
                "Shows centered spinner and fades label while staying focusable and swallowing clicks.",
            ),
        },
        ApiPropDoc {
            name: ".disabled(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "完全禁用交互、移出 Tab 焦点顺序并应用对应变体的禁用态配色。",
                "Disables activation, removes from Tab traversal, and applies variant-specific disabled styling.",
            ),
        },
        ApiPropDoc {
            name: ".anchors_layer(bool)",
            ty: "bool",
            default: "false",
            description: Bilingual::new(
                "当按钮作为菜单/浮层锚点时抑制按压缩放，避免浮层测量到缩小的触发器。",
                "Suppresses press scaling when anchoring a menu, popover, or dialog.",
            ),
        },
        ApiPropDoc {
            name: ".on_click(fn)",
            ty: "Fn(&ClickEvent, &mut Window, &mut App)",
            default: "None",
            description: Bilingual::new(
                "点击或键盘激活回调（`loading` / `disabled` 时自动拦截）。",
                "Activation callback (automatically swallowed while `loading` or `disabled`).",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "在可聚焦按钮间移动焦点（`disabled` 跳过，`loading` 保留焦点防丢失）。",
                "Moves focus between buttons (`disabled` is skipped; `loading` stays focusable to prevent focus loss).",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "按住触发按压缩放反馈，松开/激活调用 `on_click`。",
                "Triggers press-scale feedback while held and invokes `on_click` on activation.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "底层复用 `gpui_kit::base::Button`，提供标准 `Role::Button`、焦点管理与 Enter/Space 键盘激活。",
            "Built on `gpui_kit::base::Button`, providing native `Role::Button`, focus management, and Enter/Space activation.",
        ),
        Bilingual::new(
            "加载态特意不设 `disabled = true`，避免异步操作进行中突然丢失键盘焦点，同时拦截重复提交。",
            "Loading deliberately avoids setting `disabled = true` so keyboard focus is never dropped mid-action while still swallowing duplicate clicks.",
        ),
        Bilingual::new(
            "纯图标按钮通过 `.accessibility_label(...)` 提供读屏名称。",
            "Icon-only buttons expose screen-reader names via `.accessibility_label(...)`.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "宽度自适应按压缩放：窄/图标按钮（≤48px）压至 `0.96`，常规按钮 `0.97`，宽按钮（>220px）`0.985`，松手以 `motion.spring.snappy` 弹回。",
            "Adaptive press scale: `0.96` for compact/icon (<=48px), `0.97` standard, `0.985` wide (>220px), springing back via `motion.spring.snappy`.",
        ),
        Bilingual::new(
            "文案变化激活 700ms 变形窗口，以 `motion.spring.morph` 弹簧过渡槽宽并伴随 2px 上浮淡入；首帧直接落位不晃动。",
            "Content changes arm a 700ms `motion.spring.morph` width transition with a 2px rise crossfade; initial paint snaps cleanly without wobble.",
        ),
        Bilingual::new(
            "加载指示器通过 `ArcPresence`（scale `0.6 → 1.0`）入场并以 700ms 线性旋转；减弱动画开启时取消缩放/位移动画且指示器保持静止。",
            "Loading arc enters via `ArcPresence` (`scale 0.6 -> 1.0`) with a 700ms spin; Reduce Motion disables scale/slide motion and freezes spinner rotation.",
        ),
    ],
    responsive: &[
        Bilingual::new(
            "按压缩放在背景 Canvas 内基于中心点绘制，绝不引起相邻按钮或工具栏发生布局抖动。",
            "Press scale paints inside the backdrop canvas around center origin without reflowing sibling buttons.",
        ),
        Bilingual::new(
            "图标按钮自动保持等宽高正方形最小尺寸（36 / 44 / 50px），兼顾桌面与触控点击区域。",
            "Icon-only buttons maintain square `min_w == min_h` targets (36 / 44 / 50px) across pointer and touch inputs.",
        ),
    ],
    performance: &[
        Bilingual::new(
            "背景圆角矩形、投影与加载弧线全部在 GPUI Canvas 单遍绘制，无多余嵌套节点。",
            "Background quad, drop shadows, and loading arc render in lightweight GPUI canvas passes.",
        ),
        Bilingual::new(
            "静止状态下不请求动画帧；文案宽度测量仅在首次布局或内容变化时触发一次刷新。",
            "Zero idle animation frames when settled; content width measurement only requests a frame when width changes.",
        ),
    ],
    ai_notes: &[
        Bilingual::new(
            "`button` 是全库被引用最多的基础组件（16 个下游组件/区块依赖它），如用作下拉/弹层触发器务必设置 `.anchors_layer(true)`。",
            "`button` is depended on by 16 downstream components/blocks; always pass `.anchors_layer(true)` when anchoring popovers or menus.",
        ),
        Bilingual::new(
            "上游对照路径：`Arc源码/arc-library/registry/components/button/button.tsx`；自适应按压缩放断点、加载态拦截与宽度弹簧曲线均已单测覆盖。",
            "Upstream reference: `Arc源码/arc-library/registry/components/button/button.tsx`; adaptive press breakpoints, loading click-swallow, and width morph curve are unit-tested.",
        ),
    ],
};

pub struct ButtonStory {
    saved: bool,
    loading: bool,
    clicks: usize,
}

impl ButtonStory {
    pub fn new() -> Self {
        Self {
            saved: false,
            loading: false,
            clicks: 0,
        }
    }
}

impl Render for ButtonStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            // Variants row
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("变体（Variants）", "Variants")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                Button::new("story-btn-primary")
                                    .variant(ButtonVariant::Primary)
                                    .label(locale.text("主按钮 Primary", "Primary"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-btn-secondary")
                                    .variant(ButtonVariant::Secondary)
                                    .label(locale.text("次按钮 Secondary", "Secondary"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-btn-ghost")
                                    .variant(ButtonVariant::Ghost)
                                    .label(locale.text("幽灵 Ghost", "Ghost"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-btn-danger")
                                    .variant(ButtonVariant::Danger)
                                    .label(locale.text("危险 Danger", "Danger"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            // Sizes + Icon-only row
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(
                                locale
                                    .text("尺寸与图标按钮（Sm / Md / Lg）", "Sizes & Icon Buttons"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                Button::new("story-btn-sm")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .label(locale.text("小 Sm", "Small")),
                            )
                            .child(
                                Button::new("story-btn-md")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Md)
                                    .label(locale.text("中 Md", "Medium")),
                            )
                            .child(
                                Button::new("story-btn-lg")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Lg)
                                    .label(locale.text("大 Lg", "Large")),
                            )
                            .child(
                                Button::new("story-btn-icon-only")
                                    .variant(ButtonVariant::Secondary)
                                    .size(ButtonSize::Sm)
                                    .icon(IconName::Plus)
                                    .accessibility_label(locale.text("新建", "Add item")),
                            ),
                    ),
            )
            // Interactive Width Morph & Loading row
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "动态宽度变形（spring.morph）与加载态",
                                "Dynamic Width Morph & Loading State",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                Button::new("story-btn-morph")
                                    .variant(ButtonVariant::Primary)
                                    .icon(if self.saved {
                                        IconName::Check
                                    } else {
                                        IconName::ArrowRight
                                    })
                                    .label(if self.saved {
                                        locale.text("已保存全部更改", "All changes saved")
                                    } else {
                                        locale.text("保存", "Save")
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.saved = !this.saved;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-btn-loading-target")
                                    .variant(ButtonVariant::Secondary)
                                    .loading(self.loading)
                                    .label(locale.text("提交部署", "Deploy release"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clicks += 1;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-btn-toggle-loading")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .label(if self.loading {
                                        locale.text("停止加载态", "Stop loading")
                                    } else {
                                        locale.text("切换加载态", "Toggle loading")
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.loading = !this.loading;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(format!(
                                        "{}: {}",
                                        locale.text("点击计数", "Clicks"),
                                        self.clicks
                                    )),
                            ),
                    ),
            )
            // Disabled preservation row
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("禁用态（Disabled）", "Disabled States")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                Button::new("story-btn-dis-primary")
                                    .variant(ButtonVariant::Primary)
                                    .label(locale.text("主按钮", "Primary"))
                                    .disabled(true),
                            )
                            .child(
                                Button::new("story-btn-dis-secondary")
                                    .variant(ButtonVariant::Secondary)
                                    .label(locale.text("次按钮", "Secondary"))
                                    .disabled(true),
                            )
                            .child(
                                Button::new("story-btn-dis-ghost")
                                    .variant(ButtonVariant::Ghost)
                                    .label(locale.text("幽灵", "Ghost"))
                                    .disabled(true),
                            )
                            .child(
                                Button::new("story-btn-dis-danger")
                                    .variant(ButtonVariant::Danger)
                                    .label(locale.text("危险", "Danger"))
                                    .disabled(true),
                            ),
                    ),
            );

        ComponentDocPage::new(&BUTTON_DOC, preview)
    }
}
