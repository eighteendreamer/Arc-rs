# Arc 动效 Rust 重写执行方案

独立仓库，供 DeepAgent Studio 原生桌面端（GPUI Kit）使用 · 2026-11-27 · 基于 arc-library 主分支与 GPUI Kit 0.11.0

## 0. 先说结论与一处更正

- 范围：arc-library 开源部分共 121 个组件、22 个区块、2 个令牌文件，源码（TSX + CSS）约 58,450 行，MIT 协议。Pro 组件不在仓库里，不在本方案内。
- **更正**：之前说 GPUI 没有 Motion 那套能力，不准确。GPUI Kit 的 `gpui_kit::base` 已经有 `transition`、`spring`（换目标时保留速度，拖拽时可 `with_travel(false)` 跟手）、`Keyframes`、`Sequence`、`Presence`（退场）、`Stagger`、`MotionReveal`（未知高度展开）和系统级减弱动画。所以 Arc 的弹簧、退场、错层、关键帧可以直接搭在上面，不用从零写引擎。
- 真正缺的四块，都放在 P0 先攻：① 共享布局 / 形变（Motion 的 `layout` / `layoutId`）；② 普通元素的缩放、旋转（GPUI 文档里变换只作用于 SVG/图标绘制）；③ 模糊与背景模糊；④ 渐变遮罩、径向/锥形渐变。
- 写法：每个 Arc 组件 = gpui-base 的行为层（相当于 Arc 用的 Radix）+ Arc 的样式和动效重画外观。GPUI Kit 已有同类组件的，参考它的行为和无障碍实现，但外观和动效以 Arc 为准。
- 粗估工作量：见第 6 节，按一人全职、熟悉 GPUI 估算，仅供排期参考。

## 1. Arc 动效用到了什么（扫描源码统计）

| 能力 | 用到的条目数 | Rust 实现 |
|---|---|---|
| 弹簧（spring） | 138 | base::spring + arc_tokens 弹簧预设 |
| 退场（presence） | 123 | base::Presence |
| 缩放（scale） | 120 | arc_motion::Transform（P0 决定） |
| 派生值（mvalue） | 109 | arc_motion::MotionValue / map |
| 模糊（blur） | 109 | arc_motion::blur（P0 决定：着色器或降级为透明度） |
| 裁剪（clip） | 84 | content mask / 圆角裁剪 |
| 拖拽（drag） | 56 | 指针事件 + Spring::with_travel(false) + 松手速度 |
| 关键帧（keyframes） | 54 | base::Keyframes / with_animation().repeat() |
| 旋转（rotate） | 53 | arc_motion::Transform |
| 形变/共享布局（layout） | 50 | arc_motion::Layout（自研 FLIP） |
| SVG/路径（svg） | 45 | PathBuilder + 路径截断插值 |
| 渐变（gradient） | 40 | GPUI linear_gradient，径向/锥形自研 |
| 错层（stagger） | 39 | base::Stagger |
| 渐变遮罩（mask） | 32 | 渐变 quad 叠加或遮罩着色器 |
| 进入视口（inview） | 27 | arc_motion::in_view（滚动可见性） |
| Radix 行为（radix） | 25 | gpui-base 对应行为组件 |
| 浮层（portal） | 19 | gpui-base overlay + Positioner |
| 背景模糊（backdrop） | 8 | 同 blur，背景采样 |
| 画布（canvas） | 2 | canvas() 自绘 |

注：按正则扫描，含 CSS 与 TSX，数字是“出现过该能力”的条目数，偏宽。

## 2. 工程结构

独立仓库（单独的 Cargo workspace），不放进 DeepAgent-Studio：

```
<arc 仓库>/
  Cargo.toml        workspace，edition 2024，锁 gpui-kit = "=0.11.0"
  crates/
    arc-tokens/     颜色、圆角、阴影、间距、字体 + motion-tokens（时长/缓动/弹簧/错层/模糊）
    arc-motion/     在 gpui_kit::base::motion 之上补：Transform、Layout(FLIP)、MotionValue、
                    drag 手势、in_view、blur/mask、路径插值、cubic-bezier 缓动
    arc-ui/         121 个组件，按 Arc 的分类分模块：actions/ inputs/ disclosure/ feedback/ data/ text/ blocks/
  apps/
    arc-gallery/    组件画廊：每个组件一个 story，左侧列表、右侧预览 + 参数面板 + 慢放 0.25x 开关
  tools/
    arc-ref/        Playwright 脚本：在网页版 Arc 上录关键帧截图和动画曲线，作为对照基准
  vendor/arc-library/  上游 Arc 源码（git submodule，只读，作移植对照）
  LICENSE、THIRD_PARTY_NOTICES.md
```

- DeepAgent 桌面端接入：开发期用 git 依赖 `arc-ui = { git = "<arc 仓库>", tag = "v0.x" }`，本地联调用 `[patch]` 指向本地路径；稳定后可发 crates.io。
- 两个仓库必须用同一版本的 gpui-kit，否则会编译出两份 GPUI；升级时两边一起升。
- CI：`cargo clippy`、单测、gallery 的 UI 截图测试在 macOS / Windows / Linux 三平台跑。
- 图标：Arc 用 lucide-react（89 个条目），GPUI Kit 的 Icon 本身就带 Lucide，按名称对齐即可。
- 协议：每个移植文件头保留 `Ported from Arc (MIT) © 2026 Elia Kuratli`，THIRD_PARTY_NOTICES.md 加一条。

