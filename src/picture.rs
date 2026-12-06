use std::sync::{Arc, Mutex};
use std::thread;

use eframe::egui;
use openh264::decoder::Decoder;
use openh264::formats::YUVSource;
use tracing::{error, info, warn};

use crate::types::{DecodeSlot, DecodedFrame, SampleReceiver, VideoSample};

pub async fn main_windows() -> anyhow::Result<()> {
    Ok(())
}

pub async fn spawn_h264_decode_worker(
    stream_id: usize,
    mut rx: SampleReceiver,
    latest_slot: Arc<Mutex<Option<DecodeSlot>>>,
    egui_ctx: egui::Context,
) {
    thread::spawn(move || {
        let mut decoder = match Decoder::new() {
            Ok(dec) => dec,
            Err(e) => {
                error!("流 {stream_id} 创建 openh264 软解器失败: {e:?}");
                return;
            }
        };
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                error!("流 {stream_id} 创建解码等待运行时失败: {e}");
                return;
            }
        };

        let mut seq: u64 = 0;

        rt.block_on(async move {
            let mut last_ts: Option<i64> = None;
            loop {
                if rx.changed().await.is_err() {
                    warn!("流 {stream_id} 发送端已关闭，解码循环退出");
                    break;
                }

                let sample_opt: Option<VideoSample> = {
                    let guard = rx.borrow_and_update();
                    guard.clone()
                };

                match sample_opt {
                    None => {
                        last_ts = None;
                    }
                    Some(sample) => {
                        if sample.payload.is_empty() || last_ts == Some(sample.timestamp_90k) {
                            continue;
                        }
                        last_ts = Some(sample.timestamp_90k);

                        match decoder.decode(&sample.payload) {
                            Ok(Some(yuv)) => {
                                let (width, height) = yuv.dimensions();
                                let mut rgba = vec![0u8; width * height * 4];
                                yuv.write_rgba8(&mut rgba);

                                seq += 1;
                                if let Ok(mut guard) = latest_slot.lock() {
                                    *guard = Some(DecodeSlot {
                                        frame: DecodedFrame {
                                            width,
                                            height,
                                            rgba: Arc::new(rgba),
                                        },
                                        seq,
                                    });
                                }
                                egui_ctx.request_repaint();
                            }
                            Ok(None) => {}
                            Err(err) => {
                                error!("流 {stream_id} H.264 软解失败: {err:?}");
                            }
                        }
                    }
                }
            }
        });

        info!("流 {stream_id} picture 软解线程已退出");
    });
}
