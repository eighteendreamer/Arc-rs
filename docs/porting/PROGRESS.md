# Arc-rs 移植进度清单

> 以 `arc-rust-plan.md` 阶段顺序（P0 → P1 → P2 → …）为准；默认不做 P8 与 Pro。

## P0 基建

- [x] 工程骨架（workspace `Cargo.toml`、`rustfmt.toml`、`LICENSE`、`THIRD_PARTY_NOTICES.md`、`docs/porting/P0-DECISIONS.md`）
- [x] `arc-tokens`（`foundation.css` + `motion-tokens.ts` + 亮暗/8 强调色 + GPUI Kit `motion_tokens` 同步 + 单测）
- [x] `arc-motion`（12 项能力 + 慢放时钟 + 曲线追踪 + 单测）
- [x] `arc-gallery`（左侧清单 + 右侧预览 + 参数面板 + 亮暗/强调色/减弱动画/0.25x 慢放开关）
- [x] `tools/arc-ref`（Playwright 录屏/曲线提取脚本 + 像素/曲线比对脚本）
- [x] P0 出口条件验证（Transform/Blur 结论、P1 样板依赖能力单测、gallery 与比对工具就绪）

## P1 样板组件（4 个）

- [x] `switch` — Switch (`crates/arc-ui/src/inputs/switch.rs`)
- [x] `tabs` — Tabs (`crates/arc-ui/src/disclosure/tabs.rs`)
- [x] `elastic-slider` — Elastic slider (`crates/arc-ui/src/inputs/elastic_slider.rs`)
- [x] `toast-stack` — Toast stack (`crates/arc-ui/src/feedback/toast_stack.rs`)
- [x] P1 样板组件模板归档（`docs/porting/COMPONENT-TEMPLATE.md`）

## P2 基础动作与轻量输入（已完成：34 / 34）

- [x] `button` — Button (`crates/arc-ui/src/actions/button.rs`)
- [x] `action-button` — Action button (`crates/arc-ui/src/actions/action_button.rs`)
- [x] `copy-button` — Copy button (`crates/arc-ui/src/actions/copy_button.rs`)
- [x] `split-button` — Split button (`crates/arc-ui/src/actions/split_button.rs`)
- [x] `button-group` — Button group (`crates/arc-ui/src/actions/button_group.rs`)
- [x] `icon-morph` — Icon morph (`crates/arc-ui/src/actions/icon_morph.rs`)
- [x] `action-swap` — Action swap (`crates/arc-ui/src/actions/action_swap.rs`)
- [x] `theme-switch` — Theme switcher (`crates/arc-ui/src/actions/theme_switch.rs`, `ThemeSwitchVariant::Reveal`)
- [x] `theme-switch-eclipse` — Eclipse (`crates/arc-ui/src/actions/theme_switch.rs`, `ThemeSwitchVariant::Eclipse`)
- [x] `theme-switch-split` — Split (`crates/arc-ui/src/actions/theme_switch.rs`, `ThemeSwitchVariant::Split`)
- [x] `theme-switch-rise` — Rise (`crates/arc-ui/src/actions/theme_switch.rs`, `ThemeSwitchVariant::Rise`)
- [x] `checkbox` — Checkbox (`crates/arc-ui/src/inputs/checkbox.rs`)
- [x] `radio-group` — Radio group (`crates/arc-ui/src/inputs/radio_group.rs`)
- [x] `radio-cards` — Radio cards (`crates/arc-ui/src/inputs/radio_cards.rs`)
- [x] `input` — Input (`crates/arc-ui/src/inputs/input.rs`)
- [x] `textarea` — Textarea (`crates/arc-ui/src/inputs/textarea.rs`)
- [x] `password-field` — Password field (`crates/arc-ui/src/inputs/password_field.rs`)
- [x] `search-field` — Search field (`crates/arc-ui/src/inputs/search_field.rs`)
- [x] `segmented-control` — Segmented control (`crates/arc-ui/src/inputs/segmented_control.rs`)
- [x] `toggle-group` — Toggle group (`crates/arc-ui/src/inputs/toggle_group.rs`)
- [x] `badge` — Badge (`crates/arc-ui/src/feedback/badge.rs`)
- [x] `avatar` — Avatar (`crates/arc-ui/src/data/avatar.rs`)
- [x] `avatar-group` — Avatar group (`crates/arc-ui/src/data/avatar_group.rs`)
- [x] `progress` — Progress (`crates/arc-ui/src/feedback/progress.rs`)
- [x] `skeleton` — Skeleton (`crates/arc-ui/src/feedback/skeleton.rs`)
- [x] `alert` — Alert (`crates/arc-ui/src/feedback/alert.rs`)
- [x] `breadcrumb` — Breadcrumb (`crates/arc-ui/src/disclosure/breadcrumb.rs`)
- [x] `pagination` — Pagination (`crates/arc-ui/src/disclosure/pagination.rs`)
- [x] `animated-counter` — Animated counter (`crates/arc-ui/src/text/animated_counter.rs`)
- [x] `slot-text` — Slot text (`crates/arc-ui/src/text/slot_text.rs`)
- [x] `text-reveal` — Text reveal (`crates/arc-ui/src/text/text_reveal.rs`)
- [x] `text-shimmer` — Text shimmer (`crates/arc-ui/src/text/text_shimmer.rs`)
- [x] `text-morph` — Text morph (`crates/arc-ui/src/text/text_morph.rs`)
- [x] `in-view-title` — In-view title (`crates/arc-ui/src/text/in_view_title.rs`)
- [x] P2 全部 34 个组件完成（`text/` 目录新增 6 个文本动效组件）