## 3. P0 基建（先做完，再写任何组件）

### 3.1 arc-tokens

把 `registry/foundation.css` 和 `registry/motion-tokens.ts` 原样转成 Rust 常量，亮暗两套主题。动效令牌如下：

| 令牌 | 值 |
|---|---|
| duration | instant 120ms · fast 160ms · exit 180ms · standard 240ms · considered 480ms |
| ease.enter | cubic-bezier(0.16, 1, 0.3, 1) |
| ease.exit | cubic-bezier(0.7, 0, 0.84, 0) |
| ease.standard | cubic-bezier(0.22, 1, 0.36, 1) |
| ease.inOut | cubic-bezier(0.65, 0, 0.35, 1) |
| spring.responsive | stiffness 520 · damping 44 |
| spring.gentle | stiffness 340 · damping 34 |
| spring.snappy / smooth / morph | visualDuration 0.26s / 0.40s / 0.42s · bounce 0 |
| stagger | char 16ms · word 40ms · line 80ms · item 35ms |
| blur | subtle 2px · soft 4px · text 8px |

- `visualDuration + bounce` 是 Motion 的写法，要按 Motion 源码里的换算公式转成刚度/阻尼，写单测核对。
- 同时写进 GPUI Kit 的 `cx.theme().motion_tokens()`，让复用的 GPUI Kit 组件也跟 Arc 节奏一致。

### 3.2 arc-motion（逐项，每项都要单测）

1. **CubicBezier 缓动**：牛顿迭代 + 二分兜底，对 Arc 的 4 条曲线与浏览器结果误差 < 0.001。
2. **Spring 适配**：封装 base::spring，接收 Arc 的两种写法（stiffness/damping、visualDuration/bounce）；用 Motion 源码的弹簧公式跑同样输入，逐帧比位置误差 < 0.5px。
3. **MotionValue**：可订阅的 f32/Point/Color 值 + `map(range_in, range_out, clamp)`（对应 useTransform）+ 速度读取（对应 useVelocity）。
4. **Presence 约定**：统一用 base::Presence，规定 exit 用 ease.exit + duration.exit；中途重开从当前值反转。
5. **Layout（FLIP）**：组件在 prepaint 拿到新旧 bounds，记录差值，用弹簧把位移和尺寸从旧值插到新值；`layoutId` 用一个窗口级注册表，同 id 的元素卸载/挂载时交接 bounds。先支持位置和宽高，圆角跟随插值。
6. **Transform**：普通元素的 scale/rotate/translate。三条路，按顺序验证，选第一条可行的：(a) GPUI 已有的 paint 期变换能否作用于 quad 和文字；(b) 给 gpui fork 加 element transform（改 scene 的 quad/text/sprite 着色器，工作量最大但一劳永逸）；(c) 降级：translate 用定位偏移，按下缩放 0.97 用尺寸+字号插值近似。**这一项决定了 120 个条目的效果，必须第一周出结论。**
7. **Blur / backdrop**：同样先验证 GPUI Fast 或自定义着色器能否做元素模糊；不行就统一降级：文字交叉淡入的 2–8px 模糊改成纯透明度 + 2px 位移（视觉差异小），背景模糊改成更高不透明度的面板。
8. **渐变与遮罩**：线性渐变用 GPUI 自带；径向/锥形用 canvas 自绘；`mask-image` 渐隐边缘用叠一层由背景色到透明的渐变 quad 模拟。
9. **Drag 手势**：pointer down/move/up，拖动中 `with_travel(false)` 跟手，松手时把速度交给弹簧或惯性（衰减公式照 Motion 的 inertia），支持 dragConstraints 和弹性越界（Elastic slider 要用）。
10. **in_view**：滚动容器里计算元素可见比例，触发一次性进入动画。
11. **路径**：PathBuilder 的路径按长度截断，实现 SVG `pathLength` 画线动画；两条路径点数对齐后插值做 icon-morph。
12. **减弱动画**：全部走 `cx.reduce_motion()`；Arc 有 138 个条目单独处理 useReducedMotion，移植时逐条保留它的降级写法。

### 3.3 对照基准与验收工具

- **arc-ref**：本地跑 Arc 的 gallery（`pnpm dev`），Playwright 对每个组件录：静态截图（亮/暗 × 每个状态）+ 动画期间每 16ms 一帧的截图序列，存到 `tools/arc-ref/out/<组件>/`。
- **arc-gallery 截图**：GPUI Kit 有 headless UI 测试能力，同样输出静态图和帧序列。
- **比对**：静态图做像素差（允许字体渲染差异，阈值先定 2%）；动画比关键属性曲线（位置、尺寸、透明度），用 arc-ref 时从 DOM 读 getBoundingClientRect/opacity，Rust 侧从 MotionValue 打点，曲线误差 < 5%。
- **性能**：每个组件在 gallery 里连续触发动画 10 秒，用 GPUI 的 FPS 工具记录，120Hz 屏不掉帧。

### 3.4 P0 出口条件

Transform 与 Blur 的方案定下来（真实现或明确降级），4 个样板组件需要的能力全部有单测，gallery 能跑、能慢放、能截图比对。

## 4. 每个组件的标准步骤（照着 Arc 一个一个写）

每个组件都按这 9 步走，做完一个合并一个：

