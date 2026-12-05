//! 音乐播放器展示页：按用户提供的完整播放器参考图实现，不替换 Arc ElasticSlider。
use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};
use arc_tokens::{ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{
    Button, ButtonSize, ButtonVariant, MusicPlayer, MusicPlayerConfig, MusicPlayerEvent,
    MusicPlayerState, MusicTrack, ScrubInput, Switch,
};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement, Render, SharedString,
    Styled, TestSupportExt as _, Window, base::StyledExt as _, div,
};

const DOC: ComponentDoc = ComponentDoc {
    id: "music-player",
    stage: "P4",
    registry_id: "music-player",
    name: Bilingual::new("音乐播放器", "Music player"),
    description: Bilingual::new(
        "完整音乐播放器：封面、歌曲信息、进度与时间、播放/暂停、切歌及音量。参考用户提供的播放器截图，本地设计；不是滑块展示页。",
        "A complete music player with artwork, track metadata, seek/time, transport and volume controls. Local design based on the supplied player reference, not a slider demo.",
    ),
    preview_code: r#"MusicPlayer::new("player")
    .track(MusicTrack::new("Cirrus", "Open Skies", 216.0).cover(cover))
    .state(state)
    .on_event(cx.listener(|this, event: &MusicPlayerEvent, _, cx| {
        this.state.apply(*event, 216.0);
        cx.notify();
    }))"#,
    when_to_use: &[Bilingual::new(
        "歌曲、播客或音频预览的播放控制。",
        "Playback controls for music, podcasts and audio previews.",
    )],
    when_not_to_use: &[Bilingual::new(
        "纯数值参数或单独的滑块输入；此场景使用 Slider / ElasticSlider。",
        "Numeric parameters or standalone slider inputs; use Slider / ElasticSlider instead.",
    )],
    usage_intro: Bilingual::new(
        "播放器负责界面与事件，音频后端由宿主接入。非受控可使用 default_state；受控使用 state / on_event。",
        "The player provides UI and events; the host supplies audio playback. Use default_state for local state or state/on_event for controlled usage.",
    ),
    usage_code: r#"use arc_ui::{MusicPlayer, MusicPlayerState, MusicTrack};
MusicPlayer::new("player")
    .track(MusicTrack::new("Cirrus", "Open Skies", 216.0))
    .default_state(MusicPlayerState { position: 85.0, ..Default::default() })"#,
    api_props: &[
        ApiPropDoc {
            name: "track",
            ty: "MusicTrack",
            default: "Cirrus / Open Skies / 216s",
            description: Bilingual::new(
                "title、artist、duration（秒）、cover（图片源）。",
                "title, artist, duration in seconds and optional cover image source.",
            ),
        },
        ApiPropDoc {
            name: "state / default_state",
            ty: "MusicPlayerState",
            default: "paused / 0s / 65%",
            description: Bilingual::new(
                "播放、当前秒数、音量和静音状态。",
                "Playing, position in seconds, volume and muted state.",
            ),
        },
        ApiPropDoc {
            name: "on_event",
            ty: "Fn(&MusicPlayerEvent, ...)",
            default: "None",
            description: Bilingual::new(
                "Playing / Seek / Volume / Muted / Previous / Next；切歌由宿主提供曲目。",
                "Playing / Seek / Volume / Muted / Previous / Next; the host supplies tracks.",
            ),
        },
        ApiPropDoc {
            name: "config.width",
            ty: "f32",
            default: "744",
            description: Bilingual::new(
                "最大宽度，随父容器收缩；窄屏封面与内容纵向排列。",
                "Maximum width; shrinks with the parent and stacks on narrow layouts.",
            ),
        },
        ApiPropDoc {
            name: "config.max_stretch / bounce",
            ty: "f32",
            default: "30 / 0.5",
            description: Bilingual::new(
                "内部进度和音量轨道的弹性拉伸与回弹。",
                "Elastic overscroll and bounce of the internal seek and volume tracks.",
            ),
        },
        ApiPropDoc {
            name: "config.disabled",
            ty: "bool",
            default: "false",
            description: Bilingual::new("禁用全部播放控制。", "Disable all player controls."),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "Tab / Shift+Tab",
            action: Bilingual::new(
                "在播放按钮和轨道间移动焦点。",
                "Move focus between transport buttons and sliders.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space",
            action: Bilingual::new("激活聚焦按钮。", "Activate the focused button."),
        },
        KeyBindingDoc {
            key: "Arrows / Home / End",
            action: Bilingual::new(
                "调整聚焦轨道或跳至首尾。",
                "Adjust the focused slider or jump to an endpoint.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "按钮具备播放、暂停、切歌与静音名称；轨道提供 Slider、时间/音量语义及键盘焦点。",
        "Named transport and mute buttons, slider roles, formatted time/volume and keyboard focus.",
    )],
    motion: &[Bilingual::new(
        "内部复用 arc-motion 弹簧和 Arc Button 按压反馈；减弱动画遵循全局设置。",
        "Shared arc-motion springs and Arc Button press feedback; respects global reduced motion.",
    )],
    responsive: &[Bilingual::new(
        "封面随容器缩小，窄屏纵排。固定预览框和下方三列参数面板保持独立。",
        "Smaller artwork and stacked narrow layouts, inside a fixed preview with a three-column settings panel below.",
    )],
    performance: &[Bilingual::new(
        "轨道弹簧收敛后停止刷新；展示页仅在演示播放时持续更新时间。",
        "Slider refresh stops after springs settle; the demo advances time only while playing.",
    )],
    ai_notes: &[Bilingual::new(
        "此页是完整播放器，不提供 Slider/Player 模式切换。不解码或播放音频；进度计时仅演示。封面取自用户参考图。",
        "A full player without a Slider/Player demo switch. No audio decoding/playback; time advancement is a demo. Artwork is taken from the user reference.",
    )],
};

pub struct MusicPlayerStory {
    config: MusicPlayerConfig,
    state: MusicPlayerState,
    cover: gpui_kit::ImageSource,
    track_index: usize,
    last_tick: Option<f64>,
    message: SharedString,
    revision: u64,
}
impl MusicPlayerStory {
    pub fn new() -> Self {
        Self {
            config: Default::default(),
            state: MusicPlayerState {
                position: 85.0,
                ..Default::default()
            },
            cover: std::sync::Arc::new(gpui_kit::Image::from_bytes(
                gpui_kit::ImageFormat::Png,
                include_bytes!("../../assets/music-player-cover.png").to_vec(),
            ))
            .into(),
            track_index: 0,
            last_tick: None,
            message: "交互演示 · 不播放音频".into(),
            revision: 0,
        }
    }
    fn track(&self) -> MusicTrack {
        let (title, artist, duration) = [
            ("Cirrus", "Open Skies", 216.0),
            ("Afterglow", "Open Skies", 248.0),
            ("Blue Hour", "Open Skies", 192.0),
        ][self.track_index];
        MusicTrack::new(title, artist, duration).cover(self.cover.clone())
    }
    fn event(&mut self, event: MusicPlayerEvent) {
        match event {
            MusicPlayerEvent::Previous => self.track_index = (self.track_index + 2) % 3,
            MusicPlayerEvent::Next => self.track_index = (self.track_index + 1) % 3,
            _ => {}
        }
        self.state.apply(event, self.track().duration);
        self.last_tick = None;
        self.message = match event {
            MusicPlayerEvent::Playing(true) => "演示播放中 · 不输出音频".into(),
            MusicPlayerEvent::Playing(false) => "已暂停 · 不播放音频".into(),
            MusicPlayerEvent::Seek(v) => format!("跳转至 {v:.0} 秒").into(),
            MusicPlayerEvent::Volume(v) => format!("音量 {v:.0}%").into(),
            MusicPlayerEvent::Muted(v) => if v { "已静音" } else { "已取消静音" }.into(),
            _ => format!("当前曲目：{}", self.track().title).into(),
        };
    }
}
fn cell(control: impl IntoElement) -> AnyElement {
    div().flex_1().min_w_0().child(control).into_any_element()
}
impl Render for MusicPlayerStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let now = arc_motion::motion_now(cx);
        if self.state.playing && !self.config.disabled {
            if let Some(previous) = self.last_tick {
                self.state.position = (self.state.position + (now - previous).max(0.0) as f32)
                    .min(self.track().duration);
                if self.state.position >= self.track().duration {
                    self.state.playing = false;
                }
            }
            self.last_tick = Some(now);
            window.request_animation_frame();
        } else {
            self.last_tick = None;
        }
        let preview = div()
            .id("music-player-demo")
            .test_support()
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                MusicPlayer::new(("music-player-preview", self.revision))
                    .track(self.track())
                    .state(self.state)
                    .config(self.config.clone())
                    .on_event(cx.listener(|this, event: &MusicPlayerEvent, _, cx| {
                        this.event(*event);
                        cx.notify();
                    })),
            );
        let stretch = ScrubInput::new("rb-config-max_stretch", "弹性拉伸")
            .value(self.config.max_stretch as f64)
            .min(0.0)
            .max(80.0)
            .step(1.0)
            .precision(0)
            .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                this.config.max_stretch = *v as f32;
                cx.notify();
            }));
        let bounce = ScrubInput::new("rb-config-bounce", "回弹强度")
            .value(self.config.bounce as f64)
            .min(0.0)
            .max(0.95)
            .step(0.05)
            .precision(2)
            .on_value_change(cx.listener(|this, v: &f64, _, cx| {
                this.config.bounce = *v as f32;
                cx.notify();
            }));
        let disabled = Switch::new("music-player-disabled")
            .label("禁用播放器")
            .checked(self.config.disabled)
            .on_checked_change(cx.listener(|this, v: &bool, _, cx| {
                this.config.disabled = *v;
                this.last_tick = None;
                cx.notify();
            }));
        let panel = div()
            .id("music-player-panel")
            .test_support()
            .w_full()
            .min_w_0()
            .p(Spacing::S4)
            .rounded(Radii::CONTROL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .flex()
            .flex_col()
            .gap(Spacing::S3)
            .child(
                div()
                    .font_semibold()
                    .text_size(Typography::TEXT_SM)
                    .child("播放器设置"),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_end()
                    .gap(Spacing::S3)
                    .children([cell(stretch), cell(bounce), cell(disabled)]),
            );
        let controls = div()
            .flex()
            .items_center()
            .gap(Spacing::S3)
            .child(
                Button::new("music-player-reset")
                    .label("重置")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let revision = this.revision + 1;
                        *this = Self::new();
                        this.revision = revision;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_size(Typography::TEXT_XS)
                    .text_color(colors.text_muted)
                    .child(self.message.clone()),
            );
        ComponentDocPage::new(&DOC, preview)
            .preview_controls(controls)
            .preview_panel(panel)
    }
}
