//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P4 `file-dropzone`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing, Typography};
use arc_ui::{
    FileDropzone, FileDropzoneItem, FileDropzoneListPlacement, FileDropzoneStatus,
    file_dropzone_add, format_file_size,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const DOC: ComponentDoc = ComponentDoc {
    id: "file-dropzone",
    stage: "P4",
    registry_id: "file-dropzone",
    name: Bilingual::new("文件拖拽上传区 File dropzone", "File dropzone"),
    description: Bilingual::new(
        "集拖拽目标与文件列表于一体的上传区域：列表行展示文件名、字节大小与状态（uploading 进度条、uploaded 成功色、failed 错误原因），支持数量上限 `max_files`、单文件替换、紧凑折叠阈值 `compact_at` 与移除单行。",
        "A drop target paired with a staged file list: each row displays file name, formatted size, and status (uploading progress bar, uploaded success tone, failed reason), with `max_files` limits, single-file replacement, `compact_at` folding, and row removal.",
    ),
    preview_code: r#"FileDropzone::new("assets-dropzone")
    .label("Add files")
    .description("Drop files here or choose from your device")
    .max_files(5)
    .items(items)
    .on_items_change(cx.listener(|this, next: &[FileDropzoneItem], _, cx| {
        this.items = next.to_vec();
        cx.notify();
    }))"#,
    when_to_use: &[
        Bilingual::new(
            "表单或工作流需要一次选择多个附件并展示上传进度与失败原因时。",
            "When a form or workflow stages multiple attachments with per-file upload status and error reasons.",
        ),
        Bilingual::new(
            "需要限制最大文件数、单文件覆盖或去重同名文件时。",
            "When you need file-count caps, single-file replacement, or duplicate-name filtering.",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "只需单个路径文本输入时，直接用 `Input` 更轻量。",
        "For a plain path string input, use `Input` instead.",
    )],
    usage_intro: Bilingual::new(
        "使用 `FileDropzone::new(id)` 创建上传区，通过 `.items(Vec<FileDropzoneItem>)` 传入初始或受控文件列表，辅助函数 `file_dropzone_add` 与 `format_file_size` 可用于外部校验与格式化。",
        "Create a dropzone with `FileDropzone::new(id)` and pass staged rows via `.items(Vec<FileDropzoneItem>)`. Use `file_dropzone_add` and `format_file_size` for validation and formatting.",
    ),
    usage_code: r#"use arc_ui::{FileDropzone, FileDropzoneItem, FileDropzoneStatus};

FileDropzone::new("spec-upload")
    .label("Upload specification")
    .max_files(4)
    .compact_at(3)
    .items(vec![
        FileDropzoneItem::new("f1", "architecture.pdf", 1024 * 640)
            .status(FileDropzoneStatus::Uploaded),
    ])"#,
    api_props: &[
        ApiPropDoc {
            name: "label / description",
            ty: "SharedString",
            default: "\"Add files\" / \"Drop files here...\"",
            description: Bilingual::new(
                "上传区主提示标题与副说明文案。",
                "Primary prompt heading and secondary helper copy inside the drop target.",
            ),
        },
        ApiPropDoc {
            name: "items",
            ty: "Vec<FileDropzoneItem>",
            default: "[]",
            description: Bilingual::new(
                "文件行列表，每行包含 id、name、size、status、progress、error。",
                "Staged file rows carrying id, name, size, status, progress, and optional error.",
            ),
        },
        ApiPropDoc {
            name: "max_files / max_size",
            ty: "usize / Option<u64>",
            default: "5 / None",
            description: Bilingual::new(
                "最大允许文件数量与单文件字节上限。",
                "Maximum staged file count and optional per-file byte limit.",
            ),
        },
        ApiPropDoc {
            name: "list_placement / compact_at",
            ty: "FileDropzoneListPlacement / Option<usize>",
            default: "Below / None",
            description: Bilingual::new(
                "列表放置位置以及触发紧凑高度折叠的文件数量阈值。",
                "List placement mode and row count threshold that folds the prompt bar.",
            ),
        },
        ApiPropDoc {
            name: "on_items_change",
            ty: "Callback",
            default: "None",
            description: Bilingual::new(
                "文件列表变化时回调 `&[FileDropzoneItem]`。",
                "Invoked with `&[FileDropzoneItem]` whenever rows change.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "在上传区域与各文件行的移除按钮间移动焦点。",
                "Moves focus between the drop target and per-row remove buttons.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new(
                "触发当前聚焦的移除按钮。",
                "Activates the focused remove button on a staged row.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "拖拽目标带 `Role::Button` 与 `aria_label`；每个文件行带 `Role::ListItem`，移除按钮标注 `Remove <name>`。",
            "The drop target exposes `Role::Button` and `aria_label`; each row uses `Role::ListItem` with a labelled `Remove <name>` button.",
        ),
        Bilingual::new(
            "状态文案同时结合语义色（success / danger）与文字说明，不依赖纯色区分。",
            "Status indicators combine semantic tokens (success/danger) with explicit text labels.",
        ),
    ],
    motion: &[Bilingual::new(
        "上传进度条使用主题 `control_fill` 与 `control_track` 呈现；减弱动画模式下保持瞬时状态切换。",
        "Upload progress uses themed `control_fill` over `control_track`, switching cleanly under reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "默认撑满父容器宽度；达到 `compact_at` 时上传区从 120px 折叠为 56px 紧凑条。",
        "Fills container width by default and folds from 120px to a 56px compact bar once `compact_at` is reached.",
    )],
    performance: &[Bilingual::new(
        "文件大小格式化与去重校验为纯 O(n) 逻辑，无额外布局重排。",
        "Size formatting and duplicate filtering are pure O(n) operations without extra layout passes.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/file-dropzone/file-dropzone.tsx`；桌面端系统文件选择与拖入适配差异记录于 `crates/arc-ui/src/inputs/file_dropzone.rs` 文件头。",
        "Upstream: `Arc源码/arc-library/registry/components/file-dropzone/file-dropzone.tsx`; desktop file-picker and OS drag-hover deviations are documented in `crates/arc-ui/src/inputs/file_dropzone.rs`.",
    )],
};

pub struct FileDropzoneStory {
    items: Vec<FileDropzoneItem>,
}

impl FileDropzoneStory {
    pub fn new() -> Self {
        Self {
            items: vec![
                FileDropzoneItem::new("f1", "arc-design-spec.pdf", 1024 * 640)
                    .status(FileDropzoneStatus::Uploaded),
                FileDropzoneItem::new("f2", "motion-curves.json", 1024 * 1024 * 2 + 400_000)
                    .status(FileDropzoneStatus::Uploading)
                    .progress(64.0),
                FileDropzoneItem::new("f3", "raw-capture.mov", 1024 * 1024 * 18)
                    .status(FileDropzoneStatus::Failed)
                    .error("Exceeds 10 MB limit")
                    .retryable(true),
            ],
        }
    }
}

impl Render for FileDropzoneStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let colors = cx.arc_theme().colors;
        let total_bytes: u64 = self.items.iter().map(|i| i.size).sum();
        let _ = (file_dropzone_add, FileDropzoneListPlacement::Below);

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div().w(px(460.0)).child(
                    FileDropzone::new("story-file-dropzone")
                        .label(locale.text("添加附件", "Add attachments"))
                        .description(locale.text(
                            "将文件拖到此处或点击打开系统文件选择器",
                            "Drop files here or choose from your device",
                        ))
                        .max_files(5)
                        .max_size(10 * 1024 * 1024)
                        .compact_at(4)
                        .items(self.items.clone())
                        .on_items_change(cx.listener(|this, next: &[FileDropzoneItem], _, cx| {
                            this.items = next.to_vec();
                            cx.notify();
                        })),
                ),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(SharedString::from(format!(
                        "{}: {}",
                        locale.text("示例文件总计", "Seeded total size"),
                        format_file_size(total_bytes)
                    ))),
            );

        ComponentDocPage::new(&DOC, preview).into_any_element()
    }
}