## P3 浮层与展开（已完成：17 / 17）

- [x] `tooltip` — Tooltip (`crates/arc-ui/src/overlay/tooltip.rs`)
- [x] `popover` — Popover (`crates/arc-ui/src/overlay/popover.rs`)
- [x] `hover-card` — Hover card (`crates/arc-ui/src/overlay/hover_card.rs`)
- [x] `dropdown-menu` — Dropdown menu (`crates/arc-ui/src/overlay/dropdown_menu.rs`)
- [x] `context-menu` — Context menu (`crates/arc-ui/src/overlay/context_menu.rs`)
- [x] `user-menu` — User menu (`crates/arc-ui/src/overlay/user_menu.rs`)
- [x] `dialog` — Dialog (`crates/arc-ui/src/overlay/dialog.rs`)
- [x] `drawer` — Drawer (`crates/arc-ui/src/overlay/drawer.rs`)
- [x] `bottom-sheet` — Bottom sheet (`crates/arc-ui/src/overlay/bottom_sheet.rs`)
- [x] `accordion` — Accordion (`crates/arc-ui/src/disclosure/accordion.rs`)
- [x] `expandable-card` — Expandable card (`crates/arc-ui/src/disclosure/expandable_card.rs`)
- [x] `expandable-text` — Expandable text (`crates/arc-ui/src/disclosure/expandable_text.rs`)
- [x] `scroll-area` — Scroll area (`crates/arc-ui/src/disclosure/scroll_area.rs`)
- [x] `resizable-panels` — Resizable panels (`crates/arc-ui/src/disclosure/resizable_panels.rs`)
- [x] `floating-button-group` — Floating button group (`crates/arc-ui/src/actions/floating_button_group.rs`)
- [x] `expanding-button-group` — Expanding button group (`crates/arc-ui/src/actions/expanding_button_group.rs`)
- [x] `toast` — Toast (`crates/arc-ui/src/feedback/toast.rs`)
- [x] P3 全部 17 个浮层与展开组件完成

### P3 基建

- [x] `ArcOverlay`：窗口级浮层层，作为 `gpui_kit::base::Root` 插件注册（`arc_ui::install_overlay_layer(cx)`），所有浮层共用，避免每个组件各造一套 portal。

## P4 复杂输入（已完成：28 / 28）

