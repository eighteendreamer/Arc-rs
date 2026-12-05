//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P5 `usage-meter`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{Badge, BadgeTone, Button, ButtonSize, ButtonVariant, UsageMeter, UsageMeterSegment};
use gpui_kit::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const USAGE_METER_DOC: ComponentDoc = ComponentDoc {
    id: "usage-meter",
    stage: "P5",
    registry_id: "usage-meter",
    name: Bilingual::new("配额用量计 Usage meter", "Usage meter"),
    description: Bilingual::new(
        "适用于云存储配额、团队席位、API 调用额度或计算资源分解的多分段配额用量计：各分类色块采用当前强调色向表面色的四阶 OKLab 单色调渐变（`100% -> 62% -> 36% -> 22%`），相邻分段之间保留 `2px` 物理呼吸缝隙（`USAGE_METER_SEGMENT_GAP_PX`）；当总用量跨越套餐上限（`limit`）时，轨道总跨度沿 `motion.spring.smooth` 平滑拓展（`span = max(limit, used)`），在限额处浮现 `2px` 垂直标尺线并以 `45°` 斜线纹理划穿超额区域；悬停或点击轨道及下方图例可聚焦单独分类，顶部 `AnimatedCounter` 大字读数与百分比说明实时联动切换。",
        "A multi-segment allowance meter for storage, seats, or plan quotas: categories use a monochromatic OKLab accent progression (`100% -> 62% -> 36% -> 22%`) separated by `2px` gaps (`USAGE_METER_SEGMENT_GAP_PX`); when usage crosses `limit`, the bar span expands smoothly (`span = max(limit, used)`), revealing a `2px` vertical limit marker and `45°` diagonal hatch stripes across the overage; hovering or clicking any segment or legend item spotlights that category and rolls the headline `AnimatedCounter` to its value and plan share.",
    ),
    preview_code: r#"UsageMeter::new(
    "workspace-storage",
    "Workspace storage",
    [
        UsageMeterSegment::new("media", "Media & assets", 42.4),
        UsageMeterSegment::new("builds", "Build artifacts", 26.8),
        UsageMeterSegment::new("backups", "Snapshots", 14.2),
        UsageMeterSegment::new("logs", "Audit logs", 6.1),
    ],
    100.0,
)
.unit("GB")
.decimals(1)
.warn_at(0.9)"#,
    when_to_use: &[
        Bilingual::new(
            "展示具有固定配额上限（如 `100 GB` 存储、`50` 个团队席位、每月 `100k` 令牌）的资源使用情况，且用户需要看清是由哪几个分类占用了配额以及距离上限还有多远。",
            "Fixed allowances (storage, seats, monthly credits) where people need to see what takes the space and how close they are to the plan limit.",
        ),
        Bilingual::new(
            "需要优雅处理“即将满额预警（`Near`）”与“超出配额（`Over limit` 斜线区域 + 限额标尺线）”的计费与控制台面板。",
            "Billing and settings dashboards that must clearly communicate near-limit warnings (`Near`) and over-limit overages (`Over`).",
        ),
    ],
    when_not_to_use: &[Bilingual::new(
        "单一下载或构建任务的完成百分比请使用 `Progress`；不含固定配额上限的多维构成对比请使用 P6 阶段的图表组件。",
        "For single task completion percentages use `Progress`; for unbounded category comparisons use a chart.",
    )],
    usage_intro: Bilingual::new(
        "通过 `UsageMeter::new(id, label, segments, limit)` 传入最多 4 个清晰可读的 `UsageMeterSegment` 分段与套餐上限 `limit`，使用 `.unit(\"GB\")`、`.decimals(1)` 与 `.warn_at(0.9)` 定制单位、小数位及预警阈值。",
        "Construct with `UsageMeter::new(id, label, segments, limit)` (up to four segments read clearest), and configure `.unit(\"GB\")`, `.decimals(1)`, and `.warn_at(0.9)`.",
    ),
    usage_code: r#"use arc_ui::{UsageMeter, UsageMeterSegment};

