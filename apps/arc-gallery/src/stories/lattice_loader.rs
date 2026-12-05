//! React Bits LatticeLoader 原生展示，© David Haz，MIT + Commons Clause。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ColorPicker, LatticeCells, LatticeLoader, LatticePattern, LatticeStatus, ScrubInput,
    Select, SelectOption, Switch, hsv_to_rgb, parse_color, rgba_to_hsla,
};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, TestSupportExt as _, Window,
    base::StyledExt as _, div, prelude::*,
};
const DOC: ComponentDoc = ComponentDoc {
    id: "lattice-loader",
    stage: "P5",
    registry_id: "lattice-loader",
    name: Bilingual::new("点阵加载状态 Lattice loader", "Lattice loader"),
    description: Bilingual::new(
        "AI 输出状态行：点阵波浪 + 状态词 + 秒表；working 跑波浪，done/error 冻结为对勾/叉并停表。",
        "AI output status row: lattice wave + status verb + stopwatch; the wave freezes into a check or cross with a stopped timer.",
    ),
    preview_code: r#"LatticeLoader::new("thinking")
    .label("Thinking")
    .done_label("Done in")
    .pattern(LatticePattern::Orbit)
    .show_timer(true)"#,
    when_to_use: &[Bilingual::new(
        "模型推理、文件导出、批量任务等需要「动词+耗时」反馈的 AI 输出场景。",
        "Model inference, exports and batch jobs that need a verb plus elapsed time.",
    )],
    when_not_to_use: &[Bilingual::new(
        "确定进度的长任务用 Progress；按钮内的短确认用 ConfirmMorph。",
        "Use Progress for known-length work and ConfirmMorph for in-button confirmation.",
    )],
    usage_intro: Bilingual::new(
        "status 驱动一切：working 运行波浪并累计秒表，done/error 溶解成标记并停表；elapsed_secs 可完全受控。",
        "status drives everything: the wave runs and the timer accumulates while working, then dissolves into a mark; elapsed_secs takes full control.",
    ),
    usage_code: r#"use arc_ui::{LatticeLoader, LatticeStatus};
LatticeLoader::new("ai-status")
    .label("Thinking")
    .status(if done { LatticeStatus::Done }
            else { LatticeStatus::Working })
    .elapsed_secs(4.1)"#,
    api_props: &[
        ApiPropDoc {
            name: "label / done_label / error_label",
            ty: "SharedString",
            default: "Thinking / Done in / Failed after",
            description: Bilingual::new(
                "三种状态的动词；激活段静态显示，切换时交叉淡化。",
                "Verbs per status; the active one sits inline and cross-fades on change.",
            ),
        },
        ApiPropDoc {
            name: "status",
            ty: "LatticeStatus",
            default: "Working",
            description: Bilingual::new(
                "Working/Done/Error：驱动波浪、标记溶解与秒表冻结。",
                "Working/Done/Error: drives the wave, mark dissolve and timer freeze.",
            ),
        },
        ApiPropDoc {
            name: "wave",
            ty: "LatticePattern | LatticeCells",
            default: "Orbit",
            description: Bilingual::new(
                "arrow/dots/ripple/spiral/orbit/snake（3）与 sweep/spin/rain/pulse/orbit/snake（4）；LatticeCells 自定义 delay 与洞。",
                "Named patterns per grid size plus LatticeCells custom delays and holes.",
            ),
        },
        ApiPropDoc {
            name: "grid",
            ty: "3 | 4",
            default: "3",
            description: Bilingual::new(
                "格宽；每种尺寸有自己的图案集与对勾/叉。",
                "Cells per side; each size has its own patterns and check/cross.",
            ),
        },
        ApiPropDoc {
            name: "cell_size / gap / font_size",
            ty: "f32 px",
            default: "6 / 2 / 14",
            description: Bilingual::new(
                "cell 边长、缝隙与动词字号；秒表随字号 0.875 倍缩放。",
                "Cell side, seam and verb size; the timer scales at 0.875x.",
            ),
        },
        ApiPropDoc {
            name: "step_ms / idle_opacity",
            ty: "f32 / f32",
            default: "90 / 0.15",
            description: Bilingual::new(
                "相邻 cell 点亮间隔（整圈按 scale 缩放）与暗轮廓可见度。",
                "Interval between neighbouring cells (loop scales with it) and silhouette visibility.",
            ),
        },
        ApiPropDoc {
            name: "color / done_color / error_color",
            ty: "Option<Hsla> / Hsla / Hsla",
            default: "foreground / #22c55e / #ef4444",
            description: Bilingual::new(
                "默认墨色继承主题；对勾与叉用独立语义色。",
                "Ink defaults to the theme; check and cross carry semantic colors.",
            ),
        },
        ApiPropDoc {
            name: "glow / glow_color / shape_round",
            ty: "bool / Option<Hsla> / bool",
            default: "false / None / true",
            description: Bilingual::new(
                "发光用三层同心光斑近似 box-shadow；颜色缺省跟随墨色/标记色。round 为圆点，square 为圆角方块。",
                "Glow approximates box-shadow with concentric quads; color follows ink/mark. Round dots vs rounded squares.",
            ),
        },
        ApiPropDoc {
            name: "show_timer / elapsed_secs",
            ty: "bool / Option<f64>",
            default: "true / None",
            description: Bilingual::new(
                "秒表随状态词；设置 elapsed_secs 后内部时钟停止，读数完全受控。",
                "The stopwatch trails the verb; setting elapsed_secs stops the internal clock.",
            ),
        },
    ],
    keyboard: &[],
    accessibility: &[Bilingual::new(
        "原生 Status 语义，名称随状态播报（含秒表读数的英文口语格式）；点阵为装饰不参与朗读。",
        "Native Status role whose name announces the verb and spoken timer; the lattice is decorative.",
    )],
    motion: &[Bilingual::new(
        "每 cell 关键帧按 lit 比例压缩（0.62/0.45/0.35/0.25），缓动 cubic-bezier(0.77,0,0.175,1)；标记 200ms 从 0.9 缩放溶解；文本 200ms 交叉淡化。",
        "Cell keyframes compress with lit (0.62/0.45/0.35/0.25) under cubic-bezier(0.77,0,0.175,1); the mark scales in from 0.9 over 200ms; text cross-fades 200ms.",
    )],
    responsive: &[Bilingual::new(
        "行宽 = 点阵 + 间距 + 动词 + 秒表；预览固定框内居中，配置面板在框下方三列。",
        "Row width = lattice + spacing + verb + timer; centered in the fixed preview with the three-column panel below.",
    )],
    performance: &[Bilingual::new(
        "波浪/标记/光晕全部一次 canvas 绘制；working 时每帧请求动画帧，done/error 且非受控时静止零唤醒。",
        "Wave, mark and glow paint in one canvas pass; frames run only while working, and uncontrolled done/error sleeps at zero wakeups.",
    )],
    ai_notes: &[Bilingual::new(
        "发光是同心 quad 近似而非真实高斯 box-shadow；GPUI 无文本 blur，非激活动词直接不渲染。",
        "The glow is concentric quads, not a Gaussian box-shadow; GPUI lacks text blur so inactive verbs are simply not rendered.",
    )],
};

