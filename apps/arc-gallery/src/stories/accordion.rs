//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `accordion`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Accordion, AccordionSize, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const ACCORDION_DOC: ComponentDoc = ComponentDoc {
    id: "accordion",
    stage: "P3",
    registry_id: "accordion",
    name: Bilingual::new("手风琴折叠面板 Accordion", "Accordion"),
    description: Bilingual::new(
        "单选可折叠（`type=\"single\" collapsible`）垂直披露面板：面板高度沿无过冲的 `spring.smooth (0.35s, bounce 0)` 跟手伸缩，切换中随时重定向而不跳帧；正文从 `y: -6px` 伴随 `blur(2px) -> 0px` 焦点拉升平稳落位；右侧尖角沿 `spring.snappy` 旋转 180°，支持 `Md`（紧凑卡片内）与 `Lg`（页面级 FAQ）两种尺寸。",
        "Single-collapsible vertical disclosure stack: panel height follows content on `spring.smooth (0.35s, bounce 0)` and retargets mid-flight; answers settle from `y: -6px` with a `blur(2px) -> 0px` focus pull; the 17px chevron rotates 180° on `spring.snappy` across `Md` and `Lg` densities.",
    ),
    preview_code: r#"Accordion::new("faq-accordion")
    .size(AccordionSize::Md)
    .default_open(Some(0))
    .item("为什么面板高度使用零过冲弹簧？", "高度过冲会导致下方分割线来回抖动，因此采用 bounce = 0 的临界阻尼弹簧。")
    .item("展开途中小幅模糊与 -6px 位移有什么作用？", "模拟镜头聚焦拉入效果，让视线自然过渡到新展开的段落。")"#,
    when_to_use: &[Bilingual::new(
        "常见问题（FAQ）、设置分组或参数说明列表——用户每次只需展开并阅读其中一个小节。",
        "FAQs, grouped settings, or progressive disclosure lists where readers inspect one section at a time.",
    )],
    when_not_to_use: &[Bilingual::new(
        "各分组内容必须并排横向对比或作为主导航切换时——请改用 `Tabs`。",
        "Primary view switching where sections sit at equal hierarchy — use `Tabs` instead.",
    )],
    usage_intro: Bilingual::new(
        "通过 `Accordion::new(id)` 构建折叠组，链式调用 `.item(title, content)` 添加条目；默认打开首项（`.default_open(Some(0))`），也可设为 `.default_open(None)` 全部收起，或传入 `.size(AccordionSize::Lg)` 渲染大号 FAQ 列表。",
        "Create with `Accordion::new(id)` and append rows via `.item(title, content)`. Defaults to opening the first item (`.default_open(Some(0))`) and supports `.size(AccordionSize::Lg)` for page-level FAQs.",
    ),
    usage_code: r#"use arc_ui::{Accordion, AccordionSize};