1. **读源码**：打开 `registry/components/<名称>/` 下的 `.tsx` 和 `.module.css`，列三张表：props（名称/类型/默认值）、状态（hover/press/focus/disabled/open/选中…）、动画（触发条件 → 改变的属性 → 时长/缓动或弹簧预设）。
2. **看网页效果**：在 uiarc.dev 对应页面或本地 gallery 里把每个状态都点一遍，0.25x 慢放录一段，作为肉眼对照。
3. **定 Rust API**：builder 风格，props 名转 snake_case，事件用 `on_xxx(cx.listener(...))`；受控/非受控与 Arc 保持一致。
4. **行为层**：有对应 gpui-base 行为（焦点、键盘、定位、焦点陷阱、选择状态）就复用；Arc 依赖了 Radix 的 25 个条目，对应关系照搬。
5. **外观**：CSS → GPUI style，颜色/圆角/阴影/间距全部取 arc-tokens，不写死数值。
6. **动效**：第 1 步动画表逐条实现，每条一个稳定 channel id：`(组件id, "属性名")`。
7. **无障碍与减弱动画**：AccessKit 角色、名称、状态；reduce motion 下的表现与 Arc 的 useReducedMotion 分支一致。
8. **Story + 验收**：gallery 里加 story（所有 variant × size × 状态 × 亮暗），跑静态比对、动画曲线比对、性能检查。
9. **接入 DeepAgent**：如果桌面端有对应位置（见第 7 节），替换进去；在组件清单里打勾，记录与 Arc 的已知差异。

**完成标准（Definition of Done）**：props 齐全 · 所有状态可达 · 键盘操作与 Arc 一致 · 静态差异 < 2% · 动画曲线误差 < 5% · reduce motion 正确 · 120fps 不掉帧 · 单测/UI 测试通过 · 文件头有 MIT 署名。

## 5. 分阶段组件清单

每个组件一张卡：源文件行数、依赖的其他 Arc 组件、涉及的动效能力、可参考的 GPUI Kit 组件、难度、粗估人日。

### P1 样板组件（4 个，约 10.5 人日）

验证引擎，定下每个组件的写法模板。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Switch** `switch` | 86 | — | 弹簧、派生值 | Switch | 低 | 1 |
| 2 | **Tabs** `tabs` | 166 | — | 弹簧、退场、形变/共享布局、派生值、渐变遮罩、渐变 | Tabs | 中 | 2.5 |
| 3 | **Elastic slider** `elastic-slider` | 336 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪 | Slider | 中 | 3 |
| 4 | **Toast stack** `toast-stack` | 532 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、旋转、裁剪、关键帧 | Notification | 高 | 4 |

**为什么是这 4 个**：Switch 验证弹簧 + 按下缩放；Tabs 验证共享布局（滑动指示器就是 layoutId）；Elastic slider 验证拖拽 + 越界弹性 + 松手回弹；Toast stack 验证退场 + 错层 + 悬停展开的布局动画。这 4 个通过，后面 90% 的组件只是排列组合。每个样板完成后，把它的代码整理成**组件模板**（文件结构、channel id 命名、story 写法），后续组件照抄结构。

### P2 基础动作与轻量输入（34 个，约 76.5 人日）