pub struct LatticeLoaderStory {
    status: LatticeStatus,
    pattern: SharedString,
    grid: usize,
    shape: SharedString,
    color: SharedString,
    cell_size: f32,
    gap: f32,
    font_size: f32,
    step_ms: f32,
    idle_opacity: f32,
    glow: bool,
    show_timer: bool,
    elapsed: Option<f64>,
    message: SharedString,
}

impl LatticeLoaderStory {
    pub fn new() -> Self {
        Self {
            status: LatticeStatus::Working,
            pattern: "orbit".into(),
            grid: 3,
            shape: "round".into(),
            color: "".into(),
            cell_size: 6.0,
            gap: 2.0,
            font_size: 14.0,
            step_ms: 90.0,
            idle_opacity: 0.15,
            glow: false,
            show_timer: true,
            elapsed: None,
            message: "Switch status to freeze the wave and stop the timer".into(),
        }
    }
}

fn cell(e: impl IntoElement) -> gpui_kit::AnyElement {
    div().flex_1().min_w_0().child(e).into_any_element()
}
fn row(v: Vec<gpui_kit::AnyElement>) -> gpui_kit::AnyElement {
    div()
        .w_full()
        .flex()
        .items_end()
        .gap(Spacing::S3)
        .children(v)
        .into_any_element()
}

impl Render for LatticeLoaderStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let parse = |s: &str| parse_color(s, 0.).map(|v| rgba_to_hsla(hsv_to_rgb(v)));

        let pattern3 = [
            SelectOption::new("orbit", "Orbit"),
            SelectOption::new("snake", "Snake"),
            SelectOption::new("spiral", "Spiral"),
            SelectOption::new("ripple", "Ripple"),
            SelectOption::new("dots", "Dots"),
            SelectOption::new("arrow", "Arrow"),
        ];
        let pattern4 = [
            SelectOption::new("sweep", "Sweep"),
            SelectOption::new("spin", "Spin"),
            SelectOption::new("rain", "Rain"),
            SelectOption::new("pulse", "Pulse"),
            SelectOption::new("orbit4", "Orbit"),
            SelectOption::new("snake4", "Snake"),
        ];
        let pattern_options: Vec<SelectOption> = if self.grid == 4 {
            pattern4.to_vec()
        } else {
            pattern3.to_vec()
        };
        let wave: arc_ui::LatticeWave = if self.grid == 4 {
            match self.pattern.as_ref() {
                "spin" => LatticePattern::Spin.into(),
                "rain" => LatticePattern::Rain.into(),
                "pulse" => LatticePattern::Pulse.into(),
                "snake4" => LatticePattern::Snake.into(),
                "orbit4" => LatticePattern::Orbit.into(),
                _ => LatticePattern::Sweep.into(),
            }
        } else {
            match self.pattern.as_ref() {
                "snake" => LatticePattern::Snake.into(),
                "spiral" => LatticePattern::Spiral.into(),
                "ripple" => LatticePattern::Ripple.into(),
                "dots" => LatticePattern::Dots.into(),
                "arrow" => LatticePattern::Arrow.into(),
                _ => LatticePattern::Orbit.into(),
            }
        };

        let mut loader = LatticeLoader::new("lattice-demo")
            .label("Thinking")
            .done_label("Done in")
            .error_label("Failed after")
            .status(self.status)
            .wave(wave)
            .grid(self.grid)
            .shape_round(self.shape.as_ref() == "round")
            .cell_size(self.cell_size)
            .gap(self.gap)
            .font_size(self.font_size)
            .step_ms(self.step_ms)
            .idle_opacity(self.idle_opacity)
            .glow(self.glow)
            .show_timer(self.show_timer);
        if let Some(c) = parse(&self.color) {
            loader = loader.color(c);
        }
        if let Some(e) = self.elapsed {
            loader = loader.elapsed_secs(e);
        }

        let preview = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(Spacing::S5)
            .p(Spacing::S4)
            .child(loader)
            // 自定义波形示例：右上到左下的斜线扫过 + 右下角洞
            .child(
                LatticeLoader::new("lattice-custom")
                    .label("Streaming")
                    .status(self.status)
                    .wave(LatticeCells {
                        cells: vec![
                            Some(0.0),
                            Some(1.0),
                            None,
                            Some(1.0),
                            Some(2.0),
                            Some(3.0),
                            None,
                            Some(3.0),
                            Some(4.0),
                        ],
                        loop_steps: None,
                        scale: Some(1.4),
                        lit: None,
                    })
                    .cell_size(self.cell_size)
                    .gap(self.gap)
                    .step_ms(self.step_ms)
                    .idle_opacity(self.idle_opacity)
                    .glow(self.glow)
                    .show_timer(false),
            );

        macro_rules! num {
            ($f:ident, $label:literal, $lo:expr, $hi:expr, $step:expr, $precision:expr, $unit:literal) => {
                cell(
                    ScrubInput::new(concat!("ll-", stringify!($f)), $label)
                        .value(match self.$f {
                            v => v as f64,
                        })
                        .min($lo)
                        .max($hi)
                        .step($step)
                        .precision($precision)
                        .unit($unit)
                        .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                            this.$f = *v as f32;
                            cx.notify();
                        })),
                )
            };
        }

        let status_select = Select::new("ll-status", "Status")
            .options([
                SelectOption::new("working", "Working"),
                SelectOption::new("done", "Done"),
                SelectOption::new("error", "Error"),
            ])
            .value(match self.status {
                LatticeStatus::Working => "working",
                LatticeStatus::Done => "done",
                LatticeStatus::Error => "error",
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.status = match v.as_ref() {
                    "done" => LatticeStatus::Done,
                    "error" => LatticeStatus::Error,
                    _ => LatticeStatus::Working,
                };
                this.message = match this.status {
                    LatticeStatus::Working => "Wave running · timer accumulating".into(),
                    _ => "Wave dissolved into the mark · timer frozen".into(),
                };
                cx.notify();
            }));
        let grid_select = Select::new("ll-grid", "Grid")
            .options([
                SelectOption::new("3", "3 × 3"),
                SelectOption::new("4", "4 × 4"),
            ])
            .value(if self.grid == 4 { "4" } else { "3" })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.grid = if v.as_ref() == "4" { 4 } else { 3 };
                // 切换格宽时重置到该尺寸的默认图案，避免出现无效组合。
                this.pattern = if this.grid == 4 { "sweep" } else { "orbit" }.into();
                cx.notify();
            }));
        let pattern_select = Select::new("ll-pattern", "Pattern")
            .options(pattern_options)
            .value(self.pattern.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.pattern = v.clone();
                cx.notify();
            }));
        let shape_select = Select::new("ll-shape", "Shape")
            .options([
                SelectOption::new("round", "Round"),
                SelectOption::new("square", "Square"),
            ])
            .value(self.shape.clone())
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.shape = v.clone();
                cx.notify();
            }));
        let elapsed_select = Select::new("ll-clock", "Clock")
            .options([
                SelectOption::new("live", "Live timer"),
                SelectOption::new("4.1", "Controlled 4.1s"),
                SelectOption::new("68.3", "Controlled 1m 8.3s"),
            ])
            .value(match self.elapsed {
                None => "live",
                Some(e) if e < 5.0 => "4.1",
                _ => "68.3",
            })
            .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                this.elapsed = match v.as_ref() {
                    "4.1" => Some(4.1),
                    "68.3" => Some(68.3),
                    _ => None,
                };
                cx.notify();
            }));

        let panel = div()
            .id("lattice-panel")
            .test_support()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .p(Spacing::S4)
            .rounded(Radii::CONTROL)
            .border_1()
            .border_color(colors.border)
            .bg(colors.surface_raised)
            .child(
                div()
                    .text_size(Typography::TEXT_SM)
                    .font_semibold()
                    .child("Customize"),
            )
            .child(row(vec![
                cell(status_select),
                cell(grid_select),
                cell(pattern_select),
            ]))
            .child(row(vec![
                cell(shape_select),
                cell(elapsed_select),
                cell(
                    ColorPicker::new("ll-color")
                        .label("Ink")
                        .value(super::theme_color_value(&self.color, colors.foreground))
                        .on_value_change(cx.listener(|this, v: &SharedString, _, cx| {
                            this.color = v.clone();
                            cx.notify();
                        })),
                ),
            ]))
            .child(row(vec![
                num!(cell_size, "Cell", 3., 14., 1., 0, "px"),
                num!(gap, "Gap", 0., 8., 1., 0, "px"),
                num!(font_size, "Font", 10., 24., 1., 0, "px"),
            ]))
            .child(row(vec![
                num!(step_ms, "Step", 30., 300., 5., 0, "ms"),
                num!(idle_opacity, "Idle", 0.05, 0.5, 0.05, 2, ""),
                cell(
                    Switch::new("ll-glow")
                        .label("Glow")
                        .checked(self.glow)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.glow = *v;
                            cx.notify();
                        })),
                ),
            ]))
            .child(row(vec![
                cell(
                    Switch::new("ll-timer")
                        .label("Show Timer")
                        .checked(self.show_timer)
                        .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                            this.show_timer = *v;
                            cx.notify();
                        })),
                ),
                cell(Button::new("ll-reset").label("Reset").on_click(cx.listener(
                    |this, _, _, cx| {
                        *this = Self::new();
                        cx.notify();
                    },
                ))),
            ]))
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );
        ComponentDocPage::new(&DOC, preview).preview_panel(panel)
    }
}
