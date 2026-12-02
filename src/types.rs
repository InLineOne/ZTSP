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