最常用、依赖最少的组件，后面的组件会引用它们。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Button** `button` | 171 | — | 弹簧、退场、派生值、缩放、旋转、裁剪、关键帧 | Button | 低 | 2 |
| 2 | **Action button** `action-button` | 140 | — | 弹簧、退场、派生值、模糊、缩放、旋转、裁剪、SVG/路径、关键帧 | 自写 | 低 | 3 |
| 3 | **Copy button** `copy-button` | 180 | — | 弹簧、退场、缩放、SVG/路径 | 自写 | 低 | 2 |
| 4 | **Split button** `split-button` | 165 | — | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、旋转、裁剪、关键帧、浮层 | DropdownButton | 中 | 3 |
| 5 | **Button group** `button-group` | 430 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、旋转、裁剪、关键帧、浮层 | 自写 | 中 | 4.5 |
| 6 | **Icon morph** `icon-morph` | 244 | — | 弹簧、缩放、旋转、裁剪、SVG/路径 | 自写 | 低 | 2.5 |
| 7 | **Action swap** `action-swap` | 247 | — | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、旋转、裁剪、关键帧 | 自写 | 中 | 4 |
| 8 | **Theme switcher** `theme-switch` | 284 | button | 弹簧、退场、派生值、模糊、缩放、旋转、裁剪、关键帧 | 自写 | 低 | 3 |
| 9 | **Eclipse** `theme-switch-eclipse` | 284 | button | 弹簧、退场、派生值、模糊、缩放、旋转、裁剪、关键帧 | 自写 | 低 | 3 |
| 10 | **Split** `theme-switch-split` | 284 | button | 弹簧、退场、派生值、模糊、缩放、旋转、裁剪、关键帧 | 自写 | 低 | 3 |
| 11 | **Rise** `theme-switch-rise` | 284 | button | 弹簧、退场、派生值、模糊、缩放、旋转、裁剪、关键帧 | 自写 | 低 | 3 |
| 12 | **Checkbox** `checkbox` | 59 | — | 弹簧、缩放、SVG/路径 | Checkbox | 低 | 1 |
| 13 | **Radio group** `radio-group` | 82 | — | 弹簧、派生值、缩放 | Radio | 低 | 1 |
| 14 | **Radio cards** `radio-cards` | 237 | — | 弹簧、形变/共享布局、派生值、缩放 | Radio | 中 | 2.5 |
| 15 | **Input** `input` | 107 | — | 弹簧、退场、模糊、裁剪 | Input | 低 | 1.5 |
| 16 | **Textarea** `textarea` | 86 | — | 弹簧、退场、模糊、裁剪 | Textarea | 低 | 1.5 |
| 17 | **Password field** `password-field` | 92 | — | 弹簧、退场、模糊、缩放、裁剪、SVG/路径、关键帧 | Input | 低 | 2 |
| 18 | **Search field** `search-field` | 36 | — | 弹簧、退场、模糊、缩放 | Input | 低 | 1 |
| 19 | **Segmented control** `segmented-control` | 88 | — | 弹簧、形变/共享布局、渐变遮罩、渐变 | Tabs | 中 | 2 |
| 20 | **Toggle group** `toggle-group` | 190 | — | 弹簧、形变/共享布局、缩放 | Toggle | 中 | 2 |
| 21 | **Badge** `badge` | 197 | — | 弹簧、退场、派生值、模糊、缩放 | Badge | 低 | 2 |
| 22 | **Avatar** `avatar` | 175 | — | 弹簧、退场、模糊、缩放、关键帧 | Avatar | 低 | 1.5 |
| 23 | **Avatar group** `avatar-group` | 232 | avatar | 弹簧、退场、模糊、缩放、关键帧 | 自写 | 低 | 2.5 |
| 24 | **Progress** `progress` | 61 | — | 弹簧、退场、派生值、模糊、缩放 | Progress | 低 | 1.5 |
| 25 | **Skeleton** `skeleton` | 81 | — | 弹簧、退场、派生值、关键帧 | Skeleton | 低 | 1 |
| 26 | **Alert** `alert` | 124 | — | 弹簧、退场、派生值、模糊、缩放 | Alert | 低 | 1.5 |
| 27 | **Breadcrumb** `breadcrumb` | 139 | — | 弹簧、退场、形变/共享布局、模糊 | 自写 | 中 | 2.5 |
| 28 | **Pagination** `pagination` | 73 | — | 弹簧、退场、形变/共享布局、派生值、缩放 | Pagination | 中 | 2 |
| 29 | **Animated counter** `animated-counter` | 104 | — | 弹簧、退场、派生值、错层、模糊、裁剪、渐变遮罩、渐变、进入视口 | 自写 | 中 | 2.5 |
| 30 | **Slot text** `slot-text` | 202 | — | 弹簧、退场、派生值、错层、模糊、裁剪、渐变遮罩、渐变 | 自写 | 中 | 3 |
| 31 | **Text reveal** `text-reveal` | 47 | — | 错层、模糊、裁剪、渐变遮罩、渐变、关键帧 | 自写 | 低 | 2 |
| 32 | **Text shimmer** `text-shimmer` | 124 | — | 弹簧、退场、派生值、模糊、渐变、进入视口 | Shimmer | 低 | 1.5 |
| 33 | **Text morph** `text-morph` | 87 | — | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、裁剪、渐变遮罩、渐变 | 自写 | 中 | 3.5 |
| 34 | **In-view title** `in-view-title` | 87 | — | 错层、模糊、渐变遮罩、渐变、关键帧、进入视口 | 自写 | 中 | 2 |

**注意**：theme-switch 的 4 个变体共用一套逻辑，只是切换动画不同，写成一个组件 + 4 种 `variant`。按钮是被引用最多的组件（16 个条目依赖它），要最先做稳。

### P3 浮层与展开（17 个，约 42.5 人日）

依赖定位、焦点陷阱、退场动画（Presence）。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Tooltip** `tooltip` | 100 | — | 弹簧、退场、模糊、缩放、关键帧、浮层 | Tooltip | 低 | 1.5 |
| 2 | **Popover** `popover` | 69 | — | 缩放、关键帧、浮层 | Popover | 低 | 1 |
| 3 | **Hover card** `hover-card` | 225 | — | 弹簧、退场、派生值、错层、模糊、浮层 | HoverCard | 低 | 2 |
| 4 | **Dropdown menu** `dropdown-menu` | 111 | — | 弹簧、退场、拖拽、模糊、背景模糊、缩放、旋转、关键帧、浮层 | Menu | 中 | 2.5 |
| 5 | **Context menu** `context-menu` | 186 | — | 弹簧、退场、拖拽、缩放、关键帧、浮层 | Menu | 中 | 2 |
| 6 | **User menu** `user-menu` | 518 | — | 弹簧、退场、拖拽、错层、模糊、缩放、旋转、关键帧、浮层 | Menu | 高 | 3.5 |
| 7 | **Dialog** `dialog` | 108 | — | 弹簧、退场、模糊、背景模糊、缩放、关键帧、浮层 | Dialog | 中 | 2 |
| 8 | **Drawer** `drawer` | 297 | — | 弹簧、退场、拖拽、派生值、模糊、背景模糊、缩放、关键帧、浮层 | Sheet | 高 | 3 |
| 9 | **Bottom sheet** `bottom-sheet` | 456 | — | 弹簧、退场、拖拽、派生值、裁剪、浮层 | Sheet | 中 | 3 |
| 10 | **Accordion** `accordion` | 74 | — | 弹簧、模糊、旋转 | Accordion | 低 | 1 |
| 11 | **Expandable card** `expandable-card` | 151 | — | 弹簧、退场、派生值、模糊、旋转、裁剪 | Collapsible | 低 | 2 |
| 12 | **Expandable text** `expandable-text` | 187 | — | 派生值、模糊、渐变遮罩、渐变 | Collapsible | 中 | 2 |
| 13 | **Scroll area** `scroll-area` | 276 | — | 拖拽、渐变遮罩、渐变 | Scrollable | 高 | 2 |
| 14 | **Resizable panels** `resizable-panels` | 416 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放 | Resizable | 高 | 3.5 |
| 15 | **Floating button group** `floating-button-group` | 478 | tooltip | 弹簧、退场、拖拽、派生值、模糊、缩放、关键帧、浮层 | 自写 | 中 | 4.5 |
| 16 | **Expanding button group** `expanding-button-group` | 411 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪、SVG/路径、关键帧 | 自写 | 中 | 4.5 |
| 17 | **Toast** `toast` | 255 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、SVG/路径 | Notification | 中 | 2.5 |

### P4 复杂输入（28 个，约 114.5 人日）

选择器、日期、滑块、富文本，交互状态最多。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Select** `select` | 125 | — | 退场、模糊、背景模糊、缩放、旋转、关键帧、浮层 | Select | 中 | 2 |
| 2 | **Combobox** `combobox` | 315 | — | 弹簧、退场、派生值、模糊、缩放、旋转 | Combobox | 低 | 2.5 |
| 3 | **Multi-select** `multi-select` | 176 | — | 弹簧、退场、拖拽、模糊、缩放、旋转、SVG/路径 | Combobox | 中 | 2.5 |
| 4 | **Morph select** `morph-select` | 549 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放、旋转、裁剪 | Select | 高 | 4.5 |
| 5 | **Tag input** `tag-input` | 184 | — | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、裁剪 | Tag | 中 | 2.5 |
| 6 | **Chip group** `chip-group` | 294 | — | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、SVG/路径 | Tag | 中 | 3 |
| 7 | **Number field** `number-field` | 548 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪、渐变遮罩、渐变 | NumberInput | 高 | 4 |
| 8 | **Scrub input** `scrub-input` | 603 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、SVG/路径、浮层 | 自写 | 高 | 5 |
| 9 | **Money input** `money-input` | 640 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、旋转、裁剪、渐变遮罩、渐变 | 自写 | 高 | 5.5 |
| 10 | **Phone input** `phone-input` | 795 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、旋转、裁剪 | 自写 | 高 | 6 |
| 11 | **Slider** `slider` | 450 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪、渐变遮罩、渐变 | Slider | 高 | 3.5 |
| 12 | **Range histogram slider** `range-histogram-slider` | 311 | — | 弹簧、拖拽、派生值、缩放、裁剪 | Slider | 中 | 2.5 |
| 13 | **Ruler slider** `ruler-slider` | 255 | — | 弹簧、退场、拖拽、派生值、渐变遮罩、渐变 | Slider | 高 | 2.5 |
| 14 | **Rating** `rating` | 326 | — | 弹簧、退场、拖拽、派生值、错层、模糊、缩放、裁剪 | Rating | 中 | 3 |
| 15 | **Calendar** `calendar` | 395 | — | 弹簧、退场、派生值、缩放 | Calendar | 中 | 2.5 |
| 16 | **Date picker** `date-picker` | 560 | calendar | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、旋转 | DatePicker | 高 | 4 |
| 17 | **Date range picker** `date-range-picker` | 885 | — | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、裁剪 | DatePicker | 高 | 5 |
| 18 | **Time picker** `time-picker` | 129 | — | 弹簧、退场、拖拽、模糊、缩放、旋转 | TimeField | 中 | 2 |
| 19 | **Color picker** `color-picker` | 728 | text-morph | 弹簧、退场、形变/共享布局、拖拽、派生值、错层、模糊、缩放、裁剪、渐变遮罩、渐变 | ColorPicker | 高 | 5.5 |
| 20 | **Inline edit** `inline-edit` | 433 | — | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、旋转、裁剪、SVG/路径、关键帧 | 自写 | 中 | 5 |
| 21 | **Expanding search** `expanding-search` | 387 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放 | 自写 | 高 | 4.5 |
| 22 | **Password strength** `password-strength` | 384 | — | 弹簧、退场、派生值、错层、模糊、缩放、裁剪、SVG/路径、关键帧 | 自写 | 中 | 4 |
| 23 | **Mention input** `mention-input` | 656 | — | 弹簧、退场、拖拽、派生值、缩放、裁剪 | 自写 | 高 | 5 |
| 24 | **Shortcut recorder** `shortcut-recorder` | 598 | — | 弹簧、退场、形变/共享布局、错层、模糊、缩放、裁剪、关键帧 | 自写 | 高 | 5 |
| 25 | **File dropzone** `file-dropzone` | 557 | — | 弹簧、退场、派生值、错层、模糊、缩放、旋转、裁剪、渐变、SVG/路径、关键帧 | Attachment | 中 | 4 |
| 26 | **Signature pad** `signature-pad` | 630 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放、裁剪、渐变、SVG/路径、画布 | 自写 | 高 | 6.5 |
| 27 | **Billing toggle** `billing-toggle` | 448 | animated-counter | 弹簧、退场、派生值、错层、模糊、缩放、裁剪、渐变遮罩、渐变、进入视口 | 自写 | 中 | 4.5 |
| 28 | **Rich text editor** `rich-text-editor` | 1767 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪 | Editor | 高 | 8 |

**注意**：rich-text-editor（1,767 行）单独排期，建议基于 GPUI Kit 的 Editor/Input 能力实现，不要从零写编辑器；date-range-picker 依赖 calendar，calendar 先做。

### P5 手势与反馈（10 个，约 40.5 人日）