Accordion::new("architecture-faq")
    .size(AccordionSize::Lg)
    .default_open(Some(0))
    .item("弹簧物理如何在中途反悔时保持连续？", "高度与旋转都由保留瞬时速度的弹簧状态驱动，中途点击另一项会直接重设目标值。")
    .item("关闭后的面板是否留在树中？", "当动画高度收敛到 < 0.5px 后自动卸载子内容，兼顾动画连续性与渲染开销。")"#,
    api_props: &[
        ApiPropDoc {
            name: "Accordion::new(id)",
            ty: "impl Into<ElementId>",
            default: "—",
            description: Bilingual::new(
                "创建单选可折叠的手风琴实例。",
                "Creates a single-collapsible accordion instance.",
            ),
        },
        ApiPropDoc {
            name: ".item(title, content)",
            ty: "(impl Into<SharedString>, impl IntoElement)",
            default: "—",
            description: Bilingual::new(
                "追加一条折叠标题与展开内容。",
                "Appends a header title and collapsible answer body.",
            ),
        },
        ApiPropDoc {
            name: ".default_open(Option<usize>) / .open_index(Option<usize>)",
            ty: "Option<usize>",
            default: "Some(0)",
            description: Bilingual::new(
                "非受控初始展开项索引，或受控当前展开项索引（`None` 表示全部收起）。",
                "Uncontrolled initial open index, or controlled open index (`None` collapses all).",
            ),
        },
        ApiPropDoc {
            name: ".size(AccordionSize)",
            ty: "Md | Lg",
            default: "Md",
            description: Bilingual::new(
                "`Md` 为 40px 行高紧凑尺寸；`Lg` 为 76px 行高、18px 问题字号的页面级 FAQ 尺寸。",
                "`Md` (40px row height) for cards/sidebars; `Lg` (76px row height, 18px title) for page-level FAQs.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp",
            action: Bilingual::new(
                "在各个折叠标题之间循环移动键盘焦点。",
                "Cycles keyboard focus across accordion triggers.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "跳转到第一个 / 最后一个折叠标题。",
                "Jumps focus to the first or last trigger.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "展开或收起当前聚焦的条目。",
                "Toggles the currently focused item open or closed.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "每个标题触发器均声明 `Role::Button`、`aria_label(title)` 与 `aria_expanded(is_open)`；收起完成后面板从渲染树卸载。",
        "Triggers expose `Role::Button`, `aria_label(title)`, and `aria_expanded(is_open)`; collapsed panels unmount once settled.",
    )],
    motion: &[Bilingual::new(
        "高度沿 `spring.smooth (0.35s, bounce 0)` 临界阻尼插值；内容区沿 `-6px -> 0px` 配合 `BlurFallback (2px -> 0px)` 落位；右侧尖角沿 `spring.snappy (0.22s, bounce 0)` 旋转 0° ↔ 180°。",
        "Height interpolates on `spring.smooth (0.35s, bounce 0)`; content settles `-6px -> 0px` with a `2px -> 0px` blur fallback; chevron rotates `0° <-> 180°` on `spring.snappy`.",
    )],
    responsive: &[Bilingual::new(
        "`Md` 右侧留白 `32px (S8)`，`Lg` 右侧留白 `48px (S12)`，确保回答文本与旋转尖角互不拥挤。",
        "`Md` reserves `32px` right padding and `Lg` reserves `48px` so answer copy never crowds the chevron.",
    )],
    performance: &[Bilingual::new(
        "仅正在展开/收起的条目挂载内容探针并参与布局动画；静止时零帧开销。",
        "Only open or mid-transition panels stay mounted; zero frame overhead at rest.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/accordion/accordion.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/accordion/accordion.tsx` & `.module.css`.",
    )],
};

pub struct AccordionStory {
    size: AccordionSize,
}

impl AccordionStory {
    pub fn new() -> Self {
        Self {
            size: AccordionSize::Md,
        }
    }
}

impl Render for AccordionStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let size = self.size;
        let view_md = cx.entity().downgrade();
        let view_lg = cx.entity().downgrade();

        let faqs = [
            (
                locale.text(
                    "为什么手风琴高度弹簧必须采用零过冲（bounce = 0）？",
                    "Why does the accordion height spring use zero overshoot (bounce = 0)?",
                ),
                locale.text(
                    "在垂直堆叠列表里，任何高度过冲都会推挤下方所有分割线并产生回弹抖动。使用 `motion.spring.smooth (0.35s, bounce 0)` 既能保留即时跟手的初速度，又能让底部分割线一次性平滑停稳。",
                    "In a vertical stack, any height overshoot pushes every divider below past its mark and pulls it back. `motion.spring.smooth (0.35s, bounce 0)` keeps an immediate initial velocity while settling cleanly in one pass.",
                ),
            ),
            (
                locale.text(
                    "展开途中国王面板与新面板如何协同运动？",
                    "How do closing and opening panels coordinate mid-flight?",
                ),
                locale.text(
                    "每个条目拥有独立的弹簧通道 `(\"panel-p\", index)`。当你在第一项尚未完全展开时点击第二项，两枚弹簧会基于各自的当前位置与瞬时速度同步反向收敛，总高度变化平缓自然。",
                    "Each item runs its own spring channel `(\"panel-p\", index)`. Clicking another header mid-flight retargets both springs from their live positions and velocities so total stack height shifts smoothly.",
                ),
            ),
            (
                locale.text(
                    "正文落位时的 -6px 位移与微模糊起什么作用？",
                    "What does the -6px offset and subtle blur pull do on the answer copy?",
                ),
                locale.text(
                    "单纯裁剪高度会让文字像卷帘一样被生硬截断。让内层回答从 `y: -6px` 向下落位并伴随 2px 焦点收敛，能赋予文字轻微的惯性与呼吸感。",
                    "Clipping height alone reveals copy like a window shade. Settling the inner answer from `y: -6px` to `0px` with a subtle 2px focus pull gives the text physical weight as the space opens.",
                ),
            ),
            (
                locale.text(
                    "何时选择 Md 与 Lg 两种尺寸？",
                    "When should I pick `Md` versus `Lg` size?",
                ),
                locale.text(
                    "`Md`（最小高度 40px、14px 字号）适合卡片内部、侧边检查器或紧凑设置面板；`Lg`（最小高度 76px、18px 标题与 16px 正文）专为独立 FAQ 区块设计。",
                    "`Md` (40px min-height, 14px copy) fits inside cards and inspector panes; `Lg` (76px min-height, 18px questions, 16px answers) is tailored for standalone FAQ sections.",
                ),
            ),
        ];

        let controls = div()
            .w_full()
            .max_w(px(640.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        Button::new("accordion-size-md")
                            .size(ButtonSize::Sm)
                            .variant(if size == AccordionSize::Md {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("紧凑尺寸 Md", "Size: Md"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_md.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.size = AccordionSize::Md;
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("accordion-size-lg")
                            .size(ButtonSize::Sm)
                            .variant(if size == AccordionSize::Lg {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Ghost
                            })
                            .label(locale.text("页面 FAQ 尺寸 Lg", "Size: Lg (FAQ)"))
                            .on_click(move |_, _, cx| {
                                if let Some(v) = view_lg.upgrade() {
                                    v.update(cx, |this, cx| {
                                        this.size = AccordionSize::Lg;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            );
        let preview = div().w_full().max_w(px(640.0)).child(
            div()
                .w_full()
                .p(Spacing::S5)
                .rounded(Radii::SURFACE)
                .border_1()
                .border_color(colors.border)
                .bg(colors.surface)
                .child(
                    faqs.into_iter().fold(
                        Accordion::new("demo-accordion")
                            .size(size)
                            .default_open(Some(0)),
                        |acc, (q, a)| acc.item(q, div().w_full().child(a)),
                    ),
                ),
        );

        ComponentDocPage::new(&ACCORDION_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
