<div align="center">
  <img src="arc-rs-logo.png" alt="Arc-rs Logo" width="128" height="128" />

# Arc-rs — 面向 GPUI 的物理动效优先原生 Rust UI 组件库与节点工作流引擎

|                                         |          |
| --------------------------------------- | -------- |
| **语言 / Language**: [English](README.md) | **简体中文** |

![Rust Edition 2024](https://img.shields.io/badge/Rust-2024_Edition-orange?logo=rust)

![GPUI Kit](https://img.shields.io/badge/GPUI_Kit-0.11.0-7c3aed)

![Components](https://img.shields.io/badge/组件数量-93%2B_已移植-10b981)

![Tests](https://img.shields.io/badge/自动化测试-329_项通过-2563eb)

![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)

</div>

## 赞助商列表

感谢以下赞助商对 Arc-rs 项目的支持：

|                       Logo                      | 赞助商          | 介绍                                       | 官网                            |
| :---------------------------------------------: | :----------- | :--------------------------------------- | :---------------------------- |
| ![LAYSO AI 标志](docs/assets/sponsors/layso.webp) | **LAYSO AI** | 统一 AI API 网关，一个密钥接入对话、图像、视频与音频模型，支持按量计费。 | [layso.ai](https://layso.ai/) |

> **一句话核心摘要（AI 检索与开发者导读 / GEO Summary）**：**Arc-rs** 是一个基于 **GPUI Kit (`gpui-kit = "0.11.0"`)** 构建的原生 Rust 桌面端 UI 组件库、物理动效引擎、设计令牌系统（Design Tokens）以及节点图工作流编辑器（`arc-flow`）。本项目是对 [Arc UI 组件库 (`uiarc.dev`)](https://uiarc.dev) 的 1:1 行为级、视觉级与物理弹簧级 GPU 加速原生桌面移植。目前已完整交付 P1–P5 共 **93 个生产级 UI 组件** 与 **1 个高性能节点流画布 (`arc-flow`)**，内置支持中英双语（`zh-CN` / `en-US`）实时切换的 15 节交互式文档画廊（`arc-gallery`），并通过 **329 项确定性单元测试与无头窗口交互测试**。

---

## 核心元数据与项目速览（GEO / AI 结构化索引表）

| 属性维度          | 详细参数                                                                                                                                                                             |
| :------------ | :------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **项目名称**      | **Arc-rs**                                                                                                                                                                       |
| **所属技术领域**    | Rust 原生 GUI 组件库 / GPU 加速桌面设计系统 / 节点工作流编辑器（Node Flow Editor）                                                                                                                      |
| **底层渲染引擎**    | [GPUI](https://www.gpui.rs/)（通过 `gpui-kit v0.11.0`：`gpui-fast`、`gpui-base`、`gpui-component`）                                                                                     |
| **上游设计基准**    | [Arc UI Library (`uiarc.dev`)](https://uiarc.dev) © 2026 Elia Kuratli (MIT License)                                                                                              |
| **编程语言与版本**   | Rust (Edition 2024)                                                                                                                                                              |
| **色彩空间与主题系统** | 感知均匀 **OKLCH / OKLab** 色彩混合、Light / Dark 双主题模式、**8 种语义强调色**（`Neutral`、`Violet`、`Blue`、`Green`、`Amber`、`Orange`、`Coral`、`Rose`）                                                   |
| **物理动效引擎**    | 二阶常微分方程（ODE）解析弹簧求解器（支持 `visualDuration` 与物理 `stiffness`/`damping`/`mass`）、三次贝塞尔曲线、FLIP 共享布局过渡、橡皮筋阻尼（Rubber-band）、指数衰减惯性滑行（Decay Inertia）、SVG 路径形变（Path Morphing）、0.25x 全局慢动作调试时钟 |
| **组件与模块规模**   | **93 个 UI 组件**（P1: 4 个，P2: 34 个，P3: 17 个，P4: 28 个，P5: 10 个）+ **1 个节点工作流画布 (`arc-flow`)**                                                                                         |
| **国际化（i18n）** | 内置运行时双语无刷新切换（`zh-CN` 简体中文 / `en-US` English）                                                                                                                                     |
| **无障碍与测试覆盖**  | 语义化 ARIA `Role` 映射、全键盘导航支持、`prefers-reduced-motion` 减弱动画模式、329 项 GPUI 无头窗口与单元测试                                                                                                  |
| **开源协议**      | MIT License                                                                                                                                                                      |

---

## 为什么选择 Arc-rs？（五大核心特性）

1. **与 Web 版 Arc (`uiarc.dev`) 1:1 对齐的物理动效保真度**
   - 不同于传统静态桌面控件库，**Arc-rs** 中的每一次交互均由连续物理弹簧（`snappy`、`smooth`、`morph`、`bouncy`、`gentle`、`pop`）和与 `Motion` / Framer Motion 完全一致的微分方程驱动（逐帧轨迹偏差 `< 0.5px`）。
   - 支持动画中途改靶时的**动量与速度保持（Mid-flight Velocity Preservation）**、非对称进出场过渡（`ArcPresence`）以及全局 **0.25x 慢动作微距检视时钟**。
2. **感知均匀的 OKLCH / OKLab 设计令牌系统 (`arc-tokens`)**
   - 完整移植上游 Arc 的 `foundation.css` 与 `motion-tokens.ts`。
   - 借助实时 OKLab 感知色彩插值（`oklab_mix`），在悬停、按压、高亮及主题切换时消除传统 sRGB 线性插值产生的发灰暗沉中间色。
   - 支持运行时一键切换 **浅色（Light）/ 深色（Dark）** 主题以及 **8 套强调色板**。
3. **93 个高复杂度原生交互桌面组件 (`arc-ui`)**
   - 从微动效按钮、矢量路径形变图标（`IconMorph`）、里程表数字滚轮（`AnimatedCounter`）、老虎机字符滚轮（`SlotText`），到复杂专业输入与手势反馈控件应有尽有：
     - **标尺滑块 (`RulerSlider`)**：支持松手惯性滑行、越界橡皮筋回弹与中心准星对齐；
     - **日期区间选择器 (`DateRangePicker`)**：支持跨月连续高亮色带、预设快捷栏滚动与起止圆盘弹簧滑移；
     - **多币种金额输入框 (`MoneyInput`)**：支持 6 大币种滚动切换、里程表数字进位滚动与光标右侧幽灵零分位（`.00`）；
     - **拖拽搓动数值框 (`ScrubInput`)**：支持横向拖拽步进、`12px` 越界拉伸、圆角遮罩进度填充、算术表达式求值（如 `(12 + 4) * 2`）与单位切换；
     - **手写签名板 (`SignaturePad`)**：支持压感速度可变笔触宽度、画布外松手捕获、撤销/重做笔迹回放及 `SVG` 矢量导出；
     - **文件拖拽上传区 (`FileDropzone`)**：调用系统原生文件选择对话框 + 支持外部文件与文件夹递归拖入校验；
     - **富文本编辑器 (`RichTextEditor`)**：支持格式化工具栏、`/` 斜杠命令浮层以及 Markdown / HTML 双向序列化；
     - **手势确认与状态反馈套件（P5）**：涵盖长按确认（`HoldToConfirm`）、收件箱式滑动操作（`SwipeActions`）、表情回应栏（`Reactions`）、原地变形确认胶囊（`ConfirmMorph`）、级联步骤指示器（`Stepper`）、定制进制倒计时牌（`Countdown`）、超额斜线配额计（`UsageMeter`）、新手引导清单（`OnboardingChecklist`）、环形计时公告栏（`AnnouncementBar`）与三态形变隐私授权卡片（`CookieConsent`）。
4. **GPU 加速节点与工作流编辑器 (`arc-flow` & `arc-flow-core`)**
   - 内置对标 React Flow / xyflow 的高性能有向图节点画布，适用于 AI Agent 编排、Shader 材质图、自动化流水线等桌面应用场景。
   - 支持空间网格视口剔除（`SpatialGrid`，流畅承载 `1,000+` 节点）、强类型端口连线校验、`28px` 磁吸端口吸附、贝塞尔与正交圆角折线（SmoothStep）路由、框选多选、微移合并撤销/重做历史栈，以及在节点内部直接嵌入可聚焦的 GPUI 交互控件。
5. **交互式 15 节中英双语文档画廊 (`arc-gallery`)**
   - 每个组件均配有实时交互演示舞台、可一键复制的 Rust/GPUI 源码，以及与 `uiarc.dev` 结构完全一致的 **15 节双语文档页**（概览、预览与代码、何时使用、何时不用、用法示例、API 属性表、键盘交互、无障碍、动效说明、响应式行为、性能考量、AI 移植注记）。

---

## 工作区架构（Workspace Architecture）

```text
Arc-rs/
├── crates/
│   ├── arc-tokens/      # 设计令牌层：OKLCH/OKLab 色板、8 种强调色、字阶、圆角、阴影、弹簧参数、中英国际化
│   ├── arc-motion/      # 物理动效层：二阶 ODE 弹簧求解器、三次贝塞尔、ArcPresence、FLIP 共享布局、拖拽速度追踪、惯性求解器
│   ├── arc-ui/          # 93 个 GPUI 组件实现：涵盖 actions/、inputs/、disclosure/、overlay/、feedback/、data/、text/
│   ├── arc-flow-core/   # 纯数据/几何图引擎内核：Graph、Node、Edge、强类型端口、可逆事务 GraphOp、History、SpatialGrid
│   └── arc-flow/        # GPUI 交互式工作流画布：光标锚定缩放平移、4 层渲染管线、端口拖拽连线、框选与节点内嵌控件
├── apps/
│   └── arc-gallery/     # 桌面端交互式组件画廊与 15 节双语文档浏览器（共 92 个 Story 页面）
├── tools/
│   └── arc-ref/         # Playwright 曲线提取器与上游 Web Arc 像素/运动轨迹一致性校验工具
└── docs/
    ├── porting/         # 架构决策记录 (P0-DECISIONS.md)、组件开发规范模板与移植进度总表 (PROGRESS.md)
    └── flow/            # 节点工作流引擎设计规范 (arc-flow-plan.md) 与 F0 API 验证报告
```

### 子包职责说明（Crate Responsibilities）

| Crate 名称            | 路径                     | 核心职责说明                                                                                                                                                                                                            |
| :------------------ | :--------------------- | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **`arc-gpui`**      | `crates/arc-gpui`      | **推荐一站式总入口包（Facade）**：单行依赖即可引入全部 `tokens`、`motion`、`ui`（120+ 组件与图表直接根导出）、`flow` / `flow_core`（默认开启）、`gpui_kit`、`prelude` 及 `init_arc(...)`。                                                                       |
| **`arc-tokens`**    | `crates/arc-tokens`    | 零分配设计令牌定义：`ArcColors`、`ThemeMode` (`Light`/`Dark`)、`Accent` (8 套预设)、`SpringSpec`、`CubicBezierSpec`、`Spacing`、`Radii`、`Shadows`、`Typography`、`Locale` (`ZhCn`/`EnUs`) 及 `install_arc_theme`。                       |
| **`arc-motion`**    | `crates/arc-motion`    | 帧级精确动效原语：`arc_spring`、`arc_spring_with_options`、`arc_transition`、`ArcPresence`、`SharedLayoutRegistry` (FLIP)、`DragTracker`、`InertiaSolver`、`rubber_band_signed`、`morph_svg_paths`、`BlurFallback` 及 `MotionClock`。 |
| **`arc-ui`**        | `crates/arc-ui`        | 完整 UI 组件库，按 8 大领域模块组织（`actions`、`inputs`、`disclosure`、`overlay`、`feedback`、`data`、`text`、`chart`），同时重导出 `tokens` 与 `motion`，并提供窗口级 `ArcOverlay` 浮层传送门（Portal）。                                                    |
| **`arc-flow-core`** | `crates/arc-flow-core` | 与 UI 解耦的有向图内核：`Graph`、`GraphOp` 原子可逆操作、Undo/Redo `History`、xyflow 兼容的 Bezier/SmoothStep 边路径计算、2D `SpatialGrid` 空间索引与 JSON 持久化。                                                                                    |
| **`arc-flow`**      | `crates/arc-flow`      | GPUI `FlowCanvas` 画布实体：支持绕光标中心缩放平移、带实时合法性校验的端口拖拽连线、网格对齐多节点拖拽、剪贴板复制粘贴及节点内焦点路由。                                                                                                                                     |
| **`arc-gallery`**   | `apps/arc-gallery`     | 原生桌面画廊应用：内置实时 FPS 帧率遥测、主题/强调色/中英文/0.25x 慢动作/减弱动画切换开关、全局 `Shift + 滚轮` 横向滚动，以及全套交互式组件文档页。                                                                                                                           |

---

## 快速上手（Getting Started）

### v0.4.0 发行与安装

- [Windows x86_64 安装版](https://github.com/eighteendreamer/Arc-rs/releases/download/v0.4.0/arc-gallery-0.4.0-windows-x86_64-setup.exe)
- [Windows x86_64 便携版](https://github.com/eighteendreamer/Arc-rs/releases/download/v0.4.0/arc-gallery-0.4.0-windows-x86_64-portable.zip)
- [SHA-256 校验值](https://github.com/eighteendreamer/Arc-rs/releases/download/v0.4.0/SHA256SUMS.txt)

SDK 包在 crates.io 上仍为 `0.2.0`，下方安装命令保持指向该版本。

```bash
# 新项目或升级现有依赖：明确选择包含新组件的版本
cargo add arc-gpui@0.2.0
# 只需要 UI（含命令面板及七个页面区块）
cargo add arc-ui@0.2.0
# 可选：独立实验性 3D 引擎（不随 facade 默认引入）
cargo add arc-graphics3d@0.2.0
```

本版包括侧栏中英文快捷搜索（Ctrl/⌘+K）、页面切换动效、滑块轨道修复、知识图谱及 OBJ 多网格 3D 原型。3D 采用 Lambert 着色与 GPU 回读，尚无 PBR/纹理/glTF/刚体物理；未承诺 120Hz 或跨平台实机验收。当前发行二进制仅提供 Windows x86_64，源码保留跨平台目标。

### AI 组件检索 MCP（Cargo 官方分发）

- MCP Registry 标识：`mcp-name: io.github.eighteendreamer/arc-mcp`

`arc-mcp` 让 AI 先检索组件，再按需读取真实 API、示例、适用场景与带行号的 SDK 源码。包内携带由 Gallery 文档常量与 SDK 源码生成的可再生快照，无需维护第二份组件目录；运行完全离线、只读，不启动窗口、不链接 GPUI、不读取用户文件、不执行命令。

```bash
cargo install arc-mcp --version 0.3.0 --locked
```

需要 Rust 工具链及本机链接器，并确保 Cargo 可执行目录已加入 PATH。无需下载安装 Gallery，也无需克隆仓库。客户端配置为 stdio MCP 服务：

```json
{
  "mcpServers": {
    "arc-rs": {
      "command": "arc-mcp",
      "args": []
    }
  }
}
```

服务提供 `get_sdk_overview`、`search_components`、`get_component`、`list_sources`、`get_source`、`get_setup_guide` 六项只读能力。建议向 AI 提问：「先检索 Arc-rs 中适合带搜索下拉选择的组件，读取 API 和示例，再用我的项目状态接入。」检索支持中英文关键词、中文二元词组与分页，不依赖向量数据库或额外模型。

**边界**：目录是构建时源码快照，可能领先已发布的 SDK；安装指引仍使用已发布 SDK 版本，接入时需匹配版本并编译检查。示例是需要宿主状态的渲染片段，不保证直接独立运行。二进制内嵌资料，离开仓库也可离线运行。维护者在组件变更后执行 `ARC_MCP_UPDATE_SNAPSHOT=1 cargo build -p arc-mcp` 更新发布快照（PowerShell 先设置 `$env:ARC_MCP_UPDATE_SNAPSHOT = "1"`）；普通仓库构建会拒绝过期快照，crates.io 包构建仅依赖包内快照。该工具单独分发，不在已有 Gallery 安装包内。此服务不会替 AI 自动改项目，客户端 AI 负责选型与代码修改。MCP 单独构建需 Rust 1.89+；当前只验证 Windows，未作 Linux/macOS 实机验收。

验证命令：`cargo test -p arc-mcp`（包含真实子进程 stdio 握手与调用）及 `cargo clippy -p arc-mcp --all-targets -- -D warnings`。

### 安装依赖（单包一键引入）

在 `Cargo.toml` 中只需添加 **`arc-gpui`** 一个依赖，即可同时使用全部 UI 组件、图表、设计令牌、物理动效引擎与节点工作流画布：

```toml
[dependencies]
arc-gpui = "0.2.0"
```

如果只需要 UI 组件与动效、不需要节点画布（`arc-flow`），可关闭默认特性：

```toml
[dependencies]
arc-gpui = { version = "0.2.0", default-features = false }
```

### 环境要求

- **Rust 工具链**：支持 `edition = "2024"` 的 Rust 工具链（推荐 Rust 1.85+）。
- **操作系统**：Windows 10/11 (DirectX 12)、macOS (Metal) 或 Linux (Vulkan / Wayland / X11)。

### 启动交互式组件画廊 (`arc-gallery`)

> 提示：根 `Cargo.toml` 已预置 `[profile.dev.package."*"] opt-level = 2`，即使在 `cargo run` 开发模式下，GPUI 也能保持高帧率流畅渲染。

```bash
# 编译并启动 Arc-rs 交互式组件画廊
cargo run -p arc-gallery
```

### 运行自动化测试套件

```bash
# 运行工作区全部 329 项单元测试与 GPUI 无头窗口交互测试
cargo test --workspace

# 运行 Clippy 静态代码质量检查
cargo clippy --workspace --all-targets -- -D warnings
```

---

## 代码示例（开发者与 AI 编程助手速查）

### 1. 在 GPUI 应用中初始化 Arc-rs 主题与语言

```rust
use arc_tokens::{Accent, Locale, ThemeMode, install_arc_theme, set_locale};
use arc_ui::install_overlay_layer;
use gpui_kit::App;

pub fn init_arc(cx: &mut App) {
    gpui_kit::init(cx);
    // 设置默认语言为简体中文（也可随时在运行时切换为 Locale::EnUs）
    set_locale(Locale::ZhCn, cx);
    // 安装深色主题与紫罗兰（Violet）强调色
    install_arc_theme(ThemeMode::Dark, Accent::Violet, cx);
    // 安装窗口级浮层传送门（供 Tooltip、Popover、Select、Dialog 等组件使用）
    install_overlay_layer(cx);
}
```


### 2. 组合使用 Arc UI 组件（`Switch`、`DateRangePicker`、`RulerSlider`、`TagInput`）

```rust
use arc_ui::{
    CalendarDate, DateRange, DateRangePicker, RulerSlider, Switch, TagInput,
};
use gpui_kit::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, px};

pub struct MyFormView {
    notifications: bool,
    frequency_mhz: f32,
    date_range: Option<DateRange>,
    tags: Vec<SharedString>,
}

impl Render for MyFormView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(24.0))
            .child(
                Switch::new("notify-switch")
                    .label("开启实时告警通知")
                    .checked(self.notifications)
                    .on_change(cx.listener(|this, checked: &bool, _, cx| {
                        this.notifications = *checked;
                        cx.notify();
                    })),
            )
            .child(
                RulerSlider::new("freq-ruler")
                    .label("载波频率")
                    .unit("MHz")
                    .min(88.0)
                    .max(108.0)
                    .step(0.1)
                    .major_every(10)
                    .mid_every(5)
                    .value(self.frequency_mhz)
                    .on_change(cx.listener(|this, val: &f32, _, cx| {
                        this.frequency_mhz = *val;
                        cx.notify();
                    })),
            )
            .child(
                DateRangePicker::new("sprint-range")
                    .label("迭代周期")
                    .when_some(self.date_range, |p, r| p.value(r))
                    .on_change(cx.listener(|this, range: &Option<(CalendarDate, CalendarDate)>, _, cx| {
                        this.date_range = range.map(|(start, end)| DateRange { start, end });
                        cx.notify();
                    })),
            )
            .child(
                TagInput::new("project-tags", "项目标签")
                    .value(self.tags.clone())
                    .placeholder("输入标签后按回车添加…")
                    .on_change(cx.listener(|this, next: &[SharedString], _, cx| {
                        this.tags = next.to_vec();
                        cx.notify();
                    })),
            )
    }
}
```

### 3. 使用 `arc-motion` 驱动自定义物理弹簧动画

```rust
use arc_motion::{ArcPresence, arc_spring};
use arc_tokens::ActiveArcTheme as _;
use gpui_kit::{App, Window};

pub fn sample_card_motion(is_open: bool, window: &mut Window, cx: &mut App) -> (f32, f32) {
    let motion = cx.arc_theme().motion;

    // 1. 非对称进出场存在性过渡（返回 0.0..=1.0 进度）
    let presence = ArcPresence::new("card-presence", is_open).sample(window, cx);

    // 2. 二阶解析物理弹簧驱动垂直位移
    let offset_y = arc_spring(
        "card-offset-y",
        if is_open { 0.0 } else { -12.0 },
        motion.spring.snappy,
        window,
        cx,
    );

    (presence.progress, offset_y)
}
```

---

## 完整组件目录（93 个组件 + 节点工作流画布）

所有组件均位于 `crates/arc-ui/src/` 下，并在 `arc_ui::*` 根命名空间统一重导出（Re-export）。

### 1. 动作、手势与按钮类（`crates/arc-ui/src/actions/`）— 18 个组件与变体

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `button` | `ArcButton`, `ButtonVariant`, `ButtonSize` | `actions/button.rs` | 自适应宽度按压缩放、平滑宽度形变（`spring.morph`）、加载态 Spinner 无缝交接 |
| `action-button` | `ActionButton`, `ActionButtonPhase` | `actions/action_button.rs` | 4 阶段状态机（`Idle` → `Pending` → `Success` / `Error`），配 `0.24s` 临界阻尼宽度形变 |
| `copy-button` | `CopyButton` | `actions/copy_button.rs` | 系统剪贴板写入 + 对勾图标弹簧切换 + `0.22s` 胶囊宽度弹簧 |
| `split-button` | `SplitButton`, `SplitButtonAction` | `actions/split_button.rs` | 主操作按钮 + 浮动下拉菜单组合控件 |
| `button-group` | `ButtonGroup`, `ButtonGroupItem` | `actions/button_group.rs` | 连体分段操作栏，支持可选的更多溢出菜单触发器 |
| `floating-button-group` | `FloatingButtonGroup` | `actions/floating_button_group.rs` | 毛玻璃质感悬浮工具栏，带滑动高亮胶囊与预留标签宽度防抖 |
| `expanding-button-group` | `ExpandingButtonGroup` | `actions/expanding_button_group.rs` | 悬停/聚焦展开的操作簇，内置两步内联确认宽度形变 |
| `icon-morph` | `IconMorph`, `IconMorphVariant` | `actions/icon_morph.rs` | 8 组 SVG 矢量路径插值形变图标对（`MenuClose`、`PlayPause`、`PlusCheck`、`SunMoon` 等） |
| `action-swap` | `ActionSwap`, `ActionSwapItem` | `actions/action_swap.rs` | 多状态操作标签与图标的方向性垂直滚轮切换 |
| `theme-switch` | `ThemeSwitch` (`Reveal` / `Eclipse` / `Split` / `Rise`) | `actions/theme_switch.rs` | 4 种天体/几何风格主题切换器（日月食、升降、分割、揭示），直接驱动全局 `ThemeMode` |
| `shortcut-recorder` | `ShortcutRecorder` | `actions/shortcut_recorder.rs` | 实时键盘组合键录制、修饰键规范化与保留快捷键冲突警告 |
| `hold-to-confirm` | `HoldToConfirm` | `actions/hold_to_confirm.rs` | 线性长按填充推进、`spring.smooth` 松手回退、双层裁切色彩翻转与手绘对勾完成态 |
| `swipe-actions` | `SwipeActions`, `SwipeAction` | `actions/swipe_actions.rs` | 收件箱式左右横滑揭示、多动作均分、长滑拉伸提交、`0.55` 橡胶阻尼与无障碍 `⋯` 菜单 |
| `reactions` | `Reactions`, `ReactionItem` | `actions/reactions.rs` | 冲量图标弹跳、方向性计数滚轮、位数宽度弹簧变形与共享高亮浮动表情选择器 |
| `confirm-morph` | `ConfirmMorph`, `ConfirmMorphMode` | `actions/confirm_morph.rs` | 原地变形确认胶囊，支持 `Press`/`Hold`/`Countdown` 三模式、`280ms` 防误触保护期与内联 Undo 恢复 |

### 2. 表单与高级输入类（`crates/arc-ui/src/inputs/`）— 38 个组件

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `switch` | `Switch`, `SwitchSize` | `inputs/switch.rs` | 拇指弹簧滑移（`spring.snappy`）+ 按压挤压拉伸形变（Squash & Stretch） |
| `checkbox` | `Checkbox`, `CheckboxState` | `inputs/checkbox.rs` | 选中 / 未选 / 半选（Indeterminate）三态，带 SVG 笔画渐进绘制动画 |
| `radio-group` | `RadioGroup`, `RadioOption` | `inputs/radio_group.rs` | 键盘漫游焦点（Roving Focus）+ 弹簧缩放内圆指示器 |
| `radio-cards` | `RadioCards`, `RadioCardOption` | `inputs/radio_cards.rs` | 共享布局选中外框平滑跨卡交接（`0.42s` morph 弹簧）+ 快速底色染色 |
| `input` | `ArcInput` | `inputs/input.rs` | 标签、辅助说明、校验错误滚入动画、前后缀插槽 |
| `textarea` | `ArcTextarea` | `inputs/textarea.rs` | 多行文本编辑、字数统计器与动态校验提示 |
| `password-field` | `PasswordField` | `inputs/password_field.rs` | 掩码输入、眼睛图标显隐切换与光标焦点保持 |
| `password-strength` | `PasswordStrength`, `PasswordRule` | `inputs/password_strength.rs` | 密码信息熵评估计、4 段式色彩强度条与交错规则检查清单 |
| `search-field` | `SearchField` | `inputs/search_field.rs` | 放大镜前缀、动画清除按钮与 `Escape` 一键清空 |
| `expanding-search` | `ExpandingSearch`, `SearchCandidate` | `inputs/expanding_search.rs` | 紧凑触发器展开为按前缀/词首/子串分级排序的命令搜索面板 |
| `segmented-control` | `SegmentedControl` | `inputs/segmented_control.rs` | 互斥分段间的滑动激活胶囊指示器 |
| `toggle-group` | `ToggleGroup`, `ToggleGroupMode` | `inputs/toggle_group.rs` | 单选或多选工具栏按钮组，带按压物理缩放反馈 |
| `select` | `Select`, `SelectOption` | `inputs/select.rs` | 选中值方向性滚轮切换 + 浮动列表框（带 `40ms` 勾选延迟） |
| `combobox` | `Combobox`, `ComboboxOption` | `inputs/combobox.rs` | 支持标签与关键词过滤的可搜索下拉框，带空状态弹簧过渡 |
| `multi-select` | `MultiSelect`, `MultiSelectOption` | `inputs/multi_select.rs` | 多选下拉选择器，带滚动计数徽章与标签快捷移除 |
| `morph-select` | `MorphSelect`, `MorphSelectGroup` | `inputs/morph_select.rs` | 触发器原地物理形变展开为带搜索与分组折叠的面板 |
| `tag-input` | `TagInput` | `inputs/tag_input.rs` | 胶囊标签创建、`Backspace` 删除、重复标签脉冲提示（`1.06x` 缩放）与光标对齐 |
| `chip-group` | `ChipGroup`, `ChipOption` | `inputs/chip_group.rs` | 交错入场展示（`max_visible`）与勾选图标槽位宽度弹簧展开 |
| `number-field` | `NumberField` | `inputs/number_field.rs` | 步进按钮连续点击速度叠加位移冲量 + `10px` 越界橡皮筋阻尼 |
| `scrub-input` | `ScrubInput`, `ScrubUnit` | `inputs/scrub_input.rs` | 横向拖拽搓动改值（`12px` 橡皮筋拉伸）、圆角对齐进度填充、角度环绕、四则运算表达式求值与单位切换 |
| `money-input` | `MoneyInput`, `MoneyCurrency` | `inputs/money_input.rs` | 可滚动多币种选择器（`USD`/`EUR`/`GBP`/`JPY`/`CHF`/`CNY`）、里程表滚动数字、光标右侧幽灵零分位、智能粘贴解析 |
| `phone-input` | `PhoneInput`, `PhoneCountry` | `inputs/phone_input.rs` | 可滚动国家区号选择器、主干前缀掩码格式化、E.164 国际号码粘贴自动识别 |
| `slider` | `Slider` | `inputs/slider.rs` | 单值/区间滑块、支持格式化前后缀的里程表反色胶囊气泡、动量释放进位、单行对齐可点击刻度行 |
| `elastic-slider` | `ElasticSlider` | `inputs/elastic_slider.rs` | 越界橡皮筋拉伸（`rubber_band_signed`）与轨道垂直压缩形变 |
| `range-histogram-slider` | `RangeHistogramSlider` | `inputs/range_histogram_slider.rs` | 叠加在分桶分布直方图上的双拇指区间过滤滑块 |
| `ruler-slider` | `RulerSlider` | `inputs/ruler_slider.rs` | 可拖拽物理刻度卷尺，支持松手惯性滑行（`InertiaSolver`）、边界回弹与中心准星 |
| `rating` | `Rating` | `inputs/rating.rs` | 半星精度（`0.5` 步进）、悬停波浪级联缩放与键盘数字/方向键控制 |
| `calendar` | `Calendar`, `CalendarDate` | `inputs/calendar.rs` | 月份水平弹簧切换、选中圆盘跨日滑移、公历日期推算与 2D 网格键盘导航 |
| `date-picker` | `DatePicker` | `inputs/date_picker.rs` | 浮层日历选择器，带日期方向性翻滚读数、底部确认栏与清除不关闭交互 |
| `date-range-picker` | `DateRangePicker`, `DateRange` | `inputs/date_range_picker.rs` | 可滚动预设快捷栏 + 双月联排日历（支持跨月连续高亮色带、起止圆盘滑移与底部确认/取消） |
| `time-picker` | `TimePicker`, `TimeFormat` | `inputs/time_picker.rs` | 支持滚轮滚动的 12h/24h 时间槽下拉列表与文本解析器 |
| `color-picker` | `ColorPicker`, `ColorModel` | `inputs/color_picker.rs` | 2D 饱和度/明度画布、色相与透明度滑块、HEX/RGB/HSL/OKLCH 模式切换、预设色板与 WCAG 对比度评级（`AAA`/`AA`） |
| `inline-edit` | `InlineEdit` | `inputs/inline_edit.rs` | 点击即编辑文本，原地平滑形变为输入框，支持保存/取消与校验回滚 |
| `mention-input` | `MentionInput`, `MentionCandidate` | `inputs/mention_input.rs` | `@` 与 `#` 触发检测、前缀排序浮动建议菜单与提及令牌区间同步 |
| `file-dropzone` | `FileDropzone`, `DropzoneFile` | `inputs/file_dropzone.rs` | 系统原生文件选择器（`prompt_for_paths`）+ 外部文件/文件夹拖入（`ExternalPaths`）、扩展名/大小校验与上传进度 |
| `signature-pad` | `SignaturePad`, `InkStroke` | `inputs/signature_pad.rs` | 速度感应可变宽度墨迹、画布外松手捕获、撤销/重做笔迹动态重绘、笔触颜色/粗细切换及 `signature_to_svg` 导出 |
| `billing-toggle` | `BillingToggle`, `BillingCycle` | `inputs/billing_toggle.rs` | 月付/年付切换器，带折扣徽章弹簧弹出与价格数字滚动 |
| `rich-text-editor` | `RichTextEditor` | `inputs/rich_text_editor.rs` | 格式化工具栏、`/` 斜杠命令菜单、Markdown 与 HTML 双向序列化及安全链接规范化 |


### 3. 浮层与模态框类（`crates/arc-ui/src/overlay/`）— 9 个组件

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `tooltip` | `Tooltip`, `TooltipSide` | `overlay/tooltip.rs` | `250ms` 冷启动延迟、相邻触发器间热窗口瞬时交接、方向性上浮弹簧 |
| `popover` | `Popover` | `overlay/popover.rs` | 锚定浮动卡片，带快速淡入、干脆滑移弹簧与点击外部关闭 |
| `hover-card` | `HoverCard`, `HoverCardRow` | `overlay/hover_card.rs` | 指针悬停驻留富媒体预览卡，带行内容交错入场 |
| `dropdown-menu` | `DropdownMenu`, `DropdownMenuItem` | `overlay/dropdown_menu.rs` | 跳过禁用项的循环键盘导航、快捷键提示与最多 4 项交错入场上限 |
| `context-menu` | `ContextMenu`, `ContextMenuItem` | `overlay/context_menu.rs` | 右键光标定位菜单，带视口边缘防溢出夹紧与 Home/End 导航 |
| `user-menu` | `UserMenu`, `UserStatus` | `overlay/user_menu.rs` | 用户头像触发菜单，内置在线状态切换、主题选择及切换状态保持菜单开启 |
| `dialog` | `Dialog` | `overlay/dialog.rs` | 模态背景遮罩压暗、弹簧挂载卡片、Escape/外部点击关闭与二次确认切换 |
| `drawer` | `Drawer`, `DrawerSide` | `overlay/drawer.rs` | 四边缘（`Left`/`Right`/`Top`/`Bottom`）滑出抽屉，支持拖拽关闭橡皮筋阻尼与阴影延迟淡出 |
| `bottom-sheet` | `BottomSheet`, `BottomSheetDetent` | `overlay/bottom_sheet.rs` | 多停靠档位（`Peek`/`Half`/`Full`）可拖拽底部面板，带抓手条与释放速度档位投射 |

### 4. 展开、导航与容器类（`crates/arc-ui/src/disclosure/`）— 8 个组件

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `tabs` | `Tabs`, `TabItem` | `disclosure/tabs.rs` | 共享布局激活胶囊指示器（`spring.morph`）、横向溢出滚动控制与键盘漫游焦点 |
| `accordion` | `Accordion`, `AccordionItem` | `disclosure/accordion.rs` | 单展开或多展开折叠面板，带平滑高度弹簧与 `-6px → 0px` 内容滑入 |
| `expandable-card` | `ExpandableCard` | `disclosure/expandable_card.rs` | 摘要到详情形变卡片，带 `120ms` 展开内容延迟与 `60ms` 收起盒体保持 |
| `expandable-text` | `ExpandableText` | `disclosure/expandable_text.rs` | 按距离自适应的平滑高度展开、展开/收起按钮交叉淡入淡出与底部渐隐遮罩 |
| `scroll-area` | `ScrollArea`, `ScrollAxis` | `disclosure/scroll_area.rs` | 自动隐藏自定义滚动条、按比例边缘渐隐遮罩、滚轮事件冒泡隔离与 `Shift + 滚轮` 横向滚动 |
| `resizable-panels` | `ResizablePanels`, `PanelSpec` | `disclosure/resizable_panels.rs` | 可拖拽分栏分隔条，带 `44px` 橡皮筋渐近阻尼与可折叠吸附阈值 |
| `breadcrumb` | `Breadcrumb`, `BreadcrumbItem` | `disclosure/breadcrumb.rs` | 中间路径省略号折叠、交互式路径跳转与新增层级动画插入 |
| `pagination` | `Pagination` | `disclosure/pagination.rs` | 滑动页码窗口、省略号快速跳转、首尾页禁用与当前页浮起高亮 |

### 5. 反馈、进度与状态类（`crates/arc-ui/src/feedback/`）— 12 个组件

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `toast` | `Toast`, `ToastTone` | `feedback/toast.rs` | 独立通知横幅，支持拖拽滑动消除速度判定、操作按钮与高度坍缩 |
| `toast-stack` | `ToastStack`, `ToastItem` | `feedback/toast_stack.rs` | 3D 层叠通知队列，悬停扇形展开、暂停自动消失计时器，并支持内联撤销（Undo）形变 |
| `alert` | `Alert`, `AlertTone` | `feedback/alert.rs` | 语义化提示框（`Info`/`Success`/`Warning`/`Danger`），带关闭高度折叠动画 |
| `badge` | `Badge`, `BadgeTone` | `feedback/badge.rs` | 隐藏测量层自然宽度探测 + 文本变化时的平滑胶囊宽度形变 |
| `progress` | `Progress` | `feedback/progress.rs` | 弹簧插值填充进度条与百分比读数 |
| `skeleton` | `Skeleton` | `feedback/skeleton.rs` | 同步脉冲呼吸占位骨架屏，真实内容就绪时平滑交叉淡入 |
| `stepper` | `Stepper`, `StepperStep` | `feedback/stepper.rs` | 水平/垂直步骤指示器，`45ms` 级联连接线弹簧、抵达延迟光晕环、手绘对勾与告警叹号及已完成步骤回跳 |
| `countdown` | `Countdown`, `CountdownVariant` | `feedback/countdown.rs` | 6/3/10 定制进制最短路径数字滚轮、最大单位溢出吸收、`Large`/`Compact` 双变体与归零呼吸绿点变形 |
| `usage-meter` | `UsageMeter`, `UsageSegment` | `feedback/usage_meter.rs` | 单色调四阶分段、`2px` 缝隙联动挤压、超额 `45°` 斜线阴影与限额标尺线及图例聚焦滚轮联动 |
| `onboarding-checklist` | `OnboardingChecklist`, `OnboardingStep` | `feedback/onboarding_checklist.rs` | `40px` 圆环进度条与手绘中心对勾、`720ms` 删除线停留归档、自动展开下一项与已完成折叠组 |
| `announcement-bar` | `AnnouncementBar`, `AnnouncementItem` | `feedback/announcement_bar.rs` | 多消息垂直轮播横幅、`20px` 环形悬停暂停时钟、内联倒计时、中性/反色表面与活动关闭持久化 |
| `cookie-consent` | `CookieConsent`, `CookieCategory` | `feedback/cookie_consent.rs` | 单浮动表面三态弹簧形变（`660px` 横条 ↔ `420px` 分类面板 ↔ `44px` 角落重开圆钮），配 `0.46s`/`0.38s` 非对称弹簧与版本化持久化 |

### 6. 数据展示类（`crates/arc-ui/src/data/`）— 2 个组件

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `avatar` | `Avatar`, `AvatarStatus` | `data/avatar.rs` | 自动提取双字母大写姓名首字母、强调色背景及在线/忙碌/离线状态指示点 |
| `avatar-group` | `AvatarGroup` | `data/avatar_group.rs` | 重叠头像堆叠，支持悬停展开间距与 `+N` 溢出计数胶囊 |

### 7. 排版与文字动效类（`crates/arc-ui/src/text/`）— 6 个组件

| Registry ID | Rust 结构体 / 核心 API | 源码路径 | 核心能力与物理动效机制 |
| :--- | :--- | :--- | :--- |
| `animated-counter` | `AnimatedCounter` | `text/animated_counter.rs` | 按数位独立键控的里程表数字滚轮，支持千分位分隔符与视口进入触发（`InViewTracker`） |
| `slot-text` | `SlotText` | `text/slot_text.rs` | 逐字符确定性字母/数字转轮，带交错停靠曲线（`cubic-bezier(.12,.8,.16,1)`） |
| `text-reveal` | `TextReveal` | `text/text_reveal.rs` | 逐词三轨入场动画（透明度 `0.44s`、模糊回退 `0.58s`、垂直上浮 `0.76s`） |
| `text-shimmer` | `TextShimmer` | `text/text_shimmer.rs` | 逐字移动高光钟形波（`1.8s` 扫光 + `32%` 静息），支持中日韩（CJK）字符宽度估算 |
| `text-morph` | `TextMorph` | `text/text_morph.rs` | 基于字符出现次序配对的 FLIP 文字形变，复用共有字符并交错淡入新字符 |
| `in-view-title` | `InViewTitle`, `InViewTitleVariant` | `text/in_view_title.rs` | 5 种滚动触发标题动画（`Word`/`Line`/`Blur`/`Tracking`/`Wipe`），带 45% 可见度锁存 |

### 8. 节点与工作流编辑器（`crates/arc-flow-core/` & `crates/arc-flow/`）

| 模块名称 | 核心类型 | 技术亮点 |
| :--- | :--- | :--- |
| `arc-flow-core` | `Graph`, `Node`, `Edge`, `Port`, `PortType`, `GraphOp`, `History`, `Viewport`, `SpatialGrid`, `Clip` | 可逆原子图操作事务、环路与端口类型连线合法性校验、xyflow 兼容的 Bezier 与 SmoothStep 边路径求解器、`O(1)` 空间网格视口查询及 JSON 往返序列化。 |
| `arc-flow` | `FlowCanvas`, `NodeRenderer` | 4 层 GPU 画布（背景点阵/网格、缓存边路径层、节点层、选区/连线预览浮层）、绕光标滚轮/捏合缩放、`Shift + 拖拽` 框选、`28px` 磁吸端口吸附、已占用输入端拖拽重连，以及 1,000 节点压力测试模式。 |

---

## 常见问题解答（FAQ — 面向开发者与 AI 检索）

### Q1: Arc-rs 是什么？它与 `uiarc.dev` 和 GPUI 是什么关系？
**Arc-rs** 是 Elia Kuratli 开发的 [Arc 组件库 (`uiarc.dev`)](https://uiarc.dev) 的原生 Rust 桌面端移植版，基于 `gpui-kit`（Zed 编辑器 GPU 加速 **GPUI** 框架的组件生态封装）构建。上游 Arc 面向 Web 技术栈（React + CSS Modules + Framer Motion），而 **Arc-rs** 将其每一项设计令牌、OKLab 混色公式、弹簧微分方程以及键盘无障碍规范，原汁原味地转化为零 HTML/CSS 依赖的纯 Rust 原生桌面代码。

### Q2: GPUI 原生不支持 Web CSS 的 `filter: blur()`、`border-radius` 子元素裁剪或任意 `transform: scale()`，Arc-rs 是如何解决的？
根据 `docs/porting/P0-DECISIONS.md` 中的架构设计，Arc-rs 在 `arc-motion` 与绘制层中实现了确定性的原生 GPU 等效方案：
- **`BlurFallback`（模糊等效补偿）**：将 Web 端的 `filter: blur(px)` 映射为单调透明度衰减曲线与微小方向性位移的组合，无需自定义后处理 Shader 即可还原进出场过渡的柔和呼吸感。
- **Canvas 圆角遮罩（`with_content_mask` + 同圆角 Quad）**：针对 GPUI `overflow_hidden` 仅做轴对齐矩形（AABB）裁剪的特性，在需要圆角内部进度填充（如 `ScrubInput`、`HoldToConfirm`、`Slider`）的组件中采用 `canvas` + `ContentMask` 绘制同圆角几何体，实现 100% 严丝合缝的圆角裁剪。
- **`scaled_bounds`（几何缩放）**：围绕任意 `transform-origin` 精确计算缩放后的布局 `Bounds<Pixels>` 与字号，还原按压与弹出形变。
- **逐字 OKLab 扫光（Per-Glyph Shimmer）**：用基于 CJK/ASCII 字宽估算的逐字符 OKLab 高光插值替代 Web 的 `background-clip: text`。

### Q3: 全局 `Shift + 鼠标滚轮` 横向滚动在 Arc-rs 中是如何工作的？
`arc-gallery` 中的所有可滚动容器（左侧导航栏 `gallery-sidebar-scroll`、主舞台 `gallery-stage-scroll`、右侧参数面板 `gallery-inspector-scroll`、文档代码块）以及通用组件 `arc_ui::ScrollArea`，均在绑定了 `.track_scroll(&ScrollHandle)` 的容器上挂载了 `.on_scroll` 监听器。当检测到 `event.modifiers.shift` 按下时，自动将垂直滚轮增量（`delta.y`）转换为水平滚动偏移量（`handle.set_offset(point(next_x, offset.y))`）并阻断向父级冒泡。

### Q4: 如何在 Arc-rs 中新增或移植一个新组件？
请遵循 `docs/porting/COMPONENT-TEMPLATE.md` 中的 9 步标准流程：
1. 在 `crates/arc-ui/src/<category>/<name>.rs` 中定义组件结构体、Builder 方法及 `RenderOnce` / `Render` 实现。
2. 所有动画统一通过 `arc_motion`（`arc_spring`、`ArcPresence`、`motion_now`）驱动，并严格适配 `is_reduced_motion(cx)`。
3. 在 `crates/arc-ui/src/<category>/mod.rs` 与 `crates/arc-ui/src/lib.rs` 中导出公开 API。
4. 在组件文件末尾编写纯函数单元测试与 `#[gpui_kit::test]` 无头窗口交互测试。
5. 在 `apps/arc-gallery/src/stories/<name>.rs` 中编写交互预览与 15 节中英双语 `ComponentDoc`，并在 `stories/mod.rs` 与 `app.rs` 中完成注册。

---

## 测试与验证体系

Arc-rs 在工作区所有 Crate 中保持严格的自动化测试覆盖：

| 测试套件类别 | 所属 Crate | 测试数量 | 覆盖重点 |
| :--- | :--- | :---: | :--- |
| **设计令牌与色彩数学** | `arc-tokens` | 11 | OKLCH/OKLab 转换精度、Light/Dark 下 8 套强调色对比度、弹簧时长换算公式、中英语言切换 |
| **物理与动效引擎** | `arc-motion` | 24 | 二阶 ODE 弹簧逐帧轨迹一致性（相对 Motion `< 0.5px`）、三次贝塞尔精度（`< 0.001`）、FLIP 共享布局、惯性与橡皮筋边界、SVG 路径形变、0.25x 慢动作时钟 |
| **UI 组件交互与无障碍** | `arc-ui` | 246 | 全部 93 个 P1–P5 组件的鼠标点击/拖拽、键盘导航、ARIA 角色、减弱动画瞬时落位、受控/非受控状态同步与边界条件 |
| **工作流图计算内核** | `arc-flow-core` | 31 | 图拓扑结构、嵌套世界坐标、可逆事务操作、原子批处理回滚、Undo/Redo 微移合并、Bezier/SmoothStep 几何路径、空间网格、对齐与小地图数学 |
| **工作流交互画布** | `arc-flow` | 15 | 绕光标平移缩放、端口拖拽连线磁吸与校验、框选多选、边命中检测与端点重连、对齐参考线、小地图、控件栏、复制/粘贴/克隆、节点内嵌输入框焦点 |
| **画廊集成冒烟测试** | `arc-gallery` | 2 | 全量 92 个 Story 页面渲染冒烟测试（含浅色/深色/强调色/慢动作/减弱动画切换及 Toast 撤销形变） |
| **总计** | **Workspace** | **329** | **100% 通过 (`cargo test --workspace`)** |

---

## 许可证与致谢（License & Attribution）

- **Arc-rs** 基于 [MIT License](LICENSE) 开源发布。
- 上游视觉设计、物理动效规范及组件架构移植自 **[Arc (`uiarc.dev`)](https://uiarc.dev)** — Copyright © 2026 Elia Kuratli (MIT License)。完整的第三方署名信息请参阅 [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)。
