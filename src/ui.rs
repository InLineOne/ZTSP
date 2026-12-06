use std::sync::{Arc, Mutex};

use eframe::egui;
use eframe::egui::Ui;

use crate::types::DecodeSlot;

pub struct MonitorApp {
    slots: Vec<Arc<Mutex<Option<DecodeSlot>>>>,
    last_seq_s: Vec<u64>,
    tex_handles: Vec<Option<egui::TextureHandle>>,
}

impl MonitorApp {
    pub fn new(slots: Vec<Arc<Mutex<Option<DecodeSlot>>>>) -> Self {
        let count = slots.len();
        Self {
            slots,
            last_seq_s: vec![0; count],
            tex_handles: vec![None; count],
        }
    }
}

impl eframe::App for MonitorApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        for (idx, slot_arc) in self.slots.iter().enumerate() {
            let taken = {
                let mut guard = match slot_arc.lock() {
                    Ok(g) => g,
                    Err(_) => continue,
                };
                match guard.as_ref() {
                    Some(slot) if slot.seq > self.last_seq_s[idx] => guard.take(),
                    _ => None,
                }
            };

            if let Some(decoded) = taken {
                self.last_seq_s[idx] = decoded.seq;
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [decoded.frame.width, decoded.frame.height],
                    &decoded.frame.rgba,
                );

                match &mut self.tex_handles[idx] {
                    Some(handle) => {
                        handle.set(image, egui::TextureOptions::LINEAR);
                    }
                    None => {
                        let handle = ui.ctx().load_texture(
                            format!("cam_{}", idx),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.tex_handles[idx] = Some(handle);
                    }
                }
            }
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("监控实时预览（软解）");
            ui.columns(self.slots.len().max(1), |cols| {
                for (idx, col) in cols.iter_mut().enumerate() {
                    col.group(|ui| {
                        ui.label(format!("摄像头 #{}", idx));
                        if let Some(Some(handle)) = self.tex_handles.get(idx) {
                            let size = ui.available_size();
                            ui.image(egui::load::SizedTexture::new(handle.id(), size));
                        } else {
                            ui.label(format!(
                                "等待画面... (已更新帧号: {})",
                                self.last_seq_s.get(idx).copied().unwrap_or(0)
                            ));
                        }
                    });
                }
            });
        });
    }
}
