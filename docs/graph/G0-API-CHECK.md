# G0 API 核验记录（KnowledgeGraph 方案前置）

核验日期：2026-11-29 · 对象：gpui-kit =0.11.0（底层 gpui-fast 0.1.19、gpui-base 0.11.0）· 环境源码路径 `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`

## 1. 跨平台后端 — ✅ 成立

`gpui-fast-0.1.19/src/fast/layers/mod.rs:29-33`：

```
/// Whether scroll layers are compiled in: Linux (wgpu), macOS (Metal) and
/// Windows (Direct3D 11).
pub(crate) const COMPILED: bool = cfg!(any(
    target_os = "linux",
    target_os = "macos",
    target_os = "windows"
));
```

三端均有一等后端；Xvfb + 软件 Vulkan 截图回归环境已在仓库内跑通。

## 2. 自定义 wgpu 绘制（原 G6 探针）— ❌ 不通

- `gpui-fast-0.1.19/src/scene.rs:509-520`：`Primitive` 枚举封闭，仅
  `Shadow / Quad / Path / Underline / MonochromeSprite / SubpixelSprite / PolychromeSprite / Surface / NativeView`，
  无自定义 primitive 类型，`PaintOperation` 亦无扩展点。
- `gpui-fast-0.1.19/src/window.rs:5703` `paint_surface`：`#[cfg(any(target_os = "macos", target_os = "ios"))]`，
  接收 `CVPixelBuffer`，非跨平台、非 wgpu 回调。
- **结论**：不 fork gpui 无法挂自定义着色器。3D 限定 CPU 投影（方案 §5），原 G6 取消。

## 3. 2D 绘制 API — ✅ 成立

- `window.paint_quad` + `quad()`：已在 `arc-flow/src/paint.rs:18,245` 生产使用（网格、端口圆点）。
- `PathBuilder::fill() / PathBuilder::stroke(px(...))`：已在 `arc-flow/src/paint.rs:162-225` 批量画边。
- 边批量入口 `paint_edge_batch`（`arc-flow/src/paint.rs:127`）为按色/宽合并路径的参考结构。

## 4. 可复用资产 — ✅ 已确认存在

| 资产 | 位置 |
|---|---|
| `SpatialGrid<K>`（query / query_point） | `arc-flow-core/src/spatial.rs:12-112` |
| `Viewport`（world↔screen、fit、zoom） | `arc-flow-core/src/viewport.rs:11-74` |
| 边批量绘制 | `arc-flow/src/paint.rs:127` |
| 视口动画（飞到节点参考） | `arc-flow/src/canvas.rs:564` `animate_viewport` |
| LOD 计数 | `arc-flow/src/canvas.rs:544` `rendered_lod` |
| 动效组织（tokens 化） | `arc-flow/src/motion.rs` |
| 无障碍（F9 模式） | `arc-flow/src/a11y.rs` |
| 无窗口帧基准 | `arc-flow/src/canvas.rs:3253-3256` `bench_frame_times` |

## 5. 对方案的修正

1. 原 G6「GPU 着色器探针」取消；3D 停在 CPU 投影。
2. 新增可选探针：动态纹理 / `PolychromeSprite` 批量画球体（公开 API），并入 G7，按帧耗时决定。
3. 「纯平移复用路径」精确化：缓存世界坐标点集、绘制期逐点平移重投影；缩放重建。
4. 低倍缩放直线边可退化为细长 quad，比 path 更省。
