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

## P4–P7（按序推进）
- P4 复杂输入（28 个）：待启动
- P5 手势与反馈（10 个）：待启动
- P6 数据展示与图表（28 个）：待启动
- P7 桌面端区块（8 个）：待启动
- P8 官网营销类区块（14 个）：按方案默认不做
