use std::sync::{Arc, Mutex};

use eframe::egui;
use eframe::egui::Ui;

use crate::types::DecodeSlot;

pub struct MonitorApp {
    slots: Vec<Arc<Mutex<Option<DecodeSlot>>>>,
    last_seq_s: Vec<u64>,
    tex_handles: Vec<Option<egui::TextureHandle>>,
    /// 记录每路视频的原始宽高 (width, height)，用于按视频宽度计算比例
    frame_sizes: Vec<Option<(usize, usize)>>,
}

impl MonitorApp {
    pub fn new(slots: Vec<Arc<Mutex<Option<DecodeSlot>>>>) -> Self {
        let count = slots.len();
        Self {
            slots,
            last_seq_s: vec![0; count],
            tex_handles: vec![None; count],
            frame_sizes: vec![None; count],
        }
    }

    /// 计算每列的分配宽度：按各路视频宽度占总宽度的比例分配
    fn calc_column_widths(&self, total_width: f32) -> Vec<f32> {
        let count = self.slots.len().max(1);
        let spacing = 8.0 * (count.saturating_sub(1) as f32);
        let usable = (total_width - spacing).max(1.0);

        let default_w = usable / (count as f32);
        let weights: Vec<f32> = (0..count)
            .map(|i| match self.frame_sizes.get(i).and_then(|s| *s) {
                Some((w, _h)) if w > 0 => w as f32,
                _ => default_w,
            })
            .collect();

        let weight_sum: f32 = weights.iter().sum::<f32>().max(1.0);
        weights.into_iter().map(|w| usable * (w / weight_sum)).collect()
    }

    fn pull_latest_textures(&mut self, ctx: &egui::Context) {
        for (idx, slot_arc) in self.slots.iter().enumerate() {
            // 只在 slot 中有比 last_seq_s 更新的帧时才加锁取出
            let taken = {
                let Ok(mut guard) = slot_arc.lock() else {
                    continue;
                };
                match guard.as_ref() {
                    Some(slot) if slot.seq > self.last_seq_s[idx] => guard.take(),
                    _ => None,
                }
            };

            let Some(decoded) = taken else {
                continue;
            };

            self.last_seq_s[idx] = decoded.seq;
            let (w, h) = (decoded.frame.width, decoded.frame.height);
            if w == 0 || h == 0 || decoded.frame.rgba.len() < w * h * 4 {
                continue;
            }
            self.frame_sizes[idx] = Some((w, h));

            let image = egui::ColorImage::from_rgba_unmultiplied(
                [w, h],
                &decoded.frame.rgba[..w * h * 4],
            );

            match &mut self.tex_handles[idx] {
                Some(handle) => {
                    handle.set(image, egui::TextureOptions::LINEAR);
                }
                None => {
                    let handle = ctx.load_texture(
                        format!("cam_{}", idx),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    self.tex_handles[idx] = Some(handle);
                }
            }
            // decoded 在此处 drop，释放对 rgba Arc 的引用，方便 decoder 线程回收
        }
    }
}

impl eframe::App for MonitorApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.pull_latest_textures(&ctx);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("监控实时预览（软解）");
            ui.add_space(6.0);

            let col_widths = self.calc_column_widths(ui.available_width());
            let panel_height = ui.available_height();

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;

                for (idx, &col_w) in col_widths.iter().enumerate() {
                    let col_size = egui::vec2(col_w, panel_height);
                    ui.allocate_ui_with_layout(
                        col_size,
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_min_size(col_size);
                            ui.set_max_size(col_size);

                            ui.group(|ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(format!("摄像头 #{}", idx));

                                if let Some(Some(handle)) = self.tex_handles.get(idx) {
                                    let avail = ui.available_size();
                                    let (fw, fh) = self.frame_sizes[idx]
                                        .map(|(w, h)| (w as f32, h.max(1) as f32))
                                        .unwrap_or((16.0, 9.0));
                                    let aspect = fw / fh;

                                    let mut draw_w = avail.x.max(1.0);
                                    let mut draw_h = draw_w / aspect;
                                    if draw_h > avail.y.max(1.0) {
                                        draw_h = avail.y.max(1.0);
                                        draw_w = draw_h * aspect;
                                    }

                                    ui.image(egui::load::SizedTexture::new(
                                        handle.id(),
                                        egui::vec2(draw_w, draw_h),
                                    ));
                                } else {
                                    ui.label(format!(
                                        "等待画面... (已更新帧号: {})",
                                        self.last_seq_s.get(idx).copied().unwrap_or(0)
                                    ));
                                }
                            });
                        },
                    );
                }
            });
        });
    }
}