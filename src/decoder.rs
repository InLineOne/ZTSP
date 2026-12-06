use std::borrow::Cow;
use std::sync::{Arc, Mutex};
use std::thread;
use eframe::egui;
use openh264::decoder::Decoder;
use openh264::formats::YUVSource;
use tracing::{error, info, warn};
use crate::types::{DecodeSlot, DecodedFrame, SampleReceiver, VideoSample};

pub fn spawn_h264_decode_worker(
    stream_id: usize,
    mut rx: SampleReceiver,
    latest_slot: Arc<Mutex<Option<DecodeSlot>>>,
    e_gui_ctx: egui::Context,
) {
    thread::spawn(move || {
        let mut decoder = match Decoder::new() {
            Ok(dec) => dec,
            Err(e) => {
                error!("流 {stream_id} 创建 open_h264 软解器失败: {e:?}");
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
            loop {
                if rx.changed().await.is_err() {
                    warn!("流 {stream_id} 发送端已关闭，解码线程退出");
                    break;
                }

                // 只取当前最新一帧，卡顿时自动跳过积压旧帧
                let sample_opt: Option<VideoSample> = {
                    let guard = rx.borrow_and_update();
                    guard.clone()
                };

                let Some(sample) = sample_opt else {
                    continue;
                };

                if sample.payload.is_empty() {
                    continue;
                }

                let annex_b = ensure_annex_b(&sample.payload);

                match decoder.decode(&annex_b) {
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
                        e_gui_ctx.request_repaint();
                    }
                    Ok(None) => {
                        // 需要更多 N_ALU（如 SPS/PPS）才能输出首帧，属正常现象
                    }
                    Err(err) => {
                        // 节流：每 30 次失败才打一次，避免日志刷屏
                        static ERR_CNT: std::sync::atomic::AtomicU64 =
                            std::sync::atomic::AtomicU64::new(0);
                        let n = ERR_CNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if n % 30 == 0 {
                            error!(
                                "流 {stream_id} H.264 软解失败 (第 {} 次): {err:?}, head16={:?}",
                                n + 1,
                                &annex_b[..annex_b.len().min(16)]
                            );
                        }
                    }
                }
            }
        });

        info!("流 {stream_id} 软解线程已退出");
    });
}

fn avc_c_to_annex_b(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 16);
    let mut i = 0;

    while i + 4 <= payload.len() {
        let len = u32::from_be_bytes([payload[i], payload[i + 1], payload[i + 2], payload[i + 3]])
            as usize;
        i += 4;
        if len == 0 || i + len > payload.len() {
            // 兜底：若长度异常，避免越界 panic
            break;
        }
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        out.extend_from_slice(&payload[i..i + len]);
        i += len;
    }

    out
}

fn ensure_annex_b(payload: &[u8]) -> Cow<'_, [u8]> {
    // 若已经是 Annex-B 格式，直接复用，避免多余拷贝
    if payload.starts_with(&[0x00, 0x00, 0x01]) || payload.starts_with(&[0x00, 0x00, 0x00, 0x01]) {
        return Cow::Borrowed(payload);
    }
    Cow::Owned(avc_c_to_annex_b(payload))
}