拖拽、长按、滑动等手势驱动的动效。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Hold to confirm** `hold-to-confirm` | 229 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪、SVG/路径 | 自写 | 中 | 3.5 |
| 2 | **Swipe actions** `swipe-actions` | 421 | — | 弹簧、退场、拖拽、派生值、缩放、关键帧、浮层 | 自写 | 中 | 4 |
| 3 | **Reactions** `reactions` | 334 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、错层、模糊、缩放、裁剪、浮层 | 自写 | 高 | 4.5 |
| 4 | **Confirm morph** `confirm-morph` | 591 | — | 弹簧、退场、派生值、错层、模糊、缩放、旋转、裁剪、SVG/路径、关键帧 | 自写 | 中 | 5 |
| 5 | **Stepper** `stepper` | 260 | — | 弹簧、退场、派生值、错层、模糊、缩放、裁剪、SVG/路径 | Stepper | 低 | 2.5 |
| 6 | **Countdown** `countdown` | 267 | — | 弹簧、退场、派生值、错层、模糊、缩放、裁剪、渐变遮罩、渐变、关键帧、进入视口 | 自写 | 中 | 3.5 |
| 7 | **Usage meter** `usage-meter` | 401 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、进入视口 | 自写 | 高 | 4.5 |
| 8 | **Onboarding checklist** `onboarding-checklist` | 420 | — | 弹簧、退场、模糊、缩放、旋转、裁剪、渐变、SVG/路径、关键帧 | 自写 | 中 | 4 |
| 9 | **Announcement bar** `announcement-bar` | 343 | — | 弹簧、退场、派生值、模糊、旋转、SVG/路径 | 自写 | 低 | 3.5 |
| 10 | **Cookie consent** `cookie-consent` | 689 | button、switch | 弹簧、退场、拖拽、派生值、模糊、缩放、旋转、裁剪、关键帧 | 自写 | 高 | 5.5 |

### P6 数据展示与图表（28 个，约 104.5 人日）

列表、表格、树和 11 种图表，大量路径绘制。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Card** `card` | 249 | — | 弹簧、退场、形变/共享布局、错层、模糊、背景模糊、缩放、裁剪、浮层 | GroupBox | 高 | 3 |
| 2 | **Metric card** `metric-card` | 172 | animated-counter | 弹簧、退场、派生值、错层、模糊、缩放、裁剪、渐变遮罩、渐变、进入视口 | 自写 | 中 | 3 |
| 3 | **Empty state** `empty-state` | 101 | — | 弹簧、退场、派生值、模糊、缩放、关键帧 | Empty | 低 | 1.5 |
| 4 | **Tree view** `tree-view` | 226 | — | 弹簧、退场、形变/共享布局、错层、模糊、缩放、旋转 | Tree | 中 | 2.5 |
| 5 | **Tree table** `tree-table` | 638 | checkbox | 弹簧、退场、形变/共享布局、缩放、旋转、裁剪、SVG/路径、关键帧 | DataTable | 高 | 4 |
| 6 | **Sortable data table** `sortable-data-table` | 430 | — | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、渐变、SVG/路径、关键帧 | DataTable | 中 | 4 |
| 7 | **Filter toolbar** `filter-toolbar` | 531 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放、裁剪 | 自写 | 高 | 5.5 |
| 8 | **Reorderable list** `reorderable-list` | 97 | — | 弹簧、退场、拖拽、派生值、模糊、缩放 | List | 中 | 2 |
| 9 | **Timeline** `timeline` | 329 | — | 弹簧、退场、模糊、缩放、旋转、裁剪、渐变遮罩、渐变 | 自写 | 中 | 3.5 |
| 10 | **Code block** `code-block` | 395 | copy-button | 弹簧、退场、派生值、模糊、缩放、旋转、SVG/路径 | Editor | 中 | 3 |
| 11 | **JSON viewer** `json-viewer` | 621 | — | 弹簧、退场、形变/共享布局、派生值、缩放、旋转、裁剪、渐变、SVG/路径 | Tree | 高 | 4.5 |
| 12 | **Image compare** `image-compare` | 303 | — | 弹簧、形变/共享布局、拖拽、派生值、模糊、背景模糊、旋转、裁剪 | 自写 | 高 | 4.5 |
| 13 | **Carousel** `carousel` | 389 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、进入视口 | Carousel | 中 | 3 |
| 14 | **Card stack** `card-stack` | 435 | — | 弹簧、退场、拖拽、派生值、模糊、缩放、裁剪 | 自写 | 中 | 4 |
| 15 | **Chat thread** `chat-thread` | 942 | — | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、裁剪、关键帧 | Message | 高 | 5.5 |
| 16 | **Comment thread** `comment-thread` | 788 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、错层、模糊、缩放、旋转 | Message | 高 | 5 |
| 17 | **Sparkline** `sparkline` | 286 | — | 弹簧、退场、拖拽、派生值、模糊、裁剪、SVG/路径、进入视口 | Chart | 中 | 3 |
| 18 | **Gauge** `gauge` | 128 | — | 弹簧、退场、派生值、模糊、SVG/路径、进入视口 | 自写 | 低 | 2.5 |
| 19 | **Bar chart** `bar-chart` | 443 | — | 弹簧、退场、拖拽、派生值、错层、模糊、缩放、裁剪、SVG/路径、进入视口 | Chart | 中 | 3.5 |
| 20 | **Line chart** `line-chart` | 494 | — | 弹簧、退场、拖拽、派生值、缩放、裁剪、渐变、SVG/路径、关键帧、进入视口 | Chart | 高 | 4 |
| 21 | **Donut chart** `donut-chart` | 474 | — | 弹簧、退场、拖拽、派生值、错层、缩放、裁剪、SVG/路径、进入视口 | Chart | 中 | 3.5 |
| 22 | **Streamgraph** `streamgraph` | 453 | — | 弹簧、拖拽、派生值、缩放、裁剪、SVG/路径、进入视口 | 自写 | 中 | 4 |
| 23 | **Brush chart** `brush-chart` | 528 | — | 弹簧、拖拽、派生值、缩放、裁剪、SVG/路径、进入视口 | 自写 | 高 | 4.5 |
| 24 | **Ridgeline** `ridgeline` | 413 | — | 弹簧、拖拽、派生值、缩放、裁剪、SVG/路径、关键帧、进入视口 | 自写 | 中 | 4 |
| 25 | **Treemap** `treemap` | 392 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放、裁剪、进入视口 | 自写 | 高 | 5 |
| 26 | **Waffle chart** `waffle-chart` | 355 | — | 弹簧、形变/共享布局、拖拽、派生值、错层、缩放、裁剪、进入视口 | 自写 | 高 | 4.5 |
| 27 | **Slope chart** `slope-chart` | 307 | — | 弹簧、退场、拖拽、派生值、缩放、裁剪、SVG/路径、进入视口 | 自写 | 中 | 3.5 |
| 28 | **Activity heatmap** `activity-heatmap` | 499 | — | 弹簧、退场、派生值、错层、模糊、缩放、裁剪、进入视口 | 自写 | 中 | 4 |

**注意**：11 个图表共用一个 `arc-ui::chart` 底座（坐标轴、比例尺、tooltip、进入动画），先抽底座再逐个写；数据量大的表格/树用 GPUI Kit 的 VirtualList。

### P7 区块（只做桌面端用得上的）（8 个，约 40 人日）

由前面的组件组合而成。

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Command palette** `command-palette` | 326 | — | 弹簧、退场、形变/共享布局、拖拽、派生值、模糊、缩放 | Command | 高 | 3.5 |
| 2 | **Notification center** `notification-center` | 495 | avatar | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、旋转、关键帧、浮层 | Notification | 高 | 4 |
| 3 | **File upload** `file-upload` | 319 | — | 弹簧、退场、派生值、模糊、缩放、裁剪、SVG/路径 | Attachment | 低 | 2.5 |
| 4 | **OTP input** `otp-input` | 203 | — | 弹簧、退场、派生值、错层、模糊、缩放、裁剪 | OtpInput | 低 | 2 |
| 5 | **Empty states** `empty-states` | 880 | button | 弹簧、退场、形变/共享布局、拖拽、派生值、错层、模糊、缩放、旋转、裁剪、SVG/路径、关键帧 | Empty | 高 | 6 |
| 6 | **Page header** `page-header` | 1486 | animated-counter、avatar、avatar-group、badge、button、progress | 弹簧、退场、形变/共享布局、拖拽、派生值、错层、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、关键帧、进入视口、浮层 | 自写 | 高 | 10.5 |
| 7 | **Comparison table** `comparison-table` | 364 | — | 弹簧、退场、形变/共享布局、模糊、背景模糊、缩放、SVG/路径、进入视口 | 自写 | 高 | 4.5 |
| 8 | **Changelog feed** `changelog-feed` | 810 | copy-button | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、旋转、渐变遮罩、渐变、SVG/路径 | 自写 | 高 | 7 |

### P8 官网营销类区块（可选，不建议做）（14 个，约 102 人日）

落地页用的，桌面端基本用不上。以下组件，在 https://uiarc.dev/components 都有成品可以参考复现

| # | 组件 | 行数 | 依赖 | 动效能力 | 参考 GPUI Kit | 难度 | 人日 |
|---|---|---|---|---|---|---|---|
| 1 | **Hero section** `hero-section` | 2873 | avatar、button、copy-button、line-chart、segmented-control、sparkline | 弹簧、退场、形变/共享布局、拖拽、派生值、错层、模糊、背景模糊、缩放、旋转、裁剪、渐变遮罩、渐变、SVG/路径、画布、关键帧、进入视口 | 自写 | 高 | 18 |
| 2 | **Site header** `site-header` | 842 | segmented-control | 弹簧、退场、形变/共享布局、拖拽、错层、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、SVG/路径 | 自写 | 高 | 7.5 |
| 3 | **Site footer** `site-footer` | 604 | button、segmented-control | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、SVG/路径、关键帧、进入视口 | 自写 | 高 | 6 |
| 4 | **Logo marquee** `logo-marquee` | 439 | button | 弹簧、退场、派生值、缩放、旋转、裁剪、渐变遮罩、渐变、关键帧 | 自写 | 中 | 4 |
| 5 | **CTA section** `cta-section` | 748 | button、segmented-control | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、关键帧、进入视口 | 自写 | 高 | 6.5 |
| 6 | **FAQ section** `faq-section` | 473 | search-field、segmented-control | 弹簧、退场、形变/共享布局、模糊、缩放、旋转、渐变遮罩、渐变 | 自写 | 高 | 5 |
| 7 | **Contact section** `contact-section` | 1447 | avatar、button、copy-button、input、segmented-control、textarea | 弹簧、退场、形变/共享布局、派生值、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、SVG/路径、关键帧 | 自写 | 高 | 10 |
| 8 | **Blog grid** `blog-grid` | 483 | — | 弹簧、退场、形变/共享布局、派生值、缩放 | 自写 | 高 | 4 |
| 9 | **Stats band** `stats-band` | 561 | segmented-control | 弹簧、形变/共享布局、派生值、错层、缩放、裁剪、渐变遮罩、渐变、SVG/路径、进入视口 | 自写 | 高 | 5.5 |
| 10 | **Newsletter signup** `newsletter-signup` | 1008 | animated-counter、segmented-control、switch | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、SVG/路径、关键帧、进入视口 | 自写 | 高 | 8 |
| 11 | **Plan comparison** `plan-comparison` | 552 | button、segmented-control、switch | 弹簧、退场、形变/共享布局、派生值、缩放、旋转、裁剪、渐变遮罩、渐变、关键帧 | 自写 | 高 | 5.5 |
| 12 | **Sign up form** `signup-form` | 762 | button、checkbox、input、password-field | 弹簧、退场、派生值、模糊、缩放、旋转、裁剪、SVG/路径、关键帧 | 自写 | 中 | 5.5 |
| 13 | **Sign in** `sign-in` | 1157 | avatar、button、input、otp-input | 弹簧、退场、形变/共享布局、派生值、错层、模糊、缩放、旋转、裁剪、SVG/路径、关键帧 | 自写 | 高 | 8.5 |
| 14 | **Centered login** `login-centered` | 1018 | button、input、otp-input | 弹簧、退场、拖拽、派生值、错层、模糊、缩放、旋转、裁剪、渐变遮罩、渐变、SVG/路径、关键帧 | 自写 | 高 | 8 |