- [x] `select` — Select (`crates/arc-ui/src/inputs/select.rs`)
- [x] `combobox` — Combobox (`crates/arc-ui/src/inputs/combobox.rs`)
- [x] `multi-select` — Multi-select (`crates/arc-ui/src/inputs/multi_select.rs`)
- [x] `morph-select` — Morph select (`crates/arc-ui/src/inputs/morph_select.rs`)
- [x] `tag-input` — Tag input (`crates/arc-ui/src/inputs/tag_input.rs`)
- [x] `chip-group` — Chip group (`crates/arc-ui/src/inputs/chip_group.rs`)
- [x] `number-field` — Number field (`crates/arc-ui/src/inputs/number_field.rs`)
- [x] `scrub-input` — Scrub input (`crates/arc-ui/src/inputs/scrub_input.rs`)
- [x] `money-input` — Money input (`crates/arc-ui/src/inputs/money_input.rs`)
- [x] `phone-input` — Phone input (`crates/arc-ui/src/inputs/phone_input.rs`)
- [x] `slider` — Slider (`crates/arc-ui/src/inputs/slider.rs`)
- [x] `range-histogram-slider` — Range histogram slider (`crates/arc-ui/src/inputs/range_histogram_slider.rs`)
- [x] `ruler-slider` — Ruler slider (`crates/arc-ui/src/inputs/ruler_slider.rs`)
- [x] `rating` — Rating (`crates/arc-ui/src/inputs/rating.rs`)
- [x] `calendar` — Calendar (`crates/arc-ui/src/inputs/calendar.rs`)
- [x] `date-picker` — Date picker (`crates/arc-ui/src/inputs/date_picker.rs`)
- [x] `date-range-picker` — Date range picker (`crates/arc-ui/src/inputs/date_range_picker.rs`)
- [x] `time-picker` — Time picker (`crates/arc-ui/src/inputs/time_picker.rs`)
- [x] `color-picker` — Color picker (`crates/arc-ui/src/inputs/color_picker.rs`)
- [x] `inline-edit` — Inline edit (`crates/arc-ui/src/inputs/inline_edit.rs`)
- [x] `expanding-search` — Expanding search (`crates/arc-ui/src/inputs/expanding_search.rs`)
- [x] `password-strength` — Password strength (`crates/arc-ui/src/inputs/password_strength.rs`)
- [x] `mention-input` — Mention input (`crates/arc-ui/src/inputs/mention_input.rs`)
- [x] `shortcut-recorder` — Shortcut recorder (`crates/arc-ui/src/actions/shortcut_recorder.rs`)
- [x] `file-dropzone` — File dropzone (`crates/arc-ui/src/inputs/file_dropzone.rs`)
- [x] `signature-pad` — Signature pad (`crates/arc-ui/src/inputs/signature_pad.rs`)
- [x] `billing-toggle` — Billing toggle (`crates/arc-ui/src/inputs/billing_toggle.rs`)
- [x] `rich-text-editor` — Rich text editor (`crates/arc-ui/src/inputs/rich_text_editor.rs`)
- [x] P4 全部 28 个复杂输入组件完成

## P5 手势与反馈（已完成：10 / 10）

- [x] `hold-to-confirm` — Hold to confirm (`crates/arc-ui/src/actions/hold_to_confirm.rs`)
- [x] `swipe-actions` — Swipe actions (`crates/arc-ui/src/actions/swipe_actions.rs`)
- [x] `reactions` — Reactions (`crates/arc-ui/src/actions/reactions.rs`)
- [x] `confirm-morph` — Confirm morph (`crates/arc-ui/src/actions/confirm_morph.rs`)
- [x] `stepper` — Stepper (`crates/arc-ui/src/feedback/stepper.rs`)
- [x] `countdown` — Countdown (`crates/arc-ui/src/feedback/countdown.rs`)
- [x] `usage-meter` — Usage meter (`crates/arc-ui/src/feedback/usage_meter.rs`)
- [x] `onboarding-checklist` — Onboarding checklist (`crates/arc-ui/src/feedback/onboarding_checklist.rs`)
- [x] `announcement-bar` — Announcement bar (`crates/arc-ui/src/feedback/announcement_bar.rs`)
- [x] `cookie-consent` — Cookie consent (`crates/arc-ui/src/feedback/cookie_consent.rs`)
- [x] P5 全部 10 个手势与反馈组件完成

## P6 数据展示与图表（已完成：28 / 28）

