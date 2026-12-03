use std::time::Duration;
use log::{debug};
use crate::types::SampleReceiver;

pub async fn render_consumer_loop(mut receivers: Vec<SampleReceiver>) {
    let mut interval = tokio::time::interval(Duration::from_millis(33));

    loop {
        interval.tick().await;

        for (idx, rx) in receivers.iter_mut().enumerate() {
            let current = rx.borrow_and_update();
            if let Some(sample) = current.as_ref() {
                debug!("？？？？？？？？？？？？？？？？？？？？？？[{}]: {:?}", idx, sample);
                if !sample.payload.is_empty() {
                    debug!(
                        "[渲染槽位 {}] 流={} 收到最新帧 ts={} 字节数={}",
                        idx,
                        sample.stream_id,
                        sample.timestamp_90k,
                        sample.payload.len()
                    );
                }
            }
        }
    }
}
