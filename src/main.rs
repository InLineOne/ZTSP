use std::sync::{Arc, Mutex};
use std::thread;
use tracing::info;

pub mod config;
pub mod consumer;
pub mod stream;
pub mod types;
mod video_device;
mod picture;

use crate::types::{DecodeSlot, SampleReceiver};

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .init();
    info!("启动监控预览（纯软解模式）");

    let urls = config::load_rtsp_urls();

    let (rx_tx, rx_rx) = std::sync::mpsc::channel::<anyhow::Result<Vec<SampleReceiver>>>();
    thread::spawn(move || {
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                let _ = rx_tx.send(Err(e.into()));
                return;
            }
        };

        rt.block_on(async move {
            let res = stream::init(urls).await;
            let _ = rx_tx.send(res);
            std::future::pending::<()>().await;
        });
    });

    let receivers = rx_rx.recv()??;
    let slots: Vec<Arc<Mutex<Option<DecodeSlot>>>> =
        (0..receivers.len()).map(|_| Arc::new(Mutex::new(None))).collect();
    let app_slots = slots.clone();

    let native_options = eframe::NativeOptions::default();

    eframe::run_native(
        "监控软解预览",
        native_options,
        Box::new(move |cc| {
            let e_gui_ctx = cc.egui_ctx.clone();

            for (stream_id, (rx, slot)) in
                receivers.into_iter().zip(slots.into_iter()).enumerate()
            {
                consumer::spawn_h264_decode_worker(
                    stream_id,
                    rx,
                    slot,
                    e_gui_ctx.clone(),
                );
            }

            Ok(Box::new(consumer::MonitorApp::new(app_slots)))
        }),
    )
        .map_err(|e| anyhow::anyhow!("e_frame 运行失败: {e}"))?;

    Ok(())
}