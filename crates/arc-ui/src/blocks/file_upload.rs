//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: registry/components/file-upload/file-upload.tsx + module.css.
//! 整块虚线 dropzone 覆盖整个区域（云图标 + 文案 + Browse），文件行带类型图标、
//! 滑动进度条与 26px 状态槽。上传由调用方执行：UploadRequest 提供取消信号与
//! 受代次保护的进度/完成回报，不内建网络请求。
use super::{child_id, text};
use crate::format_file_size;
use arc_motion::{
    ArcPresence, ArcPresenceConfig, arc_spring, arc_spring_with_options, is_reduced_motion,
    spring::SpringOptions,
};
use arc_tokens::{ActiveArcTheme as _, Radii, Typography};
use gpui_kit::{
    App, ElementId, Entity, ExternalPaths, IntoElement, ParentElement, PathPromptOptions,
    RenderOnce, Role, SharedString, Styled, TestSupportExt as _, WeakEntity, Window,
    assets::IconName, base::StyledExt as _, div, prelude::*, px, relative, svg,
};
use std::{
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileUploadItem {
    pub id: SharedString,
    pub path: PathBuf,
    pub name: SharedString,
    pub size: u64,
    pub mime: SharedString,
    pub error: Option<SharedString>,
}
impl FileUploadItem {
    pub fn new(
        id: impl Into<SharedString>,
        path: impl Into<PathBuf>,
        size: u64,
        mime: impl Into<SharedString>,
    ) -> Self {
        let path = path.into();
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
            .into();
        Self {
            id: id.into(),
            path,
            name,
            size,
            mime: mime.into(),
            error: None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadStatus {
    Uploading,
    Done,
    Failed,
}
#[derive(Clone, Debug)]
struct Upload {
    status: UploadStatus,
    progress: f32,
    generation: u64,
    cancel: Arc<AtomicBool>,
}
#[derive(Clone)]
struct State {
    files: Vec<FileUploadItem>,
    retained: Vec<FileUploadItem>,
    uploads: HashMap<SharedString, Upload>,
    serial: u64,
    notice: SharedString,
}
impl Drop for State {
    fn drop(&mut self) {
        for upload in self.uploads.values() {
            upload.cancel.store(true, Ordering::Release);
        }
    }
}
/// 可从后台任务检查取消；回报必须在 GPUI 主线程 update 中调用。
#[derive(Clone)]
pub struct UploadRequest {
    pub item: FileUploadItem,
    state: WeakEntity<State>,
    generation: u64,
    cancel: Arc<AtomicBool>,
}
impl UploadRequest {
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Acquire) || self.state.upgrade().is_none()
    }
    pub fn report_progress(&self, percent: f32, w: &mut Window, cx: &mut App) {
        self.update(None, percent, w, cx)
    }
    pub fn finish(&self, result: Result<(), SharedString>, w: &mut Window, cx: &mut App) {
        self.update(Some(result), 100.0, w, cx)
    }
    fn update(
        &self,
        result: Option<Result<(), SharedString>>,
        percent: f32,
        w: &mut Window,
        cx: &mut App,
    ) {
        if self.is_cancelled() {
            return;
        }
        let _ =
            self.state.update(cx, |s, _| {
                let Some(upload) = s.uploads.get_mut(&self.item.id).filter(|u| {
                    u.generation == self.generation && u.status == UploadStatus::Uploading
                }) else {
                    return;
                };
                if let Some(result) = result {
                    upload.status = if result.is_ok() {
                        UploadStatus::Done
                    } else {
                        UploadStatus::Failed
                    };
                    if upload.status == UploadStatus::Done {
                        upload.progress = 100.0;
                    }
                    s.notice = if let Err(error) = result {
                        error
                    } else {
                        format!("{} uploaded.", self.item.name).into()
                    };
                } else if percent.is_finite() {
                    upload.progress = percent.clamp(upload.progress, 100.0);
                }
            });
        w.refresh();
    }
}
type Change = Rc<dyn Fn(&[FileUploadItem], &mut Window, &mut App)>;
type Start = Rc<dyn Fn(UploadRequest, &mut Window, &mut App)>;
#[derive(Clone)]
struct Options {
    accept: SharedString,
    max_size: Option<u64>,
    multiple: bool,
    disabled: bool,
    controlled: Option<Vec<FileUploadItem>>,
    change: Option<Change>,
    start: Option<Start>,
}
pub fn file_upload_accepts(name: &str, mime: &str, accept: &str) -> bool {
    let types = accept
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();
    types.is_empty()
        || types.iter().any(|t| {
            if t.starts_with('.') {
                name.to_ascii_lowercase().ends_with(t)
            } else if let Some(prefix) = t.strip_suffix('*') {
                mime.to_ascii_lowercase().starts_with(prefix)
            } else {
                mime.eq_ignore_ascii_case(t)
            }
        })
}
fn inferred_mime(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "md" | "rs" => "text/plain",
        "csv" => "text/csv",
        "json" => "application/json",
        "zip" => "application/zip",
        _ => "application/octet-stream",
    }
}
fn start_upload(
    state: &Entity<State>,
    item: &FileUploadItem,
    start: &Option<Start>,
    w: &mut Window,
    cx: &mut App,
) {
    if item.error.is_some() || start.is_none() {
        return;
    }
    let cancel = Arc::new(AtomicBool::new(false));
    let generation = state.update(cx, |s, _| {
        s.serial += 1;
        if let Some(old) = s.uploads.remove(&item.id) {
            old.cancel.store(true, Ordering::Release);
        }
        s.uploads.insert(
            item.id.clone(),
            Upload {
                status: UploadStatus::Uploading,
                progress: 0.0,
                generation: s.serial,
                cancel: cancel.clone(),
            },
        );
        s.serial
    });
    if let Some(start) = start {
        start(
            UploadRequest {
                item: item.clone(),
                state: state.downgrade(),
                generation,
                cancel,
            },
            w,
            cx,
        )
    }
}
fn add_paths(
    state: &Entity<State>,
    paths: &[PathBuf],
    options: &Options,
    w: &mut Window,
    cx: &mut App,
) {
    if options.disabled || paths.is_empty() {
        return;
    }
    let mut incoming = vec![];
    for path in paths
        .iter()
        .take(if options.multiple { usize::MAX } else { 1 })
    {
        let metadata = std::fs::metadata(path);
        let serial = state.update(cx, |s, _| {
            s.serial += 1;
            s.serial
        });
        let mut item = FileUploadItem::new(
            format!("upload-{serial}"),
            path,
            metadata.as_ref().map(|m| m.len()).unwrap_or(0),
            inferred_mime(path),
        );
        item.error = if !metadata.is_ok_and(|m| m.is_file()) {
            Some("Cannot read this file.".into())
        } else if !file_upload_accepts(&item.name, &item.mime, &options.accept) {
            Some("This file type is not accepted.".into())
        } else if options.max_size.is_some_and(|limit| item.size > limit) {
            Some("File exceeds the size limit.".into())
        } else {
            None
        };
        incoming.push(item);
    }
    let mut files = options
        .controlled
        .clone()
        .unwrap_or_else(|| state.read(cx).files.clone());
    if !options.multiple {
        files.clear();
        state.update(cx, |s, _| {
            for upload in s.uploads.values() {
                upload.cancel.store(true, Ordering::Release);
            }
            s.uploads.clear();
        });
    }
    files.extend(incoming.clone());
    state.update(cx, |s, _| {
        if options.controlled.is_none() {
            s.files = files.clone();
        }
        s.notice = format!(
            "{} files added; {} need attention.",
            incoming.len(),
            incoming.iter().filter(|i| i.error.is_some()).count()
        )
        .into();
    });
    if let Some(cb) = &options.change {
        cb(&files, w, cx)
    }
    for item in incoming {
        start_upload(state, &item, &options.start, w, cx)
    }
    w.refresh();
}
#[derive(IntoElement)]
pub struct FileUpload {
    id: ElementId,
    label: SharedString,
    description: SharedString,
    options: Options,
}
impl FileUpload {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Upload files".into(),
            description: "Drop files here or browse from your device.".into(),
            options: Options {
                accept: "".into(),
                max_size: None,
                multiple: true,
                disabled: false,
                controlled: None,
                change: None,
                start: None,
            },
        }
    }
    pub fn label(mut self, v: impl Into<SharedString>) -> Self {
        self.label = v.into();
        self
    }
    pub fn description(mut self, v: impl Into<SharedString>) -> Self {
        self.description = v.into();
        self
    }
    pub fn accept(mut self, v: impl Into<SharedString>) -> Self {
        self.options.accept = v.into();
        self
    }
    pub fn max_size(mut self, v: u64) -> Self {
        self.options.max_size = Some(v);
        self
    }
    pub fn multiple(mut self, v: bool) -> Self {
        self.options.multiple = v;
        self
    }
    pub fn disabled(mut self, v: bool) -> Self {
        self.options.disabled = v;
        self
    }
    pub fn value(mut self, v: impl IntoIterator<Item = FileUploadItem>) -> Self {
        self.options.controlled = Some(v.into_iter().collect());
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&[FileUploadItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.options.change = Some(Rc::new(f));
        self
    }
    pub fn on_upload(mut self, f: impl Fn(UploadRequest, &mut Window, &mut App) + 'static) -> Self {
        self.options.start = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for FileUpload {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state(child_id(&self.id, "state"), cx, |_, _| State {
            files: vec![],
            retained: vec![],
            uploads: HashMap::new(),
            serial: 0,
            notice: "".into(),
        });
        let colors = cx.arc_theme().colors;
        let reduced = is_reduced_motion(cx);
        let files = self
            .options
            .controlled
            .clone()
            .unwrap_or_else(|| state.read(cx).files.clone());
        let options = self.options;
        let pick = options.clone();
        let drop = options.clone();
        let drop_disabled = options.disabled;
        let st = state.clone();
        let drop_state = state.clone();

        // 上游整块 dropzone：云图标 + 文案 + Browse 覆盖整个区域，点击任意处打开选择器。
        let dropzone = div()
            .id(child_id(&self.id, "dropzone"))
            .test_support()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .tab_index(0)
            .tab_stop(true)
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .min_h(px(92.0))
            .p(px(16.0))
            .w_full()
            .border_1()
            .border_dashed()
            .rounded(Radii::PANEL)
            .border_color(colors.border_strong)
            .bg(colors.surface)
            .when(!options.disabled, |zone| {
                zone.on_click(move |_, w, cx| {
                    let rx = cx.prompt_for_paths(PathPromptOptions {
                        files: true,
                        directories: false,
                        multiple: pick.multiple,
                        prompt: None,
                    });
                    let st = st.downgrade();
                    let opts = pick.clone();
                    w.spawn(cx, async move |cx| {
                        if let Ok(Ok(Some(paths))) = rx.await {
                            let _ = cx.update(|w, cx| {
                                if let Some(st) = st.upgrade() {
                                    add_paths(&st, &paths, &opts, w, cx)
                                }
                            });
                        }
                    })
                    .detach();
                })
                .hover(move |s| s.border_color(colors.accent).bg(colors.accent_subtle))
                .drag_over::<ExternalPaths>(move |style, _, _, _| {
                    style.border_color(colors.accent).bg(colors.accent_subtle)
                })
            })
            .when(options.disabled, |zone| zone.opacity(0.52))
            .can_drop(move |payload, _, _| !drop_disabled && payload.is::<ExternalPaths>())
            .on_drop(move |paths: &ExternalPaths, w, cx| {
                add_paths(&drop_state, paths.paths(), &drop, w, cx)
            })
            .child(
                // 悬停时云图标向上抬 3px 的弹簧由 ArcPresence 的轨道值近似为静态偏移。
                div().flex_none().text_color(colors.accent_strong).child(
                    svg()
                        .path(IconName::CloudUpload.path())
                        .size(px(20.0))
                        .text_color(colors.accent_strong),
                ),
            )
            .child(
                div()
                    .min_w(px(0.0))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .child(
                        div()
                            .text_size(Typography::TEXT_SM)
                            .font_medium()
                            .text_color(colors.foreground)
                            .child(self.label.clone()),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(self.description.clone()),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(Typography::TEXT_XS)
                    .font_medium()
                    .text_color(colors.accent_strong)
                    .child("Browse"),
            );
        let mut root = super::surface(cx)
            .id(self.id.clone())
            .child(dropzone)
            .child(
                div()
                    .id(child_id(&self.id, "status"))
                    .role(Role::Status)
                    .when(!state.read(cx).notice.is_empty(), |s| {
                        s.mt(px(8.0)).child(text(state.read(cx).notice.clone(), cx))
                    }),
            );
        let mut retained = state.read(cx).retained.clone();
        for item in &files {
            if let Some(old) = retained.iter_mut().find(|i| i.id == item.id) {
                *old = item.clone()
            } else {
                retained.push(item.clone())
            }
        }
        let mut keep = vec![];
        for item in retained {
            let present = files.iter().any(|i| i.id == item.id);
            let id = child_id(&self.id, format!("file-{}", item.id));
            let presence = ArcPresence::new((id.clone(), "presence"), present)
                .animate_initial(false)
                .sample(w, cx);
            if !presence.should_render() {
                continue;
            }
            keep.push(item.clone());
            let upload = state.read(cx).uploads.get(&item.id).cloned();
            let st = state.clone();
            let removed = item.clone();
            let opts = options.clone();
            let row = file_row(
                id.clone(),
                &item,
                upload,
                present,
                presence.progress,
                reduced,
                options.disabled,
                state.clone(),
                opts.start.clone(),
                st,
                removed,
                opts,
                w,
                cx,
            );
            root = root.child(row);
        }
        state.update(cx, |s, _| {
            s.retained = keep;
            let valid = files
                .iter()
                .map(|i| i.id.clone())
                .collect::<std::collections::HashSet<_>>();
            s.uploads.retain(|id, u| {
                if valid.contains(id) {
                    true
                } else {
                    u.cancel.store(true, Ordering::Release);
                    false
                }
            });
        });
        root.text_size(Typography::TEXT_SM)
    }
}

/// 上游 FileRow：类型图标 + 名称/大小/阶段 + 滑动进度条 + 26px 状态槽 + 移除按钮。
/// 完成的上传保留进度条直到弹簧走到终点（`filled` 门槛），“Uploaded” 标签不提前出现。
#[allow(clippy::too_many_arguments)]
fn file_row(
    id: ElementId,
    item: &FileUploadItem,
    upload: Option<Upload>,
    present: bool,
    presence: f32,
    reduced: bool,
    disabled: bool,
    state: Entity<State>,
    start: Option<Start>,
    st: Entity<State>,
    removed: FileUploadItem,
    opts: Options,
    w: &mut Window,
    cx: &mut App,
) -> gpui_kit::AnyElement {
    let colors = cx.arc_theme().colors;
    let status = upload.as_ref().map(|u| u.status);
    // 上游：done 时弹簧未到 99.5 仍显示 “Uploading” 并保留进度条（filled 门槛），
    // 减少动画时立即切换。同一个弹簧同时驱动百分比与进度条，两者永远一致。
    let filled = match status {
        Some(UploadStatus::Done) => {
            reduced
                || arc_spring_with_options(
                    (id.clone(), "progress"),
                    100.0,
                    SpringOptions::new(cx.arc_theme().motion.spring.smooth),
                    w,
                    cx,
                )
                .value
                    >= 99.5
        }
        Some(UploadStatus::Uploading) => false,
        _ => true,
    };
    let shown = match status {
        Some(UploadStatus::Done) if !filled => Some(UploadStatus::Uploading),
        other => other,
    };
    let progress = status.is_some().then(|| {
        arc_spring(
            (id.clone(), "progress"),
            if status == Some(UploadStatus::Done) {
                100.0
            } else {
                upload.as_ref().map(|u| u.progress).unwrap_or(0.0)
            },
            cx.arc_theme().motion.spring.smooth,
            w,
            cx,
        )
        .clamp(0.0, 100.0)
    });
    let phase_text = match shown {
        Some(UploadStatus::Uploading) => {
            format!("Uploading {:.0}%", progress.unwrap_or(0.0))
        }
        Some(UploadStatus::Done) => "Uploaded".to_owned(),
        Some(UploadStatus::Failed) => "Upload failed".to_owned(),
        None => String::new(),
    };

    // 进度条折叠进出场：done 且已到终点后按弹簧收起（上游 exit delay 0.24s 近似）。
    let bar_presence =
        ArcPresence::new((id.clone(), "bar"), shown == Some(UploadStatus::Uploading))
            .config(ArcPresenceConfig {
                enter_duration: cx.arc_theme().motion.duration.standard,
                exit_duration: cx.arc_theme().motion.duration.exit
                    + cx.arc_theme().motion.duration.fast,
                ..ArcPresenceConfig::default()
            })
            .animate_initial(false)
            .sample(w, cx);

    let mut copy = div()
        .min_w(px(0.0))
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(Typography::TEXT_SM)
                .font_medium()
                .text_color(colors.foreground)
                .truncate()
                .child(item.name.clone()),
        )
        .child(
            div()
                .text_size(Typography::TEXT_XS)
                .text_color(colors.text_muted)
                .flex()
                .flex_row()
                .flex_wrap()
                .child(format_file_size(item.size))
                .when(phase_text.is_empty() && item.error.is_none(), |d| d)
                .when(!phase_text.is_empty(), |d| {
                    d.child(div().px(px(5.0)).child("·"))
                        .child(div().child(phase_text.clone()))
                }),
        );
    if let Some(error) = &item.error {
        copy = copy.child(
            div()
                .text_size(Typography::TEXT_XS)
                .text_color(colors.danger)
                .child(error.clone()),
        );
    }
    if bar_presence.should_render() && progress.is_some() {
        let frac = (progress.unwrap_or(0.0) / 100.0).clamp(0.0, 1.0);
        copy = copy.child(
            div()
                .id(child_id(&id, "bar"))
                .test_support()
                .mt(px(5.0))
                .mb(px(1.0))
                .h(px(3.0))
                .overflow_hidden()
                .rounded_full()
                .bg(colors.border)
                .opacity(bar_presence.progress)
                .child(
                    div()
                        .h_full()
                        .w(relative(frac))
                        .min_w(px(0.0))
                        .rounded_full()
                        .bg(colors.accent),
                ),
        );
    }

    // 26px 状态槽：ready/done 为对勾，failed 为重试按钮。
    let status_slot = div()
        .flex_none()
        .size(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .id(child_id(&id, "status-slot"))
        .test_support();
    let status_slot = if shown == Some(UploadStatus::Failed) {
        let retry_state = state.clone();
        let retry = item.clone();
        let retry_start = start.clone();
        status_slot.child(
            div()
                .id(child_id(&id, "retry"))
                .test_support()
                .role(Role::Button)
                .aria_label(format!("Retry {}", item.name))
                .tab_index(0)
                .tab_stop(true)
                .cursor_pointer()
                .size(px(26.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(colors.text_secondary)
                .when(disabled || !present, |d| d.opacity(0.52))
                .hover(move |s| s.bg(colors.surface).text_color(colors.foreground))
                .on_click(move |_, w, cx| {
                    if disabled || !present {
                        return;
                    }
                    start_upload(&retry_state, &retry, &retry_start, w, cx);
                    w.refresh()
                })
                .child(
                    svg()
                        .path(IconName::RotateCw.path())
                        .size(px(14.0))
                        .text_color(colors.text_secondary),
                ),
        )
    } else if shown == Some(UploadStatus::Done) {
        status_slot.child(
            svg()
                .path(IconName::Check.path())
                .size(px(14.0))
                .text_color(colors.success),
        )
    } else {
        status_slot
    };

    let remove_state = st.clone();
    let removed_item = removed.clone();
    let remove_opts = opts.clone();
    let row = div()
        .id(id.clone())
        .test_support()
        .opacity(presence)
        .mt(px(6.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .p(px(10.0))
        .pl(px(12.0))
        .rounded(Radii::CONTROL)
        .border_1()
        .border_color(colors.border_subtle)
        .bg(colors.surface_muted)
        .child(
            div()
                .flex_none()
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(file_type_icon(&item.mime, &item.name).path())
                        .size(px(16.0))
                        .text_color(colors.text_secondary),
                ),
        )
        .child(copy)
        .child(status_slot)
        .child(
            div()
                .id(child_id(&id, "remove"))
                .test_support()
                .role(Role::Button)
                .aria_label(format!("Remove {}", item.name))
                .tab_index(0)
                .tab_stop(true)
                .cursor_pointer()
                .size(px(26.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .text_color(colors.text_muted)
                .when(disabled || !present, |d| d.opacity(0.52))
                .hover(move |s| s.bg(colors.surface).text_color(colors.foreground))
                .on_click(move |_, w, cx| {
                    if disabled || !present {
                        return;
                    }
                    remove_state.update(cx, |s, _| {
                        if let Some(upload) = s.uploads.remove(&removed_item.id) {
                            upload.cancel.store(true, Ordering::Release);
                        }
                    });
                    let next = remove_opts
                        .controlled
                        .clone()
                        .unwrap_or_else(|| remove_state.read(cx).files.clone())
                        .into_iter()
                        .filter(|i| i.id != removed_item.id)
                        .collect::<Vec<_>>();
                    if remove_opts.controlled.is_none() {
                        remove_state.update(cx, |s, _| s.files = next.clone());
                    }
                    if let Some(cb) = &remove_opts.change {
                        cb(&next, w, cx)
                    }
                    w.refresh();
                })
                .child(
                    svg()
                        .path(IconName::Close.path())
                        .size(px(15.0))
                        .text_color(colors.text_muted),
                ),
        );
    row.into_any_element()
}

/// 上游 FileTypeIcon：按 MIME / 扩展名选 file-image / file-text / file-archive / file。
fn file_type_icon(mime: &str, name: &str) -> IconName {
    if mime.starts_with("image/") {
        IconName::FileImage
    } else if mime.starts_with("text/") {
        IconName::FileText
    } else if mime.contains("zip") || name.to_ascii_lowercase().ends_with(".gz") {
        IconName::FileArchive
    } else {
        IconName::File
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::TestAppContext;
    use std::cell::RefCell;

    struct UploadTestHost;
    impl gpui_kit::Render for UploadTestHost {
        fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
            div()
        }
    }

    fn state(cx: &mut App) -> Entity<State> {
        cx.new(|_| State {
            files: vec![],
            retained: vec![],
            uploads: HashMap::new(),
            serial: 0,
            notice: "".into(),
        })
    }

    #[gpui_kit::test]
    fn upload_reports_are_monotonic_and_stale_requests_are_cancelled(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| UploadTestHost);
        let completed = Rc::new(RefCell::new(None));
        let captured_result = completed.clone();
        cx.update(|w, cx| {
            let state = state(cx);
            let item = FileUploadItem::new("a", "example.txt", 4, "text/plain");
            let requests = Rc::new(RefCell::new(Vec::new()));
            let captured = requests.clone();
            let start: Option<Start> = Some(Rc::new(move |r, _, _| captured.borrow_mut().push(r)));
            start_upload(&state, &item, &start, w, cx);
            let first = requests.borrow()[0].clone();
            first.report_progress(60.0, w, cx);
            first.report_progress(10.0, w, cx);
            first.report_progress(f32::NAN, w, cx);
            assert_eq!(state.read(cx).uploads[&item.id].progress, 60.0);
            first.finish(Err("Retry me".into()), w, cx);
            assert_eq!(
                state.read(cx).uploads[&item.id].status,
                UploadStatus::Failed
            );
            start_upload(&state, &item, &start, w, cx);
            assert!(first.is_cancelled());
            first.finish(Ok(()), w, cx);
            assert_eq!(
                state.read(cx).uploads[&item.id].status,
                UploadStatus::Uploading
            );
            let retry = requests.borrow()[1].clone();
            retry.report_progress(150.0, w, cx);
            assert_eq!(state.read(cx).uploads[&item.id].progress, 100.0);
            retry.finish(Ok(()), w, cx);
            retry.finish(Err("Late result".into()), w, cx);
            assert_eq!(state.read(cx).uploads[&item.id].status, UploadStatus::Done);
            *captured_result.borrow_mut() = Some(retry);
            drop(state);
        });
        // GPUI 在 update 结束后释放无强引用的实体。
        cx.update(|_, _| {});
        assert!(completed.borrow().as_ref().unwrap().is_cancelled());
    }

    #[gpui_kit::test]
    fn add_paths_enforces_size_type_single_selection_and_disabled(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| UploadTestHost);
        cx.update(|w, cx| {
            let state = state(cx);
            // 只读取仓库已有源码，不创建或上传真实用户文件。
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/blocks/file_upload.rs");
            let mut options = FileUpload::new("validation").options;
            options.multiple = false;
            options.accept = ".rs".into();
            options.max_size = Some(1);
            add_paths(&state, &[path.clone(), path.clone()], &options, w, cx);
            assert_eq!(state.read(cx).files.len(), 1);
            assert_eq!(
                state.read(cx).files[0].error.as_deref(),
                Some("File exceeds the size limit.")
            );
            options.max_size = None;
            options.accept = "image/*".into();
            add_paths(&state, std::slice::from_ref(&path), &options, w, cx);
            assert_eq!(
                state.read(cx).files[0].error.as_deref(),
                Some("This file type is not accepted.")
            );
            options.accept = ".rs".into();
            add_paths(&state, std::slice::from_ref(&path), &options, w, cx);
            assert!(state.read(cx).files[0].error.is_none());
            let original = state.read(cx).files.clone();
            add_paths(&state, &[], &options, w, cx);
            assert_eq!(state.read(cx).files, original);
            options.disabled = true;
            add_paths(&state, &[path], &options, w, cx);
            assert_eq!(state.read(cx).files, original);
        });
    }

    #[test]
    fn accept_handles_extensions_mime_and_wildcards() {
        assert!(file_upload_accepts("A.PNG", "image/png", ".png"));
        assert!(file_upload_accepts("x", "image/png", "image/*"));
        assert!(file_upload_accepts(
            "x",
            "application/pdf",
            "text/*,application/pdf"
        ));
        assert!(!file_upload_accepts(
            "a.exe",
            "application/octet-stream",
            "image/*"
        ));
    }
}
