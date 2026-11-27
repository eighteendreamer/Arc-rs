//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P2 `avatar`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing};
use arc_ui::{Avatar, AvatarSize, AvatarStatus, Button, ButtonSize, ButtonVariant};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};

const AVATAR_DOC: ComponentDoc = ComponentDoc {
    id: "avatar",
    stage: "P2",
    registry_id: "avatar",
    name: Bilingual::new("头像 Avatar", "Avatar"),
    description: Bilingual::new(
        "支持图片与姓名首字母回退的圆形用户头像，提供 `Sm/Md/Lg/Xl` 四档尺寸以及沿 `spring.snappy` 弹出的在线/离线状态圆点。",
        "Circular user avatar supporting photos or initials fallback across 4 sizes (`Sm/Md/Lg/Xl`) with a spring-animated presence dot.",
    ),
    preview_code: r#"Avatar::new("user-ek", "Elia Kuratli")
    .size(AvatarSize::Lg)
    .status(AvatarStatus::Online)"#,
    when_to_use: &[Bilingual::new(
        "评论作者、成员列表、聊天消息或个人资料卡片中标识用户身份。",
        "Identifying users in member lists, comments, chat messages, or profile headers.",
    )],
    when_not_to_use: &[Bilingual::new(
        "多个用户叠加显示并需溢出计数——应使用 Avatar group。",
        "Overlapping team stacks with overflow count — use Avatar group.",
    )],
    usage_intro: Bilingual::new(
        "传入姓名 `name` 即可自动提取首字母回退；传入 `.src(...)` 渲染照片，通过 `.status_opt(...)` 动态开关在线状态点。",
        "Pass `name` for automatic initials fallback, optional `.src(...)` for an image, and `.status_opt(...)` for presence.",
    ),
    usage_code: r#"use arc_ui::{Avatar, AvatarSize, AvatarStatus};

Avatar::new("member", "Grace Hopper")
    .size(AvatarSize::Md)
    .status(AvatarStatus::Online)"#,
    api_props: &[
        ApiPropDoc {
            name: "Avatar::new(id, name)",
            ty: "ElementId, SharedString",
            default: "必填",
            description: Bilingual::new(
                "元素 ID 与用户名（用于自动提取 1–2 位大写首字母）。",
                "Element ID and full name (used to derive up to 2 uppercase initials).",
            ),
        },
        ApiPropDoc {
            name: ".size(AvatarSize)",
            ty: "Sm | Md | Lg | Xl",
            default: "Md",
            description: Bilingual::new(
                "直径尺寸：28px / 36px / 48px / 88px。",
                "Diameter presets: 28px, 36px, 48px, or 88px.",
            ),
        },
        ApiPropDoc {
            name: ".src(path_or_uri)",
            ty: "SharedString",
            default: "None",
            description: Bilingual::new(
                "可选头像图片源；未设置时展示姓名首字母。",
                "Optional image source; renders initials when omitted.",
            ),
        },
        ApiPropDoc {
            name: ".status(AvatarStatus)",
            ty: "Online | Offline",
            default: "None",
            description: Bilingual::new(
                "右下角在线/离线状态圆点，带 `2px` 表面分隔环。",
                "Bottom-right presence dot with a 2px surface separation ring.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "姓名首字母清晰可读，在线/离线状态使用高对比度 `colors.success` / `colors.text_muted` 与 `2px surface` 分隔边。",
        "Readable initials fallback with high-contrast `success` / `text_muted` status dots framed by a 2px surface border.",
    )],
    motion: &[Bilingual::new(
        "状态圆点出现与消失沿 `motion.spring.snappy` 执行 `scale 0.6 <-> 1.0` 与快速淡入淡出。",
        "Presence dot springs `scale 0.6 <-> 1.0` on `motion.spring.snappy` and snaps under reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "定宽正圆（`flex_none`），在任意窄列表中永不被压缩变形。",
        "Fixed circular dimensions (`flex_none`) that never squash inside narrow flex rows.",
    )],
    performance: &[Bilingual::new(
        "静止时零帧请求；图片通过 GPUI 原生 `img` 管线解码缓存。",
        "Zero idle frames; images decode through GPUI's native cached `img` pipeline.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/avatar/avatar.tsx`；作为 P2 `#23 avatar-group` 的直接依赖。",
        "Upstream reference: `Arc源码/arc-library/registry/components/avatar/avatar.tsx`; direct dependency of `#23 avatar-group`.",
    )],
};

pub struct AvatarStory {
    status_idx: usize,
}

impl AvatarStory {
    pub fn new() -> Self {
        Self { status_idx: 0 }
    }
}

impl Render for AvatarStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let status = match self.status_idx % 3 {
            0 => Some(AvatarStatus::Online),
            1 => Some(AvatarStatus::Offline),
            _ => None,
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(Spacing::S4)
                    .child(
                        Avatar::new("av-sm", "Ada Lovelace")
                            .size(AvatarSize::Sm)
                            .status_opt(status),
                    )
                    .child(
                        Avatar::new("av-md", "Elia Kuratli")
                            .size(AvatarSize::Md)
                            .status_opt(status),
                    )
                    .child(
                        Avatar::new("av-lg", "Grace Hopper")
                            .size(AvatarSize::Lg)
                            .status_opt(status),
                    )
                    .child(
                        Avatar::new("av-xl", "Alan Turing")
                            .size(AvatarSize::Xl)
                            .status_opt(status),
                    ),
            )
            .child(
                div().child(
                    Button::new("story-avatar-status")
                        .label(locale.text("切换在线状态（在线 / 离线 / 隐藏）", "Cycle status"))
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.status_idx += 1;
                            cx.notify();
                        })),
                ),
            );

        ComponentDocPage::new(&AVATAR_DOC, preview)
    }
}