- [x] `card` — Card (`crates/arc-ui/src/data/card.rs`)
- [x] `metric-card` — Metric card (`crates/arc-ui/src/data/metric_card.rs`)
- [x] `empty-state` — Empty state (`crates/arc-ui/src/data/empty_state.rs`)
- [x] `tree-view` — Tree view (`crates/arc-ui/src/data/tree_view.rs`)
- [x] `tree-table` — Tree table (`crates/arc-ui/src/data/tree_table.rs`)
- [x] `sortable-data-table` — Sortable data table (`crates/arc-ui/src/data/sortable_data_table.rs`)
- [x] `filter-toolbar` — Filter toolbar (`crates/arc-ui/src/data/filter_toolbar.rs`)
- [x] `reorderable-list` — Reorderable list (`crates/arc-ui/src/data/reorderable_list.rs`)
- [x] `timeline` — Timeline (`crates/arc-ui/src/data/timeline.rs`)
- [x] `code-block` — Code block (`crates/arc-ui/src/data/code_block.rs`)
- [x] `json-viewer` — JSON viewer (`crates/arc-ui/src/data/json_viewer.rs`)
- [x] `image-compare` — Image compare (`crates/arc-ui/src/data/image_compare.rs`)
- [x] `carousel` — Carousel (`crates/arc-ui/src/data/carousel.rs`)
- [x] `card-stack` — Card stack (`crates/arc-ui/src/data/card_stack.rs`)
- [x] `chat-thread` — Chat thread (`crates/arc-ui/src/data/chat_thread.rs`)
- [x] `comment-thread` — Comment thread (`crates/arc-ui/src/data/comment_thread.rs`)
- [x] `sparkline` — Sparkline (`crates/arc-ui/src/chart/sparkline.rs`)
- [x] `gauge` — Gauge (`crates/arc-ui/src/chart/gauge.rs`)
- [x] `bar-chart` — Bar chart (`crates/arc-ui/src/chart/bar_chart.rs`)
- [x] `line-chart` — Line chart (`crates/arc-ui/src/chart/line_chart.rs`)
- [x] `donut-chart` — Donut chart (`crates/arc-ui/src/chart/donut_chart.rs`)
- [x] `streamgraph` — Streamgraph (`crates/arc-ui/src/chart/streamgraph.rs`)
- [x] `brush-chart` — Brush chart (`crates/arc-ui/src/chart/brush_chart.rs`)
- [x] `ridgeline` — Ridgeline (`crates/arc-ui/src/chart/ridgeline.rs`)
- [x] `treemap` — Treemap (`crates/arc-ui/src/chart/treemap.rs`)
- [x] `waffle-chart` — Waffle chart (`crates/arc-ui/src/chart/waffle_chart.rs`)
- [x] `slope-chart` — Slope chart (`crates/arc-ui/src/chart/slope_chart.rs`)
- [x] `activity-heatmap` — Activity heatmap (`crates/arc-ui/src/chart/activity_heatmap.rs`)
- [x] P6 全部 28 个数据展示与图表组件完成

