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
  - 第六轮已补：按稳定组名保留整组标题与完整行退场；组/行共用内容渲染保留描述、高亮、快捷键，布局阶段采集实际旧位置，popLayout 不占新布局且禁用旧选项；分组与组内行分别走 smooth 布局，快速恢复沿 presence 反转。glide 按上游可见序号差 ≤6 判定并保留至下一次列表变更，大跨度重排立即卸载。面板 scale 0.98→1、顶部居中，复用 P0 Transform2D 盒模型/字号插值降级（不是原生整子树变换）。命令面板 20 项回归通过（新增 5 项）；`cargo test -p arc-ui -p arc-gallery` 335+6 项通过，两个 crate 严格 all-targets Clippy、两文件定向 rustfmt、`git diff --check` 通过。编译器仍提示 Windows 增量缓存 lock 删除拒绝访问，不影响上述命令退出成功。
  - 未完成：亮暗/窄宽像素差异 <2%、动画曲线误差 <5%、真机 120Hz、真实桌面读屏验收；本轮未进行网页慢放/真实绘制对照。P0 盒模型缩放与原生 CSS 子树缩放存在已记录差异。自动化测试通过不等于完整 DoD 通过。
  - 用户视觉反馈后第 1 项整改：Gallery 默认只显示打开按钮，使用 `ArcDialog::content_only(true)` 直接承载命令面板，最大宽度复用 `CommandPaletteTokens::MAX_WIDTH`，不重复添加标题/内边距/边框；选择或面板关闭回调关闭受控弹窗。共用 Dialog 修复重绘抢夺子输入焦点（`contains_focused`），保留默认 Dialog 外观。命令面板搜索/列表不再铺满矩形白底，聚焦行顶部按面板圆角收口，修复圆角切口漏底的代码路径；实际四角画面仍待视觉核验，不宣称像素已通过。新增 2 项 Story 回归覆盖亮暗往返、按钮打开、下一帧自动聚焦、重绘后搜索、Esc 清空/关闭、选择关闭、重开、关闭按钮、外部点击及非减弱动画退场保留。验证：相关 arc-ui 42 项、Gallery 全部 8 项通过，两个 crate all-targets 严格 Clippy 通过。此次只整改 command-palette；用户指出的其余七项仍待逐项重做。
  - 尚未发布；Gallery 安装说明使用当前仓库 `arc-ui` path 依赖，不复用已发布 v0.1.0 的安装承诺。
  - [ ] `notification-center` — 通知中心：已按上游重排为 42×42 铃铛触发器 + 20px 未读徽标、424px 圆角面板、All/Unread 滑动高亮、头像/事件图标、主行 + 下方详情、空状态、页脚已读数与 Clear read；保留全部读/删/清理/焦点交接、deferred 分层、Escape/外部点击、防碰撞与退场。新增 RollingCount、MotionReveal 长列表/详情展开、窄视口约束。14 项通知定向测试、arc-ui 342 项、Gallery 8 项与相关严格 Clippy 通过。仍待真实 GPU 截图/像素曲线、120Hz、读屏；P7 DoD 不勾选。
  - [ ] `file-upload` — 文件上传：原生选择、ExternalPaths 拖入、类型/大小限制、进度、失败重试、移除/卸载取消与旧代次保护。无内建网络；MIME 仅按扩展名推断，不作为安全校验。
  - [ ] `otp-input` — 验证码：逐槽输入、真实剪贴板粘贴、左右导航、退格、Delete 清当前槽（不回退，空槽无操作）、受控值、错误与禁用；捕获输入 action/键位避免二次删除；新错误横向回弹 360ms（reduced motion 关闭）；整行共用一枚按宽换算、在槽间滑行的焦点环（canvas 绘制，不拦截点击）；数字由覆盖原生文本的字形层逐槽升起淡入（按字符 key 重新起跳，粘贴时每个新字都会动画）。交互回归覆盖 Delete 与空槽无操作。
  - [ ] `empty-states` — 四场景、本地异步动作、加载/完成与切换取消；复用统一弹簧。插画为简化桌面适配，非上游逐点变形；NotFound 使用本地档案卡片。
  - [ ] `page-header` — 标题/状态、四页签计数、归档/恢复、问题完成与进度、带滞回的滚动收紧；概览里程碑与近期活动、成员头像组、问题标签/负责人、更新状态徽章、文件负责人/日期、本地关注/新建/复制链接、归档禁建、窄屏把 Follow/Share 收进溢出菜单（520/560 滞回）、按页签方向滑入面板、3.2s 带色调的本地提示；问题完成时行高随 380ms 退场收起并移出，空列表提供 Restore sample issues；分享有 Sending（700ms）→ Sent（1.8s）→ Idle 三态并禁用重复提交；人员照片（成员/问题负责人/更新作者/文件负责人）走调用方图片路径，Gallery 用 rust-embed 内嵌 5 张 SVG 示例。待补：Radix 自动翻转定位与更多真实业务数据。
  - [ ] `comparison-table` — 分节/列/三类值（含 `ComparisonValue::partial(note)` 注释）、受控/非受控差异筛选、窄宽竞品选择、固定表头、表尾图例与自有列下方的回调式 CTA；勾选/半填充/短横线以矢量按弹簧描入；缺失值按不支持归一。待补：单元格缩放动画与 keyed record 输入形式。
  - [ ] `changelog-feed` — 月份分组、带计数的多类型筛选与 Show all、类型徽章、默认展开、可反向折叠详情与项目符号详情；订阅三态（Idle/Editing/Done，邮箱校验、Undo、只在通过后回调）；详情支持 Photo / Code 附件（图片路径由调用方提供）。月份按钮滚动到对应分组（按 `on_prepaint` 记录的组偏移 + `ScrollHandle::set_offset`），列表滚动时按组顶边同步高亮；滚到最底部时强制最后一个月（`sync_active_month` 纯决策：记录各组内容底部与列表视口高，触底且内容超出一屏才生效，筛选后过期月份几何已清理，5 项单测）。
  - 七项共用双语 Story/API/已知差异与 workspace path 安装说明：`apps/arc-gallery/src/stories/p7_blocks.rs`；源码为 `crates/arc-ui/src/blocks/`。
  - 2026-11-29 第四轮验证：`arc-ui` 319 项通过（七区块），`arc-tokens` / `arc-motion` / `arc-gpui` / `arc-gallery` 合计 42 项通过，0 失败；`cargo clippy -p arc-tokens -p arc-motion -p arc-ui -p arc-gpui -p arc-gallery --all-targets -- -D warnings` 通过。新增回归覆盖：页面窄屏折叠与溢出菜单、概览里程碑/活动、更新日志订阅校验/确认/撤销、比较表 partial 注释与表尾 CTA、通知读/删后焦点交接。
  - 2026-11-29 第五轮（收尾细节）：通知中心 Radix 式防碰撞（纯决策 `resolve_placement` + 5 单测，上一帧几何驱动、首帧默认定位）、OTP Delete 清当前槽（不回退，`capture_key_down` 拦截，含空槽无操作回归）、更新日志触底强制末月（纯决策 `sync_active_month` + 底部/视口高记录 + 5 单测，筛选后过期几何清理）。`arc-ui` 330 项、`arc-gallery` 6 项全部通过；P7 crate 严格 clippy 通过；改动文件 rustfmt --check 与 `git diff --check` 通过。gallery 全量测试曾因未提交的 G2 `arc-graph-core` 编译错误被阻断，用户提交 G1–G3 后已恢复。
  - 全仓库 `cargo test/clippy --workspace` 曾被未提交的 `crates/arc-graph-core`（G2，缺 `arc-flow-core` 依赖、const 泛型错误）阻断；用户提交 G1–G3 后阻断解除，第五轮起 `arc-gallery` 测试可全量运行。
  - 2026-11-29 第六轮（渲染/稳定性验收，自动化部分）：`blocks_render_at_narrow_and_wide_widths_across_theme_roundtrip` 扩展为 8 区块 × 亮暗往返 × 280/960px × 普通/减弱动画 × 连续 3 帧，每帧校验宿主宽度与全部观测元素几何有限性、非负尺寸；新增 4 项同窗口稳定性回归——快速切换组件/主题不重建窗口（6 轮 × 8 区块）、命令面板 "Open"/"Settings" 快速交替 6 轮 + 清空 + Enter 选择、页面 Follow 5 连点 + 分享期间重复点击后状态最终一致（Sending→Sent→Idle）、通知已读 5 连点事件序列恰好 5 条且终态正确。验证：`arc-ui` 339 项通过，`arc-gallery` 6 项通过，P7 相关 40 项 × 10 轮 soak 全过（0.81–0.88s 无劣化）；`cargo clippy -p arc-ui --all-targets -- -D warnings` 通过（仅 Windows 增量缓存 lock 删除"拒绝访问"噪音）；tests.rs rustfmt 与 `git diff --check` 通过。注意：无窗口测试不产生 GPU 帧，像素差异 <2%、动画曲线误差 <5%、真机 120Hz、真实桌面读屏（VoiceOver/NVDA/Orca）仍未验收，需人工/真机流程；当前锁定的 gpui-pre Windows 无 headless 截图后端，像素对比被环境阻塞。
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
- [ ] G4 2D 交互 + Arc 动效：实现与自动化回归已完成，完整视觉 DoD 待验收。
  - 已实现：所有 LOD 悬停邻居保留清晰 / 其余淡化、点选与 Shift 多选 / 框选、筛选后双击展开邻居、搜索弹簧定位与输入打断、类型筛选进退场、拖动并固定 / 显式解除固定；reduced motion 仅保留透明度并立即定位。
  - 根因修复：布局冷却后移动重置迭代预算并回温；UI 活动期间逐帧取快照；相机更新后重建可见集；真实容器尺寸适配与静态布局 fit；空间索引候选二次精确命中；快速悬停反转连续插值。
  - 前端接入：`crates/arc-graph/src/lib.rs` 可编译用法；`apps/arc-gallery/src/stories/graph_canvas.rs` 搜索 / 类型 / 解除固定按钮与双语使用说明。无后端或网络服务。
  - 验证：`cargo test -p arc-graph -p arc-graph-core` 52 项通过、5 个 doc 示例通过、1 项 benchmark 默认跳过；`cargo clippy -p arc-graph -p arc-graph-core -p arc-gallery --all-targets -- -D warnings`、gallery check、定向 rustfmt 与 diff 空白检查通过；亮→暗→亮无窗口渲染回归通过。
  - 视觉验收（2026-11-29）：新增 `crates/arc-graph/tests/rendering.rs` 真实离屏渲染验收（harness=false，ARC_GRAPH_RENDER_DIR 输出 6 张 PNG：亮/暗/亮往返逐位一致、点击选中、类型筛选、双击展开、缩放 LOD）。Linux Docker（rust:1.96-bookworm + Xvfb + fonts-noto-cjk）**通过**；Windows Release 构建已产出，桌面实机画面待授权后检查。验收中发现并修复两个真实渲染缺陷：① `arc-tokens` Linux 字体家族 "Noto Sans" 无 CJK 覆盖 → 改 "Noto Sans CJK SC"（截图中文字形豆腐块根因）；② Full 卡片固定宽 + overflow_hidden 把长标签裁成半个字形 → 改文本系统精确测宽（`layout_line`，与绘制同一 shaping 管线）+ 锚点含内边距 + `flex_shrink_0`，标签完整落在边框内。
  - 未做：Windows / macOS 实机画面、Linux 实机 GPU（容器为 llvmpipe 软件渲染，仅记容器离屏渲染通过）、动效曲线、120Hz 帧时间采样（gallery 顶部 FPS 统计根视图重绘间隔，不作为证据）；G7 帧耗时与纯平移路径缓存、G8 键盘和完整读屏仍按原阶段推进。未启动 G5；G4 暂不勾选完整 DoD。
