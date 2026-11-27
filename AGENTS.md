# Arc-rs 项目开发规则

本文件是 `G:\Code_Warehouse\Arc-rs` 的项目专属规则。用户当前指令优先于本文档；当前代码与配置优先于猜测。

**执行方案以根目录 `arc-rust-plan.md` 为唯一准绳**：工程结构、P0 基建、九步流程、Definition of Done、分阶段组件表、验收工具、DeepAgent 接入顺序、风险对策、单组件任务模板——**一律跟方案走，不在此重复**。若本文与方案冲突，以方案为准（除非用户当场另有指示）。

争取做到一套源码，能早windows、linux、macos上都能跑

## 0. 最高优先级铁律

1. 每次开始回复时，先称呼用户为「程序员Eighteen」。
2. 先查证，再动手；禁止臆造 API、动效参数、验收阈值。
3. 要根因修复，不在单组件里堆永久特判；重复问题提升到 `arc-motion` / `arc-tokens`。
4. 完成以验证为准；未跑的检查必须如实说明。
5. 忠实用户意图：不扩范围、不改无关文件、不覆盖用户已有改动。
6. 不堆屎山：复用方案规定的分层（`arc-tokens` → `arc-motion` → `arc-ui` → `arc-gallery`），禁止第二套动效或主题链。
7. **一次一个组件**：单轮只完成方案清单中的一个 registry 条目（及其尚未落地的直接依赖）；禁止批量生成未验收代码。

## 1. 项目事实与目录边界

- **目标**：将 `Arc源码/arc-library/` 中所有ui组件（121 组件 + 22 区块 + 令牌）逐项移植为 Rust + GPUI Kit。
- **方案**：`arc-rust-plan.md`。
- **上游对照（只读）**：`Arc源码/arc-library/`（`registry/components/`、`registry/blocks/`、`registry.json`）。不在此目录改业务逻辑。
- **本仓库产出**：方案 §2 中的 `crates/`、`apps/`、`tools/` 等；落地后以实际 `Cargo.toml` 为准。
- **勿提交**：`target/`、`node_modules/`、大体积 `arc-ref` 产出、密钥与敏感录屏。

## 2. 证据优先级

1. `arc-rust-plan.md` 中该阶段的说明与组件卡片。
2. 本仓库已有移植、story、单测、比对结果。
3. `Arc源码/arc-library/registry/**` 与 [uiarc.dev](https://uiarc.dev) 对应页。
4. 锁定的 **gpui-kit** 与 `gpui_kit::base` 文档。
5. DeepAgent Studio 仅作**接入界面**参考（方案 §7），不抄业务代码。

无依据时标注「本地设计」，写明与 Arc 的差异及验证方式。

## 3. 动手前检查

- 确认本轮 **registry id** 与方案中的 **阶段（P0–P8）**；未轮到的不做。
- 打开方案 **§4** 与文首 **附录任务模板**，按九步执行；步骤细节、三张表、DoD **只看方案 §4**，不自拟流程。
- 查 `registry.json` 的依赖与 `registryDependencies`；缺依赖先移植或阻塞上报。
- P0 未达方案 **§3.4 出口条件** 前，不跳过基建去堆业务组件（除非用户明确指定）。

## 4. 反堆屎山

- 样式与动效参数只走 `arc-tokens` / `arc-motion` / 方案允许的 gpui-base API；组件内不写死色值与弹簧魔法数。
- 方案 **§8 风险** 中的降级策略须记录；未在方案或 `docs/` 记载的硬编码降级禁止合并。
- 同类问题连修三次仍失败 → 停补丁，按方案升级讨论（含 P0 能力或 DoD）。

## 5. 移植纪律（摘要）

- MIT 署名与 `THIRD_PARTY_NOTICES.md`：见方案 §2。
- gpui-kit 版本与 DeepAgent 对齐：见方案 §2、§8。
- **P8** 与 Pro：方案 §6、§5 范围；默认不做 P8，不做 Pro。
- 进度：按方案 **P0 → P1 → P2 → …** 推进；可在 `docs/porting/PROGRESS.md` 勾选 id（方案清单为准，不另起排序）。

## 6. 通用规范

- 最小完整 Diff；Rust `snake_case`，模块名与 registry id 对应（`elastic-slider` → `elastic_slider`）。
- `rustfmt` 宽度等与 DeepAgent 对齐时默认 `max_width = 100`（以 workspace 配置为准）。
- 不提交凭据与未脱敏对照素材。

## 7. 构建与验证

**命令与验收阈值以方案 §3.3、§3.4、§4 DoD 为准。**

常用入口（workspace 就绪后）：

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p arc-gallery
```

上游仅做对照校验时：

```text
cd Arc源码/arc-library && npm install && npm run check
```

## 8. 修 Bug 纪律

先 gallery / 比对复现 → 区分 Arc 预期、motion 能力缺口、移植错误 → 单根因修复 → 补回归（方案 §3.3 对照手段）。

## 9. Git 与交付

- 默认一组件或一基建粒度一个 commit；不自动 push。
- 提交信息：`【类型】中文描述`（`feat` / `fix` / `refactor` / `perf` / `test` / `docs` / `chore`）。
- 交付说明：id、对应方案阶段、方案 §4 DoD 是否满足、跑过的命令与结果、已知差异、commit id（若有）。

## 10. 拆任务给代理时

**直接复制 `arc-rust-plan.md` 文末「附：每次交给编码代理（Codex 等）的任务模板」**，填入 `<名称>` 即可；路径中上游目录用本仓库实际的 `Arc源码/arc-library`（或方案中的 `vendor/arc-library`，二者只保留一份）。

## 11. 安全与合规

MIT 合规、Pro 隔离、arc-ref 素材不外泄；无用户授权不执行破坏性 git 操作、不改全局 git 配置。