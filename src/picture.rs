use eframe::Frame;
use eframe::egui::{Ui, ViewportBuilder};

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
        Box::new(|_x| Ok(Box::new(ZtlsApp::default()))),
    )?;
    Ok(())
}

#[derive(Default)]
struct ZtlsApp {
    _test: usize,
}

impl ZtlsApp {
    // fn stream(){
    //
    // }
}

impl eframe::App for ZtlsApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        ui.horizontal(|_ui| {

        });
    }
}
