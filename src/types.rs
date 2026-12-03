use eframe::egui::TextureHandle;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

#[derive(Debug)]
pub struct VideoSample {
    pub stream_id: usize,
    pub timestamp_90k: i64,
    pub is_keyframe: bool,
    pub payload: Vec<u8>,
}
pub type SampleSender = watch::Sender<Option<VideoSample>>;
pub type SampleReceiver = watch::Receiver<Option<VideoSample>>;

pub(crate) struct LatestFrame {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    pub(crate) seq: u64,
}

pub struct MonitorApp {
    pub(crate) latest: Arc<Mutex<Option<LatestFrame>>>,
    pub(crate) last_seq: u64,
    pub(crate) texture: Option<TextureHandle>,
}
