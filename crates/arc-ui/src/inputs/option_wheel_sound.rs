//! OptionWheel 短音效：单后台线程持有输出流，队列最多一个事件，组件销毁即释放。
use std::{
    io::Cursor,
    sync::{
        Arc,
        mpsc::{SyncSender, sync_channel},
    },
};

pub(super) struct TickPlayer {
    sender: SyncSender<(Option<Arc<[u8]>>, f32)>,
}
impl TickPlayer {
    pub fn new() -> Option<Self> {
        let (sender, receiver) = sync_channel::<(Option<Arc<[u8]>>, f32)>(1);
        std::thread::Builder::new()
            .name("arc-option-tick".into())
            .spawn(move || {
                let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
                    return;
                };
                let mut previous: Option<rodio::Sink> = None;
                while let Ok((bytes, volume)) = receiver.recv() {
                    if let Some(sink) = previous.take() {
                        sink.stop();
                    }
                    let Ok(sink) = rodio::Sink::try_new(&handle) else {
                        continue;
                    };
                    sink.set_volume(volume);
                    if let Some(bytes) = bytes {
                        let Ok(source) = rodio::Decoder::new(Cursor::new(bytes)) else {
                            continue;
                        };
                        sink.append(source);
                    } else {
                        // 本地合成轻点声，无外部素材或网络依赖。
                        let samples: Vec<f32> = (0..1323)
                            .map(|i| {
                                let t = i as f32 / 44100.0;
                                (t * 1600.0 * std::f32::consts::TAU).sin()
                                    * (-t * 180.0).exp()
                                    * 0.18
                            })
                            .collect();
                        sink.append(rodio::buffer::SamplesBuffer::new(1, 44100, samples));
                    }
                    previous = Some(sink);
                }
            })
            .ok()?;
        Some(Self { sender })
    }
    pub fn play(&self, bytes: Option<Arc<[u8]>>, volume: f32) {
        let _ = self.sender.try_send((bytes, volume.clamp(0.0, 1.0)));
    }
}
