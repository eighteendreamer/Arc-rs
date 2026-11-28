//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `signature-pad`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{
    InkColor, InkStroke, InkWidth, SIGNATURE_PAD_HEIGHT, SIGNATURE_PAD_WIDTH, SignaturePad,
    signature_to_svg,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DOC: ComponentDoc = ComponentDoc {
    id: "signature-pad",
    stage: "P4",
    registry_id: "signature-pad",
    name: Bilingual::new("手写签名板 Signature pad", "Signature pad"),
    description: Bilingual::new(
        "可变笔触手写签名板：按绘制速度实时生成平滑多边形笔迹，支持黑/蓝/紫三色墨水与细/中/粗三种笔宽、最多 60 步撤销重做（Mod+Z / Shift+Mod+Z）、一键清空、按原始节奏回放签名以及导出 SVG 矢量代码到剪贴板。",
        "A variable-width signature pad: generates smooth speed-responsive stroke outlines live as you draw, with three ink colors (black/blue/violet), three nib widths (fine/medium/bold), 60-step undo/redo, clear, progressive signature replay, and one-click SVG export to clipboard.",
    ),
    preview_code: r#"SignaturePad::new("contract-sign")
    .label("Agreement signature")
    .signer("Ada Lovelace")
    .hint("Sign here")
    .ink(InkColor::Black)
    .stroke_width(InkWidth::Medium)
    .on_strokes_change(cx.listener(|this, strokes: &[InkStroke], _, cx| {
        this.stroke_count = strokes.len();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "合同签署、审批确认、交付签收等需要手写签名与矢量导出的场景。",
            "Contract signing, approval confirmation, or delivery receipts requiring handwritten signatures and SVG export.",
        ),
        Bilingual::new(
            "需要撤销/重做与签名回放核验时。",
            "When undo/redo history and stroke-order replay improve confidence.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "自由绘画或复杂图层标注场景应使用完整绘图画布而非签名板。",
        "For full freehand illustration or layered annotation, use a dedicated drawing canvas.",
    )],
    usage_intro: Bilingual::new(
        "使用 `SignaturePad::new(id)` 创建签名板，通过 `.signer(...)` 与 `.hint(...)` 配置基线下方签署人说明与空白引导；可通过 `signature_to_svg` 随时导出标准 `<svg>` 字符串。",
        "Build with `SignaturePad::new(id)`, configure `.signer(...)` and `.hint(...)` for guide annotations, and call `signature_to_svg` whenever you need portable `<svg>` markup.",
    ),
    usage_code: r#"use arc_ui::{InkColor, InkWidth, SignaturePad};

SignaturePad::new("nda-signature")
    .signer("Authorized Signatory")
    .ink(InkColor::Blue)
    .stroke_width(InkWidth::Medium)"#,
    api_props: &[
        ApiPropDoc {
            name: "label / signer / hint",
            ty: "SharedString",
            default: "\"Signature\" / None / \"Sign here\"",
            description: Bilingual::new(
                "无障碍标题、签名基线下方署名标签及空白引导文字。",
                "Accessible label, optional caption below the baseline, and resting hint text.",
            ),
        },
        ApiPropDoc {
            name: "ink / stroke_width",
            ty: "InkColor / InkWidth",
            default: "Black / Medium",
            description: Bilingual::new(
                "默认墨水颜色（Black / Blue / Violet）与笔触宽度（Fine / Medium / Bold）。",
                "Default ink color (Black / Blue / Violet) and nib width (Fine / Medium / Bold).",
            ),
        },
        ApiPropDoc {
            name: "strokes",
            ty: "Vec<InkStroke>",
            default: "[]",
            description: Bilingual::new(
                "初始预置笔划列表（坐标系 600 × 260）。",
                "Optional initial strokes in the 600 × 260 pad coordinate space.",
            ),
        },
        ApiPropDoc {
            name: "on_strokes_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "每当提交笔划、撤销、重做或清空时回调 `&[InkStroke]`。",
                "Emits `&[InkStroke]` whenever strokes are committed, undone, redone, or cleared.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Ctrl+Z / ⌘Z",
            action: Bilingual::new(
                "撤销上一笔划或清空操作。",
                "Undoes the last stroke or clear.",
            ),
        },
        KeyBindingDoc {
            key: "Ctrl+Shift+Z / ⌘⇧Z / Ctrl+Y",
            action: Bilingual::new("重做已撤销的操作。", "Redoes the previously undone edit."),
        },
        KeyBindingDoc {
            key: "Delete / Backspace",
            action: Bilingual::new(
                "清空当前签名（支持撤销恢复）。",
                "Clears the pad (undoable).",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "停止正在进行的签名回放。",
                "Stops an active signature replay.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "画板暴露 `Role::Group` 与动态笔划计数 `aria_label`；所有颜色、笔宽与操作按钮均带明确标签。",
            "The pad exposes `Role::Group` with a live stroke-count `aria_label`; every swatch, width, and toolbar action is labelled.",
        ),
        Bilingual::new(
            "减弱动画模式下回放直接完成，不做逐帧闪烁。",
            "Under reduced motion, replay settles directly without frame-by-frame flashing.",
        ),
    ],
    motion: &[Bilingual::new(
        "实时笔迹采用速度变细算法（perfect-freehand 思路）绘制平滑多边形；回放阶段按每笔时间轴推进并显示跟随笔尖圆点。",
        "Live strokes compute speed-thinned outlines in the spirit of perfect-freehand; replay advances per-stroke timestamps with a travelling nib indicator.",
    )],
    responsive: &[Bilingual::new(
        "签名笔划以 600 × 260 归一化坐标保存，画板尺寸缩放时等比渲染不失真。",
        "Strokes are stored in a normalized 600 × 260 space and scale cleanly to any pad width.",
    )],
    performance: &[Bilingual::new(
        "所有笔迹由单次 GPUI `canvas` 矢量路径绘制完成，历史栈上限 60 条，内存可控。",
        "All strokes render in a single GPUI `canvas` pass with history capped at 60 entries.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/signature-pad/signature-pad.tsx`；桌面端指针压感、擦除扫光及 PNG 导出差异见 `crates/arc-ui/src/inputs/signature_pad.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/signature-pad/signature-pad.tsx`; desktop pressure, wipe sweep, and PNG export deviations are listed in `crates/arc-ui/src/inputs/signature_pad.rs`.",
    )],
};

pub struct SignaturePadStory {
    stroke_count: usize,
    svg_bytes: usize,
}

impl SignaturePadStory {
    pub fn new() -> Self {
        Self {
            stroke_count: 0,
            svg_bytes: 0,
        }
    }
}

impl Render for SignaturePadStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let colors = cx.arc_theme().colors;

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().w(px(540.0)).child(
                    SignaturePad::new("story-signature-pad")
                        .label(locale.text("协议签名", "Agreement signature"))
                        .signer("Ada Lovelace")
                        .hint(locale.text("在此手写签名", "Sign here"))
                        .ink(InkColor::Blue)
                        .stroke_width(InkWidth::Medium)
                        .on_strokes_change(cx.listener(|this, strokes: &[InkStroke], _, cx| {
                            this.stroke_count = strokes.len();
                            this.svg_bytes = signature_to_svg(
                                strokes,
                                SIGNATURE_PAD_WIDTH,
                                SIGNATURE_PAD_HEIGHT,
                            )
                            .len();
                            cx.notify();
                        })),
                ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(SharedString::from(format!(
                        "{}: {} · SVG: {} bytes",
                        locale.text("当前笔划数", "Strokes"),
                        self.stroke_count,
                        self.svg_bytes
                    ))),
            );

        ComponentDocPage::new(&DOC, preview).into_any_element()
    }
}
