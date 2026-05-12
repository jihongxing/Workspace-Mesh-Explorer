use eframe::egui;

/// Render the viewer area
pub fn render(ui: &mut egui::Ui, _state: &mut crate::app::state::AppState) {
    ui.heading("Viewer");
    ui.separator();
    ui.label("File content will appear here");

    ui.add_space(10.0);

    // Placeholder for tabs and content
    ui.label("No files open");
}
