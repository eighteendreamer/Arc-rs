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

## P5–P7（按序推进）
- P5 手势与反馈（10 个）：待启动
- P6 数据展示与图表（28 个）：待启动
- P7 桌面端区块（8 个）：待启动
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
- [ ] F6 Arc 动效 · [ ] F7 布局 · [ ] F8 LOD / 性能 · [ ] F9 无障碍