这 14 个是网站落地页区块（首屏、页头页脚、定价、订阅表单等），桌面端用不上，建议不做，需要时再拿已完成的组件拼。

## 6. 排期汇总（粗估）

| 阶段 | 内容 | 人日 |
|---|---|---|
| P0 | 基建：tokens、arc-motion 12 项、gallery、对照工具、Transform/Blur 结论 | 15–25 |
| P1 | 样板组件（4 个） | 10.5 |
| P2 | 基础动作与轻量输入（34 个） | 76.5 |
| P3 | 浮层与展开（17 个） | 42.5 |
| P4 | 复杂输入（28 个） | 114.5 |
| P5 | 手势与反馈（10 个） | 40.5 |
| P6 | 数据展示与图表（28 个） | 104.5 |
| P7 | 区块（只做桌面端用得上的）（8 个） | 40 |
| P8 | 官网营销类区块（可选，不建议做）（14 个） | 102 |

不含 P8，合计约 **449 人日**（P0 取中值 20）。如果 Transform 要改 GPUI 着色器，P0 再加 10–20 人日。估算按行数和动效复杂度推算，不是承诺；建议做完 P1 后用真实耗时重新校准。

建议节奏：P0 + P1 完成后做一次评审（效果是否满意、Transform/Blur 方案是否接受），再决定是否继续全量；P2–P3 完成后已经能覆盖 DeepAgent 桌面端的大部分界面。

## 7. 接入 DeepAgent 桌面端的优先顺序

按桌面端现有界面最常用的部件排，P2/P3 一边写一边接：

1. 按钮、输入框、开关、复选框、分段控件 → 设置页、输入框区域
2. Tooltip、Popover、下拉菜单、右键菜单、Dialog、Sheet → 全局浮层
3. Toast stack、通知中心 → 运行结果、审批提醒
4. Tabs、Accordion、可展开卡片、Scroll area、可调面板 → 会话侧栏、工作区布局
5. Tree view、数据表、代码块、JSON 查看器 → 文件树、工具调用结果
6. Command palette → 全局命令面板

## 8. 风险与对策

| 风险 | 影响 | 对策 |
|---|---|---|
| 普通元素无缩放/旋转 | 约 120 个条目的按压、弹出效果 | P0 第一周验证；不行则 fork gpui 加变换，或统一降级 |
| 无通用模糊 | 约 109 个条目的文字交叉淡入、背景模糊 | 着色器验证；不行降级为透明度 + 位移 |
| GPUI Kit 未到 1.0 | 升级有破坏性改动 | 锁 `=0.11.0`，升级单独排期，有 UI 测试兜底 |
| layoutId 共享布局自研 | Tabs、Segmented、Toast stack 等 | P1 用 Tabs 验证，做成通用能力 |
| 动画曲线与 Motion 不一致 | “手感”差 | 弹簧/缓动按 Motion 源码公式实现，逐帧对比单测 |
| 工作量大 | 全量需数月 | 分阶段评审，P8 不做，GPUI Kit 已有的组件只换皮 |

## 附：每次交给编码代理（Codex 等）的任务模板

```
任务：在 arc 仓库中移植 Arc 组件 <名称> 到 crates/arc-ui/src/<分类>/<名称>.rs
参考源码：vendor/arc-library/registry/components/<名称>/（tsx + module.css）
要求：
- 按《Arc 动效 Rust 重写执行方案》第 4 节 9 个步骤执行
- 先输出 props/状态/动画三张表，再写代码
- 颜色、尺寸、动效参数只能取 arc-tokens
- 动效只能用 arc-motion / gpui_kit::base 提供的能力，缺能力先报告，不要临时硬写
- 在 apps/arc-gallery 增加 story，跑 arc-ref 对照，附比对结果
- 文件头保留 Arc MIT 署名
完成标准：第 4 节 Definition of Done 全部满足
```