UsageMeter::new(
    "storage-meter",
    "Workspace storage",
    [
        UsageMeterSegment::new("db", "Database", 38.5),
        UsageMeterSegment::new("media", "Media uploads", 24.0),
        UsageMeterSegment::new("cache", "Edge cache", 11.5),
    ],
    100.0,
)
.unit("GB")
.decimals(1)
.free_label("Free")
.over_label("Over limit")
.warn_at(0.9)"#,
    api_props: &[
        ApiPropDoc {
            name: "label",
            ty: "SharedString",
            default: "required",
            description: Bilingual::new(
                "配额指标标题，例如「工作区存储空间 Workspace storage」。",
                "Title of the measured allowance, such as \"Workspace storage\".",
            ),
        },
        ApiPropDoc {
            name: "segments",
            ty: "Vec<UsageMeterSegment>",
            default: "required",
            description: Bilingual::new(
                "按展示顺序排列的已用分类分段（`{ id, label, value }`）；保持相同的 `id` 可在数值变化时触发弹簧重排。",
                "Ordered category segments (`{ id, label, value }`); stable `id`s allow segments to spring smoothly when values change.",
            ),
        },
        ApiPropDoc {
            name: "limit",
            ty: "f64",
            default: "required",
            description: Bilingual::new(
                "与 `segments` 相同单位的套餐配额上限。",
                "The plan limit in the same unit as `segments`.",
            ),
        },
        ApiPropDoc {
            name: "unit / decimals",
            ty: "SharedString / usize",
            default: "\"\" / 1",
            description: Bilingual::new(
                "数值后缀单位（如 `\"GB\"`）以及保留的小数位数。",
                "Unit suffix (e.g. `\"GB\"`) and digits after the decimal point.",
            ),
        },
        ApiPropDoc {
            name: "warn_at",
            ty: "f64",
            default: "0.9",
            description: Bilingual::new(
                "触发“即将满额（Almost full）”黄色预警的配额占比阈值（`0.0..=1.0`）。",
                "Share of `limit` (`0.0..=1.0`) at which the status badge warns that the allowance is almost full.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight / ArrowUp / ArrowDown",
            action: Bilingual::new(
                "在底部图例分类与 `Free / Over limit` 项之间循环移动并锁定高亮预览。",
                "Moves across legend categories and the `Free / Over limit` item, pinning the spotlight preview.",
            ),
        },
        KeyBindingDoc {
            key: "Home / End",
            action: Bilingual::new(
                "直接聚焦第 1 个分类或末尾的剩余/超额项。",
                "Jumps to the first category or the trailing Free / Over limit item.",
            ),
        },
        KeyBindingDoc {
            key: "Escape",
            action: Bilingual::new(
                "解除当前锁定的分类高亮，恢复显示总用量读数。",
                "Clears the pinned category spotlight and restores the total usage readout.",
            ),
        },
    ],
    accessibility: &[
        Bilingual::new(
            "超额部分不仅采用颜色提示，还叠加了 `45°` 斜线阴影纹理（Hatch）与 `2px` 垂直限额标尺线，色觉障碍用户也能一眼分辨超出套餐的部分。",
            "Overage is marked by both a `2px` vertical limit line and `45°` diagonal hatch stripes so exceeding the limit never relies on color alone.",
        ),
        Bilingual::new(
            "遵循 `prefers-reduced-motion`：开启减弱动画时跳过分段宽度弹簧与数字滚轮过渡。",
            "Honors `prefers-reduced-motion` by jumping segment widths and odometer counters directly to target values.",
        ),
    ],
    motion: &[
        Bilingual::new(
            "联动挤压重排：每个分段的起始位置等于前序所有分段实时弹簧值之和，任一分段增长时会在同一帧内连带推挤后续分段与超额标尺线。",
            "Coupled segment reflow: each segment starts where the preceding spring values end, so growth in any category pushes neighbors along in the same frame.",
        ),
        Bilingual::new(
            "主读数与图例里程表滚轮：顶部主读数与每个图例项均内嵌 `AnimatedCounter` 滚轮，悬停或点击任意分类时平滑滚动至该分类的用量与套餐占比。",
            "Odometer headline & legend tickers: hovering or pinning a category rolls the headline `AnimatedCounter` between total usage and the spotlighted category.",
        ),
    ],
    responsive: &[Bilingual::new(
        "轨道宽度通过 `canvas` 实时测量自适应容器，底部图例采用 `flex_wrap` + `min_w(110px)` 自动换行。",
        "The segmented bar measures its live container width on every frame while the legend wraps cleanly across rows.",
    )],
    performance: &[Bilingual::new(
        "所有分段、斜线超额遮罩与限额标尺均在单次 GPU `canvas` 绘制通道中合成，静止后零帧刷新。",
        "All segments, diagonal hatch stripes, and the limit marker composite in a single GPU `canvas` pass with zero idle redraws.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/usage-meter/usage-meter.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/usage-meter/usage-meter.tsx` & `.module.css`.",
    )],
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UsagePreset {
    Normal,
    NearLimit,
    OverLimit,
}

pub struct UsageMeterStory {
    preset: UsagePreset,
    limit: f64,
}

impl UsageMeterStory {
    pub fn new() -> Self {
        Self {
            preset: UsagePreset::Normal,
            limit: 100.0,
        }
    }

    fn current_segments(&self, locale: arc_tokens::Locale) -> Vec<UsageMeterSegment> {
        let (v0, v1, v2, v3) = match self.preset {
            UsagePreset::Normal => (32.4, 21.6, 11.2, 4.8),
            UsagePreset::NearLimit => (44.0, 26.5, 14.8, 7.2),
            UsagePreset::OverLimit => (52.0, 34.5, 19.2, 10.8),
        };
        vec![
            UsageMeterSegment::new("media", locale.text("媒体与素材", "Media & assets"), v0),
            UsageMeterSegment::new("builds", locale.text("构建产物", "Build artifacts"), v1),
            UsageMeterSegment::new("snapshots", locale.text("数据库快照", "DB snapshots"), v2),
            UsageMeterSegment::new("logs", locale.text("审计日志", "Audit logs"), v3),
        ]
    }
}

impl Render for UsageMeterStory {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let segments = self.current_segments(locale);

        let controls = div()
            .w_full()
            .max_w(px(640.0))
            .flex()
            .flex_col()
            .gap(Spacing::S4)
            .child(
                div()
                    .w_full()
                    .px(Spacing::S3)
                    .py(Spacing::S2)
                    .rounded(Radii::CONTROL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface_raised)
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(Spacing::S2)
                            .child(
                                Button::new("story-um-preset-ok")
                                    .label(locale.text("常规用量 (70 GB)", "Normal (70 GB)"))
                                    .variant(if self.preset == UsagePreset::Normal {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.preset = UsagePreset::Normal;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-um-preset-near")
                                    .label(
                                        locale.text("即将满额 (92.5 GB)", "Near limit (92.5 GB)"),
                                    )
                                    .variant(if self.preset == UsagePreset::NearLimit {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.preset = UsagePreset::NearLimit;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("story-um-preset-over")
                                    .label(
                                        locale.text("超出限额 (116.5 GB)", "Over limit (116.5 GB)"),
                                    )
                                    .variant(if self.preset == UsagePreset::OverLimit {
                                        ButtonVariant::Danger
                                    } else {
                                        ButtonVariant::Secondary
                                    })
                                    .size(ButtonSize::Sm)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.preset = UsagePreset::OverLimit;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        Button::new("story-um-toggle-limit")
                            .label(if (self.limit - 100.0).abs() < 1.0 {
                                locale.text("扩容至 150 GB", "Upgrade to 150 GB")
                            } else {
                                locale.text("恢复 100 GB 上限", "Reset to 100 GB")
                            })
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.limit = if (this.limit - 100.0).abs() < 1.0 {
                                    150.0
                                } else {
                                    100.0
                                };
                                cx.notify();
                            })),
                    ),
            );
        let preview = div().w_full().max_w(px(640.0)).flex().flex_col().gap(Spacing::S4)
            .child(
                div()
                    .w_full()
                    .p(Spacing::S5)
                    .rounded(Radii::PANEL)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S3)
                    .child(
                        UsageMeter::new(
                            "story-usage-meter-main",
                            locale.text("工作区云存储配额", "Workspace cloud storage"),
                            segments,
                            self.limit,
                        )
                        .unit("GB")
                        .decimals(1)
                        .free_label(locale.text("剩余可用", "Free"))
                        .over_label(locale.text("超出限额", "Over limit"))
                        .warn_at(0.9),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text(
                                "提示：将鼠标移入轨道或下方图例分类可单独高亮并查看该分类占套餐的百分比，点击可锁定预览。",
                                "Tip: Hover or click any track segment or legend item to spotlight that category and inspect its share of the plan.",
                            )),
                    )
                    .child(
                        Badge::new("story-um-limit-tag", format!("Plan limit: {:.0} GB", self.limit))
                            .tone(BadgeTone::Neutral),
                    ),
            );

        ComponentDocPage::new(&USAGE_METER_DOC, preview)
            .preview_controls(controls)
            .into_any_element()
    }
}
