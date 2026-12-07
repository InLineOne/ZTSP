use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::watch;

#[derive(Debug, Clone)]
pub struct VideoSample {
    pub stream_id: usize,
    pub timestamp_90k: i64,
    pub is_keyframe: bool,
    pub payload: Vec<u8>,
}

pub type SampleSender = watch::Sender<Option<VideoSample>>;
pub type SampleReceiver = watch::Receiver<Option<VideoSample>>;

#[derive(Debug, Clone)]
pub struct DecodedFrame {
    pub width: usize,
    pub height: usize,
    pub rgba: Arc<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct DecodeSlot {
    pub frame: DecodedFrame,
    pub seq: u64,
}
/// 简易 RGBA 缓冲池：优先复用已释放的 Vec<u8>
pub struct RgbaPool {
    pub(crate) buffers: VecDeque<Vec<u8>>,
    pub(crate) max_cap: usize,
}