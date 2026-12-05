//! 可选本地视频帧源。仅显式配置video_src才启动解码；不采集摄像头，不访问网络。
use arc_graphics3d::ReflectiveTexture;
use std::{
    io::Read,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
#[derive(Default)]
pub(super) struct VideoState {
    pub frame: Option<ReflectiveTexture>,
    pub revision: u64,
    pub error: Option<String>,
    pub ended: bool,
}
pub(super) struct VideoReader {
    pub state: Arc<Mutex<VideoState>>,
    child: Arc<Mutex<Option<Child>>>,
    cancel: Arc<AtomicBool>,
}
impl VideoReader {
    pub fn start(path: &str) -> Self {
        let state = Arc::new(Mutex::new(VideoState::default()));
        let child = Arc::new(Mutex::new(None::<Child>));
        let cancel = Arc::new(AtomicBool::new(false));
        let reader = Self {
            state: state.clone(),
            child: child.clone(),
            cancel: cancel.clone(),
        };
        let path = path.to_owned();
        std::thread::spawn(move || {
            let fail = |message: String| {
                let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                s.error = Some(message);
                s.ended = true;
            };
            if !std::path::Path::new(&path).is_file() {
                fail("仅支持存在的本地视频路径；无效路径已回退软棚".into());
                return;
            }
            let executable = std::env::var_os("ARC_FFMPEG").unwrap_or_else(|| "ffmpeg".into());
            let result = Command::new(executable)
                .args([
                    "-nostdin",
                    "-loglevel",
                    "error",
                    "-protocol_whitelist",
                    "file,pipe",
                    "-re",
                    "-stream_loop",
                    "-1",
                    "-i",
                    &path,
                    "-an",
                    "-vf",
                    "scale=192:288:force_original_aspect_ratio=increase,crop=192:288,fps=24",
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                    "pipe:1",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn();
            let mut process = match result {
                Ok(c) => c,
                Err(e) => {
                    fail(format!(
                        "视频解码不可用：{e}；请配置ARC_FFMPEG，当前回退软棚"
                    ));
                    return;
                }
            };
            let mut stdout = process.stdout.take().expect("已配置stdout管道");
            {
                let mut slot = child.lock().unwrap_or_else(|e| e.into_inner());
                if cancel.load(Ordering::Acquire) {
                    let _ = process.kill();
                    let _ = process.wait();
                    return;
                }
                *slot = Some(process);
            }
            loop {
                let mut bytes = vec![0; 192 * 288 * 4];
                if stdout.read_exact(&mut bytes).is_err() {
                    break;
                }
                if cancel.load(Ordering::Acquire) {
                    break;
                }
                let frame = ReflectiveTexture::new(192, 288, bytes).ok();
                let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                s.frame = frame;
                s.revision = s.revision.wrapping_add(1);
            }
            if let Some(mut c) = child.lock().unwrap_or_else(|e| e.into_inner()).take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            if !cancel.load(Ordering::Acquire) {
                fail("视频解码已停止，回退软棚".into());
            }
        });
        reader
    }
}
impl Drop for VideoReader {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(c) = self
            .child
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_mut()
        {
            let _ = c.kill();
        }
    }
}
