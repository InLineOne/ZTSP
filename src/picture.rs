use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use eframe::{egui, CreationContext, Frame};
use crate::types::MonitorApp;
use eframe::egui::{ColorImage, TextureOptions, Ui, ViewportBuilder};

pub async fn main_windows() -> anyhow::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_maximized(true),
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        renderer: Default::default(),
        run_and_return: false,
        event_loop_builder: None,
        window_builder: None,
        centered: false,
        wgpu_options: Default::default(),
        persist_window: false,
        system_font_fallback: false,
        persistence_path: None,
        dithering: false,
        clipboard_shortcuts: false,
        dispatch_timers_before_paint: false,
    };

    eframe::run_native(
        "ZTLS",
        native_options,
        Box::new(|x| Ok(Box::new(MonitorApp::new(x)))),
    )?;
    Ok(())
}

impl MonitorApp {
    pub fn new(cc: &CreationContext<'_>) -> Self {
        let latest = Arc::new(Mutex::new(None));
        let tx_latest = Arc::clone(&latest);
        let e_gui_ctx = cc.egui_ctx.clone();

        let _render_state = cc.wgpu_render_state.clone();

        let _handle = thread::spawn(move || {
            let mut seq: u64 = 0;
            loop {
                let nal_chunk: &[u8] = &[];
                if nal_chunk.is_empty() {
                    thread::sleep(Duration::from_millis(10));
                    continue;
                }

                let width = 1280u32;
                let height = 720u32;
                let rgba = vec![0u8; (width * height * 4) as usize];

                seq += 1;

                if let Ok(mut guard) = tx_latest.lock() {
                    *guard = Some(crate::types::LatestFrame {
                        width,
                        height,
                        rgba,
                        seq,
                    });
                }
                e_gui_ctx.request_repaint();
            }
        });
        Self {
            latest,
            last_seq: 0,
            texture: None,
        }
    }
}

impl eframe::App for MonitorApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let maybe_new: Option<(u64, usize, usize, Vec<u8>)> =
            self.latest.lock().ok().and_then(|guard| {
                guard.as_ref().and_then(|l| {
                    if l.seq > self.last_seq {
                        Some((l.seq, l.width as usize, l.height as usize, l.rgba.clone()))
                    } else {
                        None
                    }
                })
            });
        if let Some((seq, w, h, rgba)) = maybe_new {
            self.last_seq = seq;
            let color_img = ColorImage::from_rgba_unmultiplied([w, h], &rgba);

            match &mut self.texture {
                Some(tex) => {
                    tex.set(color_img, TextureOptions::LINEAR);
                }
                None => {
                    self.texture =
                        Some(ui.load_texture("camera_feed", color_img, TextureOptions::LINEAR));
                }
            }
        }
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("监控实时预览");
            if let Some(tex) = &self.texture {
                let avail = ui.available_size();
                ui.image((tex.id(), avail));
            } else {
                ui.label("No texture");
            }
        });
    }
}
