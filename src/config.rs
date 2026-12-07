use std::fs;
use std::path::PathBuf;
use eframe::egui::ViewportBuilder;
use eframe::{egui, NativeOptions};
use retina::client::Credentials;

pub const fn load_rtsp_urls<'a>() -> [&'a str; 2] {
    [
        "rtsp://192.168.10.3:554/Streaming/channels/001",
        "rtsp://192.168.10.5:554/Streaming/channels/001",
    ]
}

pub fn native_option() -> NativeOptions {
    NativeOptions {
        viewport: ViewportBuilder::default()
            .with_maximized(true)
            .with_decorations(true),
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
    }
}

pub fn account_cert() -> Credentials{
    Credentials {
        username: "admin".to_string(),
        password: "Password@12".to_string(),
    }
}

pub fn apply_system_cjk_font(ctx: &egui::Context) {
    let candidates: Vec<PathBuf> = {
        #[cfg(target_os = "windows")]
        {
            vec![
                PathBuf::from(r"C:\Windows\Fonts\msyh.ttc"),   // 微软雅黑
                PathBuf::from(r"C:\Windows\Fonts\simhei.ttf"), // 黑体
                PathBuf::from(r"C:\Windows\Fonts\simsun.ttc"), // 宋体
            ]
        }
        #[cfg(target_os = "macos")]
        {
            vec![
                PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
                PathBuf::from("/System/Library/Fonts/STHeiti Light.ttc"),
                PathBuf::from("/System/Library/Fonts/Hiragino Sans GB.ttc"),
            ]
        }
        #[cfg(target_os = "linux")]
        {
            vec![
                PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
                PathBuf::from("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc"),
                PathBuf::from("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc"),
                PathBuf::from("/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf"),
            ]
        }
    };

    for path in candidates {
        if let Ok(bytes) = fs::read(&path) {
            let mut fonts = egui::FontDefinitions::default();
            let font_name = "system_cjk".to_owned();

            fonts.font_data.insert(
                font_name.clone(),
                egui::FontData::from_owned(bytes).into(),
            );

            // 放到最前面，确保中文优先使用系统字体，英文/数字/符号仍可回退到默认字体
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, font_name.clone());

            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, font_name);

            ctx.set_fonts(fonts);
            return;
        }
    }
}