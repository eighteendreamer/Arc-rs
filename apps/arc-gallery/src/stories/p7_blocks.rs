//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! P7 七个独立 registry 页面，共享文档壳而不重复维护安装与验收说明。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Spacing};
use arc_ui::{
    BadgeTone, Button, ChangelogEntry, ChangelogFeed, ChangelogKind, ChangelogMedia,
    ComparisonColumn, ComparisonRow, ComparisonSection, ComparisonTable, ComparisonValue,
    EmptyStates, FileUpload, NotificationCenter, NotificationItem, NotificationTone, OtpInput,
    OtpInputMode, PageFile, PageHeader, PageIssue, PagePerson, PageUpdate,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

const fn prop(
    name: &'static str,
    ty: &'static str,
    default: &'static str,
    zh: &'static str,
    en: &'static str,
) -> ApiPropDoc {
    ApiPropDoc {
        name,
        ty,
        default,
        description: Bilingual::new(zh, en),
    }
}
const WHEN_TO_USE: &[Bilingual] = &[Bilingual::new(
    "桌面工作区内组合现有 Arc 组件，展示可交互区块。",
    "Compose Arc controls into interactive desktop blocks.",
)];
const WHEN_NOT: &[Bilingual] = &[Bilingual::new(
    "不负责后端、权限、持久化或真实业务请求。",
    "No backend, authorization, persistence, or real business requests.",
)];
const KEYS: &[KeyBindingDoc] = &[
    KeyBindingDoc {
        key: "Tab / Shift+Tab",
        action: Bilingual::new("在可操作控件间移动焦点。", "Move focus between controls."),
    },
    KeyBindingDoc {
        key: "Enter / Space",
        action: Bilingual::new(
            "激活聚焦按钮；输入框保持原生编辑。",
            "Activate focused buttons; inputs retain native editing.",
        ),
    },
];
const A11Y: &[Bilingual] = &[Bilingual::new(
    "使用原生区域、列表与输入语义；真实读屏尚待验收。",
    "Native region, list, and input semantics; actual screen-reader acceptance pending.",
)];
const MOTION: &[Bilingual] = &[Bilingual::new(
    "复用 ArcPresence 和统一弹簧/reduced motion；全部上游动效、像素和曲线验收尚未完成。",
    "Shared presence, springs, and reduced motion. Full upstream motion, pixel and curve acceptance pending.",
)];
const RESPONSIVE: &[Bilingual] = &[Bilingual::new(
    "宽度跟随容器、操作区折行；具体差异见区块说明。",
    "Container sizing and wrapping actions; see block-specific differences.",
)];
const PERFORMANCE: &[Bilingual] = &[Bilingual::new(
    "本地状态，无新增运行时依赖；120Hz 尚未实测。",
    "Local state, no new runtime dependency; physical 120Hz unmeasured.",
)];
const fn doc(
    id: &'static str,
    name: Bilingual,
    description: Bilingual,
    code: &'static str,
    props: &'static [ApiPropDoc],
    notes: &'static [Bilingual],
) -> ComponentDoc {
    ComponentDoc {
        id,
        stage: "P7",
        registry_id: id,
        name,
        description,
        preview_code: code,
        when_to_use: WHEN_TO_USE,
        when_not_to_use: WHEN_NOT,
        usage_intro: Bilingual::new(
            "为组件和数据项提供稳定且唯一的 id；回调只报告意图，业务操作由调用方负责。",
            "Give components and records stable unique ids. Callbacks report intent; the owner performs business operations.",
        ),
        usage_code: code,
        api_props: props,
        keyboard: KEYS,
        accessibility: A11Y,
        motion: MOTION,
        responsive: RESPONSIVE,
        performance: PERFORMANCE,
        ai_notes: notes,
    }
}
const NOTIFICATION_DOC: ComponentDoc = doc(
    "notification-center",
    Bilingual::new("通知中心 Notification center", "Notification center"),
    Bilingual::new(
        "全部/未读筛选、摘要与正文、单项和批量已读、删除、清理、空状态与焦点交接。",
        "All/unread filtering, previews and bodies, individual and bulk read actions, dismissal, cleanup, empty states, and focus hand-off.",
    ),
    r#"NotificationCenter::new("updates")
    .notifications([NotificationItem::new("ready", "Build ready", "now")])
    .on_read_change(|item, read, _, _| println!("{}: {read}", item.id))"#,
    &[
        prop(
            "notifications",
            "Vec<NotificationItem>",
            "[]",
            "首次挂载初值；读/删除在内部维护。",
            "Initial records; read/dismiss state is maintained internally.",
        ),
        prop(
            "label",
            "SharedString",
            "Notifications",
            "触发器和面板名称。",
            "Trigger and panel name.",
        ),
        prop(
            "open / on_open_change",
            "bool / callback",
            "uncontrolled",
            "可受控开关，Escape 或外部点击关闭。",
            "Optional controlled opening; Escape/outside press dismisses.",
        ),
        prop(
            "on_read_change / on_dismiss",
            "callbacks",
            "None",
            "报告单项及批量变化。",
            "Report individual and bulk changes.",
        ),
        prop(
            "avoid_collisions",
            "bool",
            "true",
            "Radix 式防碰撞：下方放不下且上方更宽裕时翻到上方，靠近视口左缘时改左对齐。",
            "Radix-style collision avoidance: flips above when the bottom is tight and top space is larger, and aligns left near the viewport's left edge.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。读/删除后会聚焦下一条或页签；面板经 deferred 提升到独立绘制层，关闭时整体淡出并沿离开方向位移 5px（130ms），再卸载。",
        "Available since v0.2.0. Read/dismiss focuses the next row or the tabs; the panel is raised into a deferred layer and fades out with a 5 px lift along its exit direction over 130 ms before it unmounts.",
    )],
);
const UPLOAD_DOC: ComponentDoc = doc(
    "file-upload",
    Bilingual::new("文件上传 File upload", "File upload"),
    Bilingual::new(
        "原生选择与路径拖入，验证类型/大小，回报上传进度、失败重试和取消。",
        "Native selection and path drop with type/size validation, progress, retry, and cancellation.",
    ),
    r#"FileUpload::new("attachments")
    .accept("image/*,.pdf").max_size(10 * 1024 * 1024)
    .on_upload(|request, window, cx| {
        request.report_progress(50.0, window, cx);
        request.finish(Ok(()), window, cx);
    })"#,
    &[
        prop(
            "label / description",
            "SharedString",
            "Upload files / Drop files…",
            "标题和拖入说明。",
            "Label and drop hint.",
        ),
        prop(
            "accept",
            "SharedString",
            "empty",
            "扩展名、具体 MIME 或 image/*，逗号分隔。",
            "Comma-separated extensions, MIME types, or image/* wildcards.",
        ),
        prop(
            "max_size",
            "u64 bytes",
            "None",
            "超过上限保留错误行。",
            "Oversized files retain an error row.",
        ),
        prop(
            "multiple / disabled",
            "bool",
            "true / false",
            "多文件与禁用。",
            "Multiple selection and disabled mode.",
        ),
        prop(
            "value / on_change",
            "Vec<FileUploadItem> / callback",
            "uncontrolled",
            "受控列表需要回写 value。",
            "Controlled lists must feed the new value back.",
        ),
        prop(
            "on_upload",
            "Fn(UploadRequest, Window, App)",
            "None",
            "主线程回报 progress/finish；移除或卸载取消，旧代次不覆盖新结果。",
            "Report progress/finish on the UI thread; removal/unmount cancels and stale generations are ignored.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。MIME 基于扩展名推断，不是安全检测；真实网络上传由应用实现。Gallery 的模拟成功/失败不发送文件。",
        "Available since v0.2.0. MIME inference uses extensions, not security inspection. Implement real upload in the owner. Gallery simulations never send files.",
    )],
);
const OTP_DOC: ComponentDoc = doc(
    "otp-input",
    Bilingual::new("验证码输入 Otp input", "OTP input"),
    Bilingual::new(
        "逐槽输入、粘贴填充、方向导航、退格与 Delete、错误和禁用状态。",
        "Per-slot input, paste distribution, arrow navigation, Backspace/Delete, errors, and disabled state.",
    ),
    r#"OtpInput::new("code", "Verification code")
    .length(6).description("Enter the six-digit code")
    .on_change(|value, _, _| println!("{value}"))"#,
    &[
        prop(
            "label / length",
            "SharedString / usize",
            "required / 6",
            "每槽具有位次名称；长度最少为 1。",
            "Each slot has a positional name; length is at least one.",
        ),
        prop(
            "value / on_change",
            "SharedString / callback",
            "uncontrolled",
            "可受控值与变化回调。",
            "Optional controlled value and change callback.",
        ),
        prop(
            "input_mode",
            "OtpInputMode",
            "Numeric",
            "Numeric 仅 ASCII 数字；Text 保留 Unicode。",
            "Numeric accepts ASCII digits; Text preserves Unicode.",
        ),
        prop(
            "description / error",
            "SharedString",
            "None",
            "复用共享 helper/error 提示。",
            "Shared helper/error messages.",
        ),
        prop(
            "auto_focus / disabled",
            "bool",
            "false / false",
            "首次自动聚焦和禁用。",
            "Initial autofocus and disabled state.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。左右键定位相邻槽，空槽 Backspace 清除前槽，Delete 只清当前槽；焦点环依据实测单槽边界，组内滑行，外部进入及容器缩放直接对齐，失焦原地淡出。原生文字透明、字形层升起淡入。已知差异：字符模糊/退场、粘贴错层、360px 视口断点和原生短信自动填充尚未完整对齐；像素、曲线、120Hz 与读屏验收未完成。",
        "Available since v0.2.0. Arrows navigate slots, Backspace on an empty slot clears the previous one, and Delete clears the current slot. The ring uses measured slot bounds, glides within the group, snaps on entry/resize, and fades in place on blur. Native text is transparent beneath animated glyphs. Known gaps: glyph blur/exit, staggered paste, the 360px viewport breakpoint, and native SMS autofill parity. Pixel, curve, 120Hz, and screen-reader acceptance remain pending.",
    )],
);
const EMPTY_DOC: ComponentDoc = doc(
    "empty-states",
    Bilingual::new("空状态区块 Empty states", "Empty states"),
    Bilingual::new(
        "搜索/离线/收件箱/未找到四场景，含本地加载和完成流程。",
        "Search/offline/inbox/not-found scenes with local loading and completion flows.",
    ),
    r#"EmptyStates::new("empty-scenes")
    .on_action(|scene, _, _| println!("{scene:?}"))"#,
    &[
        prop(
            "scene",
            "EmptyScene",
            "internal Search",
            "不设置时内置场景切换；设置时固定场景。",
            "Omit for internal scene selection; set to fix the scene.",
        ),
        prop(
            "loading",
            "bool",
            "false",
            "外部加载时禁用主操作。",
            "External loading disables the primary action.",
        ),
        prop(
            "on_action",
            "Fn(EmptyScene, Window, App)",
            "None",
            "本地可见动作，不访问服务端。",
            "Visible local action without server access.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。分段标签已改为上游短文案；宽容器等宽、窄容器文字不换行并横向滚动，唯一高亮按实测标签边界共享布局滑行；左右键循环、Home/End 同步选中和焦点。文案改为纵向升入，但模糊、旧文退场、文案高度弹簧与逐项延时尚未对齐；插画已移植上游四场景×三状态的十图元等点数几何，NotFound 为抽象折叠地图图标，不使用档案卡片替代。未完成原生像素、动画曲线、120Hz 与读屏验收。",
        "Available since v0.2.0. Tabs use upstream's short labels, equal columns when space permits, and non-wrapping horizontal overflow. One measured shared-layout highlight glides between tabs; arrows wrap and Home/End synchronize selection and focus. Copy now enters vertically, but blur, outgoing copy, height springs and stagger are not aligned. Artwork ports upstream's ten equal-count primitives across four scenes and three phases; NotFound uses an abstract folded-map icon, not an archive-card substitute. Native pixel, curve, 120 Hz and screen-reader acceptance is incomplete.",
    )],
);
const PAGE_DOC: ComponentDoc = doc(
    "page-header",
    Bilingual::new("页面头部 Page header", "Page header"),
    Bilingual::new(
        "项目头部、成员与里程碑、四页签计数、进度、归档与问题完成，滚动收紧和窄屏操作收纳。",
        "Project header with members and milestones, tab counts, progress, archive and issue completion, scroll condensation, and narrow action folding.",
    ),
    r#"PageHeader::new("project")
    .title("Checkout redesign")
    .issues([PageIssue::new("CHK-138", "Fix small-screen layout")])
    .on_notice(|message, _, _| println!("{message}"))"#,
    &[
        prop(
            "title / description",
            "SharedString",
            "sample copy",
            "项目名称与说明。",
            "Project name and description.",
        ),
        prop(
            "issues",
            "Vec<PageIssue>",
            "[]",
            "初始问题列表；完成后更新进度。",
            "Initial issues; completion updates progress.",
        ),
        prop(
            "updates / files",
            "Vec<PageUpdate> / Vec<PageFile>",
            "[]",
            "更新为初值；文件、作者、状态和日期由调用方提供。",
            "Initial updates; files, authors, status, and dates come from the caller.",
        ),
        prop(
            "milestones / activity / members",
            "Vec<PageMilestone/PageActivity/PagePerson>",
            "sample data",
            "概览里程碑、近期活动和成员头像组。",
            "Overview milestones, recent activity, and the member avatar group.",
        ),
        prop(
            "project_url",
            "SharedString",
            "None",
            "提供后可在菜单复制链接；不自动访问。",
            "Enables copy-link; never opens or visits automatically.",
        ),
        prop(
            "section / archived",
            "PageSection / bool",
            "Overview / false",
            "首次挂载的页签和归档状态。",
            "Initial section and archive state.",
        ),
        prop(
            "on_notice",
            "Fn(SharedString, Window, App)",
            "None",
            "报告本地状态操作。",
            "Report local state actions.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。本地关注、新建问题、分享（Sharing… 700ms → Shared 1.8s）、复制链接、概览里程碑与活动、页签计数、窄屏把次要操作收进菜单、按页签方向滑入面板；归档时禁用创建。问题完成后行高收起、380ms 后移出并可恢复样例；示例人员头像为 Gallery 内嵌 SVG，调用方可用自己的图片路径。",
        "Available since v0.2.0. Local follow, issue creation, sharing (Sharing… for 700 ms, then Shared for 1.8 s), copy-link, overview milestones/activity, tab counts, narrow action folding, and directional panel slide; archive disables creation. Completed issues collapse, leave after 380 ms, and can be restored; sample portraits are SVGs embedded in the Gallery, while callers can pass their own image paths.",
    )],
);
const COMPARISON_DOC: ComponentDoc = doc(
    "comparison-table",
    Bilingual::new("对比表 Comparison table", "Comparison table"),
    Bilingual::new(
        "列/分节/值对比、只看差异、窄布局竞品选择和行动按钮。",
        "Columns, sections, comparison values, differences-only filtering, narrow competitor selection, and CTA.",
    ),
    r#"ComparisonTable::new("compare")
    .columns(columns).sections(sections)
    .default_differences_only(false).max_height(360.0)
    .cta("Start trial", Some("Started".into()), |_, _| {})"#,
    &[
        prop(
            "title / description",
            "SharedString",
            "sample copy",
            "表格介绍。",
            "Table introduction.",
        ),
        prop(
            "columns / sections",
            "Vec<ComparisonColumn/Section>",
            "[]",
            "行值按列顺序；缺失值视为不支持；ComparisonValue::partial(note) 附加注释。",
            "Row values follow column order; missing means not included; ComparisonValue::partial(note) adds a note.",
        ),
        prop(
            "differences_only / default_differences_only",
            "bool",
            "uncontrolled / false",
            "受控或默认筛选。",
            "Controlled or initial differences filter.",
        ),
        prop(
            "on_differences_change",
            "Fn(bool, Window, App)",
            "None",
            "报告筛选变化。",
            "Report differences filtering changes.",
        ),
        prop(
            "compare_with / on_compare_change",
            "SharedString / callback",
            "first competitor",
            "窄布局显示自身与所选竞品。",
            "Narrow mode shows own column and the selected competitor.",
        ),
        prop(
            "stack_below / max_height / sticky_top",
            "f32 pixels",
            "640 / None / 0",
            "容器宽度阈值、滚动体上限、固定表头留白。",
            "Container breakpoint, scroll-body height cap, fixed-header top space.",
        ),
        prop(
            "cta",
            "label, done_label, callback",
            "None",
            "回调式行动按钮，可在回调中打开 URL。",
            "Callback CTA; the owner can open a URL.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。图例与行动按钮作为表尾行显示在自己的列下方；勾选、半填充与短横线用矢量按弹簧描入，部分支持可带注释。Rust 使用按列顺序的 Vec 值而非 keyed record，单元格缩放动画尚未实现。",
        "Available since v0.2.0. The legend and CTA sit in a footer row under your column; check, half-fill, and minus marks draw in on a spring, and partial values can carry a note. Rust uses ordered Vec values instead of keyed records; the cell scale animation is not implemented.",
    )],
);
const CHANGELOG_DOC: ComponentDoc = doc(
    "changelog-feed",
    Bilingual::new("更新日志 Changelog feed", "Changelog feed"),
    Bilingual::new(
        "月份分组、带计数的类型筛选、订阅三态、默认展开与可反向折叠的详情。",
        "Month grouping, counted kind filters, a three-state subscribe control, default-open entries, and reversible detail collapse.",
    ),
    r#"ChangelogFeed::new("releases")
    .entries([ChangelogEntry::new("p7", "2026-11", "Desktop blocks")
        .summary("New workspace components").detail("Seven block previews")])
    .end_note("You are up to date")"#,
    &[
        prop(
            "title / subtitle / end_note",
            "SharedString",
            "Changelog / None / None",
            "标题、副标题与结尾说明。",
            "Title, subtitle, and closing note.",
        ),
        prop(
            "entries",
            "Vec<ChangelogEntry>",
            "[]",
            "按输入顺序；每项具有月份、日期、版本、类型和详情。",
            "Input order; records include month, date, version, kind, and details.",
        ),
        prop(
            "default_open",
            "Vec<SharedString>",
            "first entry",
            "首次挂载展开项，空数组可全部关闭。",
            "Initially open ids; an empty array closes all.",
        ),
        prop(
            "on_filter",
            "Fn(Option<ChangelogKind>, Window, App)",
            "None",
            "报告单次类型开/关；多个类型可同时启用。",
            "Report a kind toggle; multiple kinds can be active.",
        ),
        prop(
            "on_subscribe",
            "Fn(&SharedString, Window, App)",
            "None",
            "仅在邮箱校验通过后回调；不发起网络请求。",
            "Called only after email validation; never sends a request.",
        ),
    ],
    &[Bilingual::new(
        "从 v0.2.0 提供。条目支持 Photo / Code 附件（图片路径由调用方提供）；行按上游 104px meta 列栅格布局且整行可点击展开，月份 pill 随选中项共享布局滑行，滚动列表时按分组顶边同步高亮，滚到最底部时强制高亮最后一个月。订阅为黑底 pill 三态 morph（Subscribe→输入框→Subscribed+Undo），仅回调校验后的邮箱，无持久化。",
        "Available since v0.2.0. Entries support Photo and Code media (image paths come from the caller). Rows follow the upstream 104px meta-column grid and the whole row toggles expansion; the month pill glides via shared layout, scrolling syncs the highlighted month from each group's top edge, and reaching the very bottom forces the last month. Subscribe is a dark pill morphing through three states (Subscribe, input, Subscribed+Undo) and only reports a validated email.",
    )],
);

/// 人员头像由 `apps/arc-gallery/assets/people/` 内嵌，路径与 `img` 资源通道一致。
fn page_person(name: &str, asset: &str) -> PagePerson {
    PagePerson::new(name).photo(format!("people/{asset}.svg"))
}

#[derive(Clone, Copy)]
pub enum P7Block {
    Notification,
    Upload,
    Otp,
    Empty,
    Page,
    Comparison,
    Changelog,
}
impl P7Block {
    pub const ALL: [Self; 7] = [
        Self::Notification,
        Self::Upload,
        Self::Otp,
        Self::Empty,
        Self::Page,
        Self::Comparison,
        Self::Changelog,
    ];
}
pub struct P7BlockStory {
    block: P7Block,
    notice: SharedString,
    otp: SharedString,
    error: bool,
    disabled: bool,
    text_mode: bool,
    upload_fail: bool,
}
impl P7BlockStory {
    pub fn new(block: P7Block) -> Self {
        Self {
            block,
            notice: "".into(),
            otp: "".into(),
            error: false,
            disabled: false,
            text_mode: false,
            upload_fail: false,
        }
    }
}
impl Render for P7BlockStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = cx.arc_locale();
        let weak = cx.entity().downgrade();
        let mut preview = div().w_full().flex().flex_col().gap(Spacing::S4);
        let doc = match self.block {
            P7Block::Notification => {
                let read = weak.clone();
                let dismiss = weak;
                preview = preview.items_center().child(
                    NotificationCenter::new("story-notifications")
                        .label(locale.text("通知", "Notifications"))
                        .notifications([
                            NotificationItem::new(
                                "build",
                                locale.text("构建完成", "Build complete"),
                                "now",
                            )
                            .description(locale.text(
                                "所有测试已通过，可以查看结果。",
                                "All checks passed. Review the results.",
                            ))
                            .tone(NotificationTone::Success),
                            NotificationItem::new(
                                "review",
                                locale.text("收到评审", "Review received"),
                                "5m",
                            )
                            .description(locale.text(
                                "请查看最新的键盘交互评审意见。",
                                "Please review the keyboard behavior.",
                            ))
                            .actor("Emma Collins", "people/emma-collins.svg"),
                            NotificationItem::new(
                                "limit",
                                locale.text("用量提醒", "Usage warning"),
                                "1h",
                            )
                            .tone(NotificationTone::Warning)
                            .read(true),
                        ])
                        .on_read_change(move |item, value, _, cx| {
                            let _ = read.update(cx, |s, cx| {
                                s.notice = format!("{} read={value}", item.id).into();
                                cx.notify();
                            });
                        })
                        .on_dismiss(move |item, _, cx| {
                            let _ = dismiss.update(cx, |s, cx| {
                                s.notice = format!("Dismissed {}", item.id).into();
                                cx.notify();
                            });
                        }),
                );
                &NOTIFICATION_DOC
            }
            P7Block::Upload => {
                preview = preview.child(
                    Button::new("upload-fail-mode")
                        .label(locale.text("切换模拟失败", "Toggle simulated failure"))
                        .selected(self.upload_fail)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.upload_fail = !s.upload_fail;
                            cx.notify();
                        })),
                );
                let fail = self.upload_fail;
                preview = preview.child(FileUpload::new("story-upload").accept("image/*,.pdf,.txt,.md").max_size(10 * 1024 * 1024)
                    .label(locale.text("选择文件", "Choose files")).description(locale.text("拖入图片、PDF 或文本（最大 10 MB）。仅本地模拟，不发送文件。", "Drop images, PDFs, or text (up to 10 MB). Local simulation only; no files are sent."))
                    .on_upload(move |request, w, cx| {
                        w.spawn(cx, async move |cx| {
                            for progress in [20.0, 45.0, 70.0, 100.0] {
                                cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
                                if request.is_cancelled() { return; }
                                if cx.update(|w, cx| request.report_progress(progress, w, cx)).is_err() { return; }
                            }
                            let _ = cx.update(|w, cx| request.finish(if fail { Err("Simulated failure; turn failure off and retry.".into()) } else { Ok(()) }, w, cx));
                        }).detach();
                    }));
                &UPLOAD_DOC
            }
            P7Block::Otp => {
                preview = preview.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(Spacing::S2)
                        .child(
                            Button::new("otp-error")
                                .label("Error")
                                .selected(self.error)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.error = !s.error;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("otp-disabled")
                                .label("Disabled")
                                .selected(self.disabled)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.disabled = !s.disabled;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("otp-text")
                                .label("Text mode")
                                .selected(self.text_mode)
                                .on_click(cx.listener(|s, _, _, cx| {
                                    s.text_mode = !s.text_mode;
                                    s.otp = "".into();
                                    cx.notify();
                                })),
                        ),
                );
                let mut otp =
                    OtpInput::new("story-otp", locale.text("验证码", "Verification code"))
                        .value(self.otp.clone())
                        .disabled(self.disabled)
                        .input_mode(if self.text_mode {
                            OtpInputMode::Text
                        } else {
                            OtpInputMode::Numeric
                        })
                        .description(locale.text(
                            "支持粘贴，左右键移动，空槽退格返回，Delete 清当前槽。",
                            "Paste a code, use arrows to move, Backspace to go back, and Delete to clear the current slot.",
                        ))
                        .on_change(move |value, _, cx| {
                            let _ = weak.update(cx, |s, cx| {
                                s.otp = value.clone();
                                cx.notify();
                            });
                        });
                if self.error {
                    otp = otp
                        .error(locale.text("验证码不正确，请重试。", "Incorrect code. Try again."));
                }
                preview = preview.child(otp).child(format!("Value: {}", self.otp));
                &OTP_DOC
            }
            P7Block::Empty => {
                preview = preview.child(EmptyStates::new("story-empty-scenes"));
                &EMPTY_DOC
            }
            P7Block::Page => {
                preview = preview.child(
                    PageHeader::new("story-project")
                        .title(locale.text("结算流程重设计", "Checkout redesign"))
                        .description(locale.text(
                            "页面头部、项目状态与问题进度。",
                            "Project header, state, and issue progress.",
                        ))
                        .members([
                            page_person("Emma Collins", "emma-collins"),
                            page_person("Marcus Johnson", "marcus-johnson"),
                            page_person("Ava Mitchell", "ava-mitchell"),
                            page_person("Sofia Ramirez", "sofia-ramirez"),
                            page_person("Jasmine Brooks", "jasmine-brooks"),
                        ])
                        .issues([
                            PageIssue::new("CHK-138", "Fix the small-screen layout")
                                .label("Bug")
                                .owner_with(page_person("Sofia Ramirez", "sofia-ramirez")),
                            PageIssue::new("CHK-136", "Add an edit link")
                                .label("Design")
                                .owner_with(page_person("Emma Collins", "emma-collins")),
                            PageIssue::new("CHK-135", "Preserve keyboard focus")
                                .label("Bug")
                                .owner_with(page_person("Marcus Johnson", "marcus-johnson")),
                        ])
                        .updates([PageUpdate::new(
                            "kickoff",
                            page_person("Emma Collins", "emma-collins"),
                            "Nov 29",
                            locale.text(
                                "评审流程已就绪，下一步验证窄屏。",
                                "Review flow is ready; narrow-layout validation is next.",
                            ),
                        )
                        .status("On track", BadgeTone::Success)])
                        .files([PageFile::new(
                            "flows",
                            "Checkout flows v3",
                            "Design file",
                            "18.4 MB",
                        )
                        .owner_with(page_person("Emma Collins", "emma-collins"))
                        .date("Nov 20")])
                        .project_url("https://northline.example/projects/checkout-redesign")
                        .on_notice(move |message, _, cx| {
                            let _ = weak.update(cx, |s, cx| {
                                s.notice = message;
                                cx.notify();
                            });
                        }),
                );
                &PAGE_DOC
            }
            P7Block::Comparison => {
                preview = preview.child(
                    ComparisonTable::new("story-comparison")
                        .columns(
                            [
                                ("arc", "Arc", true),
                                ("basic", "Basic", false),
                                ("team", "Team", false),
                            ]
                            .map(|(id, name, highlight)| {
                                ComparisonColumn {
                                    id: id.into(),
                                    name: name.into(),
                                    caption: None,
                                    highlight,
                                }
                            }),
                        )
                        .sections([ComparisonSection {
                            id: "workspace".into(),
                            title: locale.text("工作区", "Workspace").into(),
                            rows: vec![
                                ComparisonRow {
                                    id: "themes".into(),
                                    feature: "Themes".into(),
                                    hint: None,
                                    values: vec![true.into(), true.into(), true.into()],
                                },
                                ComparisonRow {
                                    id: "motion".into(),
                                    feature: "Motion".into(),
                                    hint: None,
                                    values: vec![
                                        true.into(),
                                        false.into(),
                                        ComparisonValue::Partial,
                                    ],
                                },
                                ComparisonRow {
                                    id: "export".into(),
                                    feature: "Export".into(),
                                    hint: None,
                                    values: vec![
                                        ComparisonValue::Text("Unlimited".into()),
                                        ComparisonValue::Text("10".into()),
                                        ComparisonValue::Text("100".into()),
                                    ],
                                },
                            ],
                        }])
                        .max_height(360.0)
                        .cta("Start trial", Some("Trial started".into()), |_, _| {}),
                );
                &COMPARISON_DOC
            }
            P7Block::Changelog => {
                let first = ChangelogEntry::new("webhooks", "2026-09", "Order webhooks")
                    .date(locale.text("2 个月前", "2 months ago"))
                    .version("4.11.0")
                    .summary("Receive a signed request when an order is paid, refunded, or shipped.")
                    .detail("Every request carries a timestamped signature.")
                    .detail("Failed deliveries retry with backoff for 72 hours.")
                    .media(ChangelogMedia::Code {
                        file: "webhooks.ts".into(),
                        code: "import { verifyWebhook } from \"@halden/node\";\n\nconst event = verifyWebhook(body, headers, secret);\n\nif (event.type === \"order.paid\") {\n  await fulfil(event.data.order);\n}".into(),
                    });
                preview = preview.child(
                    ChangelogFeed::new("story-changelog")
                        .title(locale.text("更新日志", "Changelog"))
                        .subtitle("New things, refinements, and fixes from the Halden team.")
                        .entries([
                            first,
                            ChangelogEntry::new("resumable", "2026-09", "Uploads resume after a dropped connection")
                                .date(locale.text("2 个月前", "2 months ago"))
                                .version("4.12.0")
                                .summary("Large uploads continue from the last finished chunk instead of starting over.")
                                .kind(ChangelogKind::Improved)
                                .detail("Files upload in 8 MB chunks, each retried up to five times.")
                                .detail("The upload queue survives a page reload."),
                            ChangelogEntry::new("currency", "2026-09", "Discount codes stay applied after a currency switch")
                                .date(locale.text("2 个月前", "2 months ago"))
                                .version("4.11.2")
                                .summary("Switching from EUR to CHF at checkout no longer clears an applied code.")
                                .kind(ChangelogKind::Fixed)
                                .detail("Totals are now recalculated on the server after every switch."),
                            ChangelogEntry::new("shortcuts", "2026-08", "Keyboard shortcuts in the editor")
                                .date(locale.text("3 个月前", "3 months ago"))
                                .version("4.9.0")
                                .summary("Move, duplicate, and publish blocks without reaching for the mouse.")
                                .kind(ChangelogKind::Improved)
                                .detail("Press ⌘K to open the command menu from anywhere."),
                        ])
                        .end_note(locale.text("以上为本地演示数据。", "Local demonstration data."))
                        .on_subscribe(move |email, _, cx| {
                            let _ = weak.update(cx, |s, cx| {
                                s.notice = format!("Subscribed {email} (local only)").into();
                                cx.notify();
                            });
                        }),
                );
                &CHANGELOG_DOC
            }
        };
        preview = preview.child(
            div()
                .text_color(cx.arc_theme().colors.text_secondary)
                .child(self.notice.clone()),
        );
        ComponentDocPage::new(doc, preview).into_any_element()
    }
}
