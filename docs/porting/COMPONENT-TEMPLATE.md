# Arc-rs 组件移植标准模板（由 P1 四大样板沉淀）

> 依据 `arc-rust-plan.md` §4 与 §5 P1，后续 P2–P7 所有组件均照此模板结构编写。

## 1. 文件头与模块路径

- registry id 转 `snake_case`：`elastic-slider` → `crates/arc-ui/src/<category>/elastic_slider.rs`。
- 分类目录：`actions/`、`inputs/`、`disclosure/`、`feedback/`、`data/`、`text/`、`overlay/`、`blocks/`。
  `overlay/` 为 P3 起的浮层分类（tooltip / popover / 菜单 / dialog），浮层统一由窗口级 `ArcOverlay`
  （`gpui_kit::base::Root` 插件，`arc_ui::install_overlay_layer(cx)` 注册）绘制，组件内不自建 portal。
- 文件头必须保留 MIT 署名与上游路径对照：

```rust
//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/<id>/<id>.tsx` & `<id>.module.css`
```

## 2. Builder API 规范

- 组件结构体派生 `#[derive(IntoElement)]`，实现 `RenderOnce`。
- 构造函数统一接收 `id: impl Into<ElementId>`（以及必要语义参数如 `label` / `store`）。
- 受控/非受控与 Arc 一致：
  - 受控属性：`Option<T>`（例如 `checked: Option<bool>` / `value: Option<f32>`）
  - 非受控初值：`default_*` + `window.use_keyed_state(...)`
- 事件回调统一兼容 `cx.listener(...)` 的三参引用签名：

```rust
type ValueHandler = Rc<dyn Fn(&T, &mut Window, &mut App)>;
pub fn on_xxx_change(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self
```

## 3. Channel ID 与 Layout Scope 命名规范

- 所有动画通道使用稳定二元组：`(self.id.clone(), "<property-name>")`，例如：
  - `(self.id.clone(), "thumb-x")`
  - `(self.id.clone(), "panel-height")`
  - `(self.id.clone(), "bubble-presence")`
- `layoutId` 共享布局必须绑定实例作用域：`layout_scope_key(&self.id)` + 逻辑 id（如 `"selection"`），防止同页两个实例互相抢占指示器。
- 禁止在组件内写死色值、阴影、弹簧魔法数或临时降级：
  - 样式一律取 `cx.arc_theme().colors` / `Spacing` / `Radii` / `ControlHeights` / `Shadows` / `Typography`
  - 动效一律走 `arc_motion::{arc_spring, arc_spring_with_options, arc_transition, ArcPresence, sample_shared_layout, BlurFallback, BackdropFallback, DragTracker, rubber_band_signed}`

## 4. 拖拽与指针捕获规范

- 任何可能拖出元素边界的手势（如 `elastic-slider` 越界拉伸、`toast-stack` 横滑关闭），**禁止**仅依赖局部 `on_mouse_move` / `on_mouse_up`。
- 必须在 `canvas` paint 阶段在拖拽激活时注册窗口级 `window.on_mouse_event`（监听 `MouseMoveEvent` 与 `MouseUpEvent`，判断 `phase.bubble()`），等效于 DOM `setPointerCapture`。

## 5. 无障碍与减弱动画规范

- 优先复用 `gpui_kit::base::*` 行为层（如 `BaseSwitch`、`BaseTabs` + `BaseTab`）；自绘交互控件必须设置 `.test_support()`（位于 `.track_focus(...)` 之前）、`.role(...)`、`.aria_label(...)` 与对应状态属性。
- 每次渲染读取 `is_reduced_motion(cx)`，逐条还原 Arc 的 `useReducedMotion` 分支。

## 6. Gallery Story、文档页与验证清单

- 在 `apps/arc-gallery/src/stories/<name>.rs` 增加交互 story（覆盖所有 variant × 状态 × 受控/非受控 × disabled），注册至 `StoryId`。
- 每个组件 story **必须**使用 `ComponentDocPage` 提供与 [uiarc.dev](https://uiarc.dev/) 对齐的 15 项双语（`zh-CN` / `en-US`）完整内容：
  1. 名称；2. 介绍；3. 预览；4. 代码（可复制）；5. 何时使用；6. 何时不使用；7. 安装（当前留空）；8. 用途（最小可运行示例）；9. API 参考；10. 键盘交互；11. 可达性；12. 运动；13. 响应行为；14. 性能；15. 人工智能笔记。
- 单测必须覆盖：
  1. `#[gpui_kit::test]` 真实无头窗口交互测试（点击、拖拽、键盘导航、disabled、AccessKit role/state）。
  2. `arc_motion::CurveTrace` + `max_curve_error_pct < 5.0` 动画曲线核对测试。
  3. 减弱动画分支行为验证。
- 提交前跑完：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`。
