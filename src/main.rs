mod app;
mod core;
mod fs;
mod ui;

use app::WorkspaceMeshApp;

fn main() -> eframe::Result<()> {
    env_logger::init();
    log::info!("Workspace Mesh Explorer starting...");

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Workspace Mesh Explorer",
        native_options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(WorkspaceMeshApp::default()))
        }),
    )
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Add Noto Sans for comprehensive Unicode support
    // This includes Latin, Cyrillic, Greek, Arabic, Hebrew, Devanagari, etc.
    fonts.font_data.insert(
        "noto_sans".to_owned(),
        egui::FontData::from_static(include_bytes!("../fonts/NotoSans-Regular.ttf")),
    );

    // Add Noto Sans CJK SC for Chinese, Japanese, Korean
    fonts.font_data.insert(
        "noto_sans_cjk".to_owned(),
        egui::FontData::from_static(include_bytes!("../fonts/NotoSansSC-Regular.ttf")),
    );

    // Add Noto Sans Mono for monospace (code viewing)
    fonts.font_data.insert(
        "noto_mono".to_owned(),
        egui::FontData::from_static(include_bytes!("../fonts/NotoSansMono-Regular.ttf")),
    );

    // Configure font families with fallback chain
    // Proportional fonts (UI text)
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .clear();
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .extend(vec!["noto_sans".to_owned(), "noto_sans_cjk".to_owned()]);

    // Monospace fonts (code/file content)
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .clear();
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .extend(vec!["noto_mono".to_owned(), "noto_sans_cjk".to_owned()]);

    ctx.set_fonts(fonts);
}