- [ ] G5 3D 视图（CPU 投影 + 轨道相机 + 深度雾效；验收 2,000 节点 ≤ 16 ms）
- [ ] G6 取消（核验不通，见 G0-API-CHECK；可选动态纹理 sprite 探针并入 G7）
- [ ] G7 性能调优（2D 5,000 节点 / 10,000 边 ≤ 16 ms）+ `bench_frame_times` 基准进 CI
  - 2026-11-30 拖拽文字优化：Graph2D 实际平移或节点拖动后隐藏 Full/Shell/Dot 全部名称，跳过标签筛选、测宽及元素构建；按住停顿或回到起点不提前恢复，松手（含画布外）才恢复；单击不隐藏。新增两项原生鼠标事件回归，覆盖三个 LOD、画布外释放、圆点/连线保留、拖动不测字、节点固定不变。arc-graph release 单测 14 通过 / 2 基准忽略，严格 Clippy、定向 rustfmt 与 diff 空白检查通过。Gallery 构建被并行修改的 `arc-ui/src/blocks/otp_input.rs` 缺 `ElementExt` / `size` 导入阻塞，未改无关文件；本轮未进行原生窗口视觉或性能验收，G7 不勾选。
  - 2026-11-29 源码研究：force-graph 2D 采用 Canvas 直接绘制 + 样式分批 + dirty 跳绘；PhotoCraft 采用内容 revision/damage 与相机分离、常驻 GPU 纹理与 view uniform。其 P15 pan/zoom 16ms 仍标为 not_measurable，不能当已达标证据。
  - GPUI 当前锁定版本实际为 gpui-pre 0.3.14；`paint_path` 每次 CPU 分箱。新增 `bench_edge_path_batches`：10,000 边构建约 1–1.5ms、分箱约 26–30ms（逐边更慢），仅缓存原始 Path 不足以达标。普通 TestAppContext 基准仅含 CPU 场景/布局/分箱，不含 GPU 执行或 present；测试 ok 不代表性能过线。完整 CPU 帧复测 avg 79.45ms / p95 103.81ms，填充修复后再次运行 avg 65.27ms / p95 69.05ms（机器负载未隔离，不归因于填充修改，不能与旧记录当严格 A/B）。
  - 已修复边路径默认 EvenOdd 导致交叉区域抵消：统一 NonZero；Linux 容器真实像素回归包含交叉中心非空、亮暗往返与交互通过。尚未落地常驻 GPU 图元 / 纹理相机快路径，≤16ms 与 120fps 均未验收。
  - 2026-11-29 GPU 快速路径原型（用户拍板：二三十毫秒可接受，越快越好）：新增 `crates/arc-graph-gpu`（wgpu 30，离屏，无窗口）。实例化边（每边 1 实例 48B，顶点着色器展开带圆帽四边形）+ 实例化节点（圆点 + 选中描边）+ 32B 相机 uniform，内容与相机分离。RTX 4060 Laptop (Vulkan) 实测 5,000 节点 / 10,000 边 @1920×1200 CPU 提交耗时：camera_pan p50 0.17ms / camera_zoom p50 0.17ms / content_edge_rebuild p50 0.31ms / content_node_rebuild p50 0.19ms / content_full p50 0.31ms（max 48.7ms 为一次性驱动尖峰）。对照 PathBuilder 基线（10k 边分箱 26-30ms、完整视图 52-65ms）低约两个数量级。像素验收（边/节点/选中环带/背景剔除断言 + PNG）通过；clippy -D warnings 通过。口径：CPU 提交，不含 GPU 执行与 present；GPUI surface 集成与窗口 present 帧率仍未验收，G7 不勾选。
  - 2026-11-29 GPUI 集成路径落地：gpui-pre 0.3.14 在 Windows/Linux 无跨平台自定义 wgpu 绘制回调（`paint_surface` 仅 Apple），公开上屏通道为 `Window::paint_image(Arc<RenderImage>)`（CPU 字节 → 精灵图集）。新增 `GraphGpuSnapshot`（离屏渲染 → readback → BGRA `Frame`，字节序与 GPUI 图片加载一致：直通 alpha 仅交换 R/B）与 gallery 知识图谱页 GPU 快路径对照面板 `stories/graph_gpu.rs`（静态 5k/10k 图，拖拽平移 + 滚轮光标锚缩放，实例缓冲仅构建一次，无 GPU adapter 时显示占位说明）。新增集成路径基准 `bench_gpui_snapshot_path`：平移 avg 8.32ms / max 9.84ms，缩放 avg 8.31ms，内容全量重建 avg 8.23ms（1920×1200，含 GPU 光栅化等待 + readback + BGRA 转换，不含 paint_image 图集上传与窗口合成）。面板实时显示的为面板尺寸下的耗时（更小）。剩余：实机窗口 present 帧率；卡片/文本 LOD 走 GPUI 覆盖层未接。G7 仍不勾选（待实机窗口验收）。
- [ ] G8 无障碍、gallery 页、文档