## P7–P8（按序推进）
- P7 桌面端区块（8 个）：全部已有 Rust 实现与 Gallery 入口，当前为功能回归/对齐中；下列未勾选项均未满足完整 DoD，不等于已完成上游复刻。
  - [ ] `command-palette` — Command palette：Rust 组件、tokens、公共导出与双语 Gallery Story 已接线；多词排序、Unicode 高亮、分组视觉顺序、Home/End、选择/清空/关闭已有自动化回归。
  - 已补充：结果/空状态 wait 退场保留、反向查询连续反转、过滤行绝对位置淡出（popLayout，不占新布局且禁用旧命令）、激活背景保留淡出；15 项算法/UI 回归通过。
  - 未完成：完整分组退场、行退场视觉细节对齐与面板 scale；亮暗/窄宽像素差异 <2%、动画曲线误差 <5%、真机 120Hz、真实桌面读屏验收。自动化测试通过不等于完整 DoD 通过。
  - 尚未发布；Gallery 安装说明使用当前仓库 `arc-ui` path 依赖，不复用已发布 v0.1.0 的安装承诺。
  - [ ] `notification-center` — 通知中心：全部/未读、摘要与正文、单项/批量已读、删除、清理、空状态（All clear / Nothing unread / View all updates）、页脚已读数与焦点交接（已读/删除后聚焦下一条或页签）。面板用 `deferred` 提升到独立绘制层（Portal 等价），`ArcPresence` 控制 130ms 淡出 + 5px 上移后再卸载，Escape/外部点击/关闭按钮统一走关闭回调；开启时焦点进入面板，关闭后回到触发器。待补：Radix 自动翻转定位（当前靠右对齐 + max_w 防护）。
  - [ ] `file-upload` — 文件上传：原生选择、ExternalPaths 拖入、类型/大小限制、进度、失败重试、移除/卸载取消与旧代次保护。无内建网络；MIME 仅按扩展名推断，不作为安全校验。
  - [ ] `otp-input` — 验证码：逐槽输入、真实剪贴板粘贴、左右导航、退格、受控值、错误与禁用；捕获输入 action 避免二次删除；新错误横向回弹 360ms（reduced motion 关闭）；整行共用一枚按宽换算、在槽间滑行的焦点环（canvas 绘制，不拦截点击）；数字由覆盖原生文本的字形层逐槽升起淡入（按字符 key 重新起跳，粘贴时每个新字都会动画）。待补：Delete 清除当前槽。
  - [ ] `empty-states` — 四场景、本地异步动作、加载/完成与切换取消；复用统一弹簧。插画为简化桌面适配，非上游逐点变形；NotFound 使用本地档案卡片。
  - [ ] `page-header` — 标题/状态、四页签计数、归档/恢复、问题完成与进度、带滞回的滚动收紧；概览里程碑与近期活动、成员头像组、问题标签/负责人、更新状态徽章、文件负责人/日期、本地关注/新建/复制链接、归档禁建、窄屏把 Follow/Share 收进溢出菜单（520/560 滞回）、按页签方向滑入面板、3.2s 带色调的本地提示；问题完成时行高随 380ms 退场收起并移出，空列表提供 Restore sample issues；分享有 Sending（700ms）→ Sent（1.8s）→ Idle 三态并禁用重复提交；人员照片（成员/问题负责人/更新作者/文件负责人）走调用方图片路径，Gallery 用 rust-embed 内嵌 5 张 SVG 示例。待补：Radix 自动翻转定位与更多真实业务数据。
  - [ ] `comparison-table` — 分节/列/三类值（含 `ComparisonValue::partial(note)` 注释）、受控/非受控差异筛选、窄宽竞品选择、固定表头、表尾图例与自有列下方的回调式 CTA；勾选/半填充/短横线以矢量按弹簧描入；缺失值按不支持归一。待补：单元格缩放动画与 keyed record 输入形式。
  - [ ] `changelog-feed` — 月份分组、带计数的多类型筛选与 Show all、类型徽章、默认展开、可反向折叠详情与项目符号详情；订阅三态（Idle/Editing/Done，邮箱校验、Undo、只在通过后回调）；详情支持 Photo / Code 附件（图片路径由调用方提供）。月份按钮滚动到对应分组（按 `on_prepaint` 记录的组偏移 + `ScrollHandle::set_offset`），列表滚动时按组顶边同步高亮。待补：底部到达时强制最后一个月（当前按 28px 线判定）。
  - 七项共用双语 Story/API/已知差异与 workspace path 安装说明：`apps/arc-gallery/src/stories/p7_blocks.rs`；源码为 `crates/arc-ui/src/blocks/`。
  - 2026-11-29 第四轮验证：`arc-ui` 319 项通过（七区块），`arc-tokens` / `arc-motion` / `arc-gpui` / `arc-gallery` 合计 42 项通过，0 失败；`cargo clippy -p arc-tokens -p arc-motion -p arc-ui -p arc-gpui -p arc-gallery --all-targets -- -D warnings` 通过。新增回归覆盖：页面窄屏折叠与溢出菜单、概览里程碑/活动、更新日志订阅校验/确认/撤销、比较表 partial 注释与表尾 CTA、通知读/删后焦点交接。
  - 全仓库 `cargo test/clippy --workspace` 当前被未跟踪的 `crates/arc-graph-core` 阻断（缺少 `arc-flow-core` 依赖、const 泛型与所有权编译错误），与本轮 P7 改动无关；未修改该进行中 crate，因此本轮只对 P7 相关 crate 做全量验证。
  - Gallery 中英双语与亮→暗→亮、区块 280/960 px 无窗口渲染通过；无窗口测试不验证绘制像素。P7 相关文件定向 rustfmt 与 `git diff --check` 通过；全仓库 fmt check 仍有其他既有文件格式差异，未批量改写。像素差异 <2%、曲线误差 <5%、真机 120Hz、真实读屏仍未验收；P7 不标记完成，不进入 P8。
- P8 官网营销类区块（14 个）：按方案默认不做

## arc-flow 节点 / 工作流编辑器（方案 `docs/flow/arc-flow-plan.md`，本地设计）

- [x] F0 API 核验（`docs/flow/F0-API-CHECK.md`；节点内焦点与 1,000 节点基准移至 F2）
- [x] F1 `arc-flow-core`（模型、类型化端口、可逆操作 + 原子批处理、撤销合并、连接校验、边几何、空间网格、JSON；25 项单测）
- [x] F2 `arc-flow` 画布（`core::Viewport` 视口数学 + 2 项单测；平移 / 滚轮与 Ctrl·⌘ 缩放 / 捏合 / 适配视图 / 键盘缩放；四层渲染；空间网格裁剪 + 按图修订号缓存边几何；`NodeRenderer` 按 kind 路由；4 项窗口测试；gallery `story-flow-canvas-page` 含 1,000 节点压力测试）
  - 未完成：1,000 节点帧率未在真机实测 → F8
- [x] F3 交互（点选 / Shift·⌘ 切换、Shift 框选、多节点拖拽 + 网格吸附、端口拖线 + 28 px 吸附 + 即时校验、拖动已占用输入端重新连接或断开、删除、复制 / 剪切 / 粘贴 / 复制副本、全选、方向键微移合并撤销、Esc 取消、撤销重做；节点内可聚焦控件（可聚焦 div 替身，非真实文本输入控件）保持焦点与按键已验证；`core::Clip` 剪贴板；9 项窗口测试）
  - 未完成：系统剪贴板（当前为画布内剪贴板）
- [x] F4 边（四种边形 / 标签 / 箭头 / 状态色已在 F1–F2 落地；本轮：边空间索引 + 折线距离命中（6 px 容差）、点选 / Shift 切换 / 全选含边、删除边、选中边两端把手、拖源端把手重新连接；2 项窗口测试）
  - 未完成：与 xyflow 的截图逐形对比（无显示器，未做）；悬停高亮；自定义边渲染器
- [ ] F5 外围（部分完成：不依赖浮层的部分已做）：对齐参考线（左 / 中 / 右、上 / 中 / 下，6 px 吸附，优先于网格；`core::align`）、小地图（`core::MinimapTransform`，点击 / 拖动移动视口，按下时冻结变换）、控件栏（arc-ui Button：放大、缩小、适配、锁定编辑）、锁定模式（只允许平移缩放）、右键回调 `on_context_menu(ContextTarget)`；gallery 连线被拒用 toast-stack 提示；core 3 项 + 窗口 4 项测试
  - 未完成：右键菜单本体（等 P3 `context-menu`）；控件栏 tooltip（等 P3 `tooltip`）
- [x] F6 Arc 动效（`arc-flow/src/motion.rs`，时长 / 缓动 / 弹簧全部取自 arc-tokens）：松手弹簧落位（拖拽跟手，`spring.responsive` 归零，落位中连线跟随）、节点进场 0.96→1 + 透明度与删除残影淡出、新连线按弧长绘入、吸附目标端口 `spring.snappy` 放大 + 光晕、非法目标抖动、运行中边虚线流动（`core::dash_polyline` 自行切段）、Running 节点边框呼吸、适配 / 缩放视口 `spring.smooth` 过渡（滚轮等输入打断）；reduced motion 下位移瞬时、只留 120 ms 透明度、虚线静止；core 2 项 + motion 5 项 + 窗口 4 项测试
  - 未完成：曲线与 Arc 网页版逐帧对比（DoD“误差 <5%”，无显示器）；120 fps 实测 → F8；自动布局交错移动 → F7；状态色渐变过渡
- [ ] F7 布局（待合入 `arc-flow-f7.patch`）
- [ ] F8 LOD / 性能（部分完成）：LOD 外壳 / 点（≥500 节点且缩放 ≤0.2，或节点屏幕高 <12 px 画外壳、<4 px 画点，批量 quad，外壳模式下边画直线、去箭头与标签）；拖拽降级（暂停边标签与节点阴影，`NodeRenderCtx::interacting`）；静态层缓存（图与视口不变时复用可见集合）；增量缓存（结构不变时只更新移动过的节点和相连的边，几何按输入复用）；可见边走空间索引；普通边合并为一条路径批量绘制；gallery 压力测试加 5,000 节点 / 8,000 边；无窗口帧耗时基准 `bench_frame_times`（`--release -- --ignored --nocapture`）
  - 基准（沙箱 release，仅 CPU 侧布局 + 场景构建，不含 GPU 光栅化）：1,000 节点 1:1 平移 1.5 ms、全景 8.2 ms；5,000 / 8,000 1:1 平移 1.7 ms、0.4 倍 10.8 ms、全景 LOD 18.4 ms（无边时 5.3 ms，边路径是主要开销）；拖动 200 个节点 10.5 ms
  - 未完成：真机帧率（M 系列 Mac / 中端 Windows）待实测；全景 LOD 下 8,000 边的路径开销仍超 60 fps 预算（下一步：边路径按视口平移缓存、或改 GPU 实例化线段）
