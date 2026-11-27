# `arc-ref` 对照基准与验收工具

依据 `arc-rust-plan.md` §3.3 与 §4 DoD，提供：

1. **`capture.mjs`**：使用 Playwright 对本地 Arc 画廊或 `https://uiarc.dev` 录静态截图（亮/暗 × 各状态）及动画期间每 16ms 的 DOM 关键属性曲线（`getBoundingClientRect` / `opacity` / `transform`），写入 `tools/arc-ref/out/<component>/`（已加入 `.gitignore`，不提交大体积产出）。
2. **`compare.mjs`**：
   - 动画曲线比对：读取 `expected`（网页 / Motion 基准 JSON）与 `actual`（Rust `arc_motion::CurveTrace` JSON），计算归一化最大误差并校验 `< 5%` 阈值。
   - 静态图比对：比较两张同尺寸 PNG 的像素差异比例并校验 `< 2%` 阈值（需要安装 `pngjs`）。
   - `--verify-motion`：直接加载本地 `Arc源码/arc-library/node_modules/motion-dom` 与 `motion-utils`，生成基准弹簧与贝塞尔曲线用于自动化核对。

## 使用方法

```bash
# 1. 安装 Playwright（首次运行）
cd tools/arc-ref && npm install && npx playwright install chromium

# 2. 录制网页基准
node capture.mjs --component switch --url https://uiarc.dev/components/switch --theme light

# 3. 校验动画曲线误差（< 5%）
node compare.mjs --curve-actual out/switch/rust_thumb_x.json --curve-expected out/switch/web_thumb_x.json

# 4. 校验静态截图差异（< 2%）
node compare.mjs --img-actual out/switch/rust_light.png --img-expected out/switch/web_light.png

# 5. 使用上游 motion-dom 校验弹簧/贝塞尔数学基准
node compare.mjs --verify-motion
```