- [x] F9 无障碍（`arc-flow/src/a11y.rs`）：画布 `Application` 角色，名称可配（`.aria_label`），描述含规模与键盘用法、`aria_keyshortcuts`；节点 `Group` 带标题、状态与上下游描述（中英双语，跟随 arc 语言）、选中状态、阅读顺序位置（拓扑序）；视口外被裁剪的节点以合成 `ListItem` 挂在画布下（仅在辅助技术连接时构建）；Tab / Shift+Tab 按阅读顺序切换、Alt+← / → 沿连线到上游 / 下游、Alt+↑ / ↓ 在同组相邻节点间切换，锁定模式下仍可用；当前节点为 active descendant、强制完整渲染、移出视口时画布跟随；a11y 2 项 + 窗口 3 项测试
  - 未验证：真实读屏（VoiceOver / NVDA / Orca）实测；合成节点在测试平台不构建（`is_a11y_active` 为假），未被自动化测试覆盖；连线本身没有独立的可聚焦节点（信息在两端节点的描述里）

## KnowledgeGraph 2D / 3D 知识图谱（方案 `docs/graph/knowledge-graph-plan.md`，本地设计）

- [x] G0 API 核验（`docs/graph/G0-API-CHECK.md`：三端后端确认；GPU 着色器探针核验不通 → 3D 限定 CPU 投影，原 G6 取消；2D quad/path 批量、arc-flow 可复用资产确认）
- [x] G0 数据模型设计（落为 `arc-graph-core` 模型 API：Node/Edge/NodeKind + 权重边界净化，颜色留在视图层）
- [x] G1 `arc-graph-core`（模型、邻接索引、JSON/CSV 导入、筛选搜索；18 项集成测试，含坏 JSON/CSV 不 panic、10 万节点不溢出、JSON 二次序列化逐字节一致；clippy -D warnings 通过。复用决策：geometry/SpatialGrid 自 G2 起依赖 arc-flow-core）
- [x] G2 Barnes–Hut 力导向 + 后台线程（`bh.rs` 泛型维度树 2D/3D 共用；`layout.rs` 库仑排斥 + 胡克弹簧 + 向心重力 + 冷却，同种子逐位可复现、固定节点、增量加点保留旧位置；`worker.rs` 单槽信箱「最新帧必达」、可 Cancel/Wake、panic 隔离可 restart；`rng.rs` SplitMix64+xorshift 无 rand 依赖。41 项测试 + 3 项 doc 示例全过，BH 与暴力 O(n²) 误差对比（theta→0 逐点一致 / theta=0.9 整场 <5%）。release 基准：5,000 节点 / 10,000 边 4.56 ms/步（`bench_layout_step --ignored`）。已引入 arc-flow-core 依赖（Vec2）
- [x] G3 2D 视图（`crates/arc-graph` Graph2D：quad 点 / 外壳 / 卡片三级 LOD，度数优先 + 屏幕网格碰撞标签 ≤200，SpatialGrid 视口裁剪，滚轮平移 + Ctrl/⌘+滚轮光标锚缩放 + 捏合 + 拖拽平移，静态/后台布局双构造，4 项窗口测试 + gallery story；纯平移路径复用推迟到 G7 性能调优）
- [ ] G4 2D 交互 + Arc 动效（悬停邻居高亮、框选、双击展开、搜索飞行、筛选、固定/拖动）
- [ ] G5 3D 视图（CPU 投影 + 轨道相机 + 深度雾效；验收 2,000 节点 ≤ 16 ms）
- [ ] G6 取消（核验不通，见 G0-API-CHECK；可选动态纹理 sprite 探针并入 G7）
- [ ] G7 性能调优（2D 5,000 节点 / 10,000 边 ≤ 16 ms）+ `bench_frame_times` 基准进 CI
- [ ] G8 无障碍、gallery 页、文档
