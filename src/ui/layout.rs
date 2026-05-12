use eframe::egui;

/// Render the three-panel layout
pub fn render_layout(ctx: &egui::Context, state: &mut crate::app::state::AppState) {
    // Left panel: Workspace/Project panel
    egui::SidePanel::left("workspace_panel")
        .default_width(200.0)
        .resizable(true)
        .show(ctx, |ui| {
            crate::ui::panels::workspace_panel::render(ui, state);
        });

    // Middle panel: File tree panel
    egui::SidePanel::left("file_tree_panel")
        .default_width(250.0)
        .resizable(true)
        .show(ctx, |ui| {
            crate::ui::panels::file_tree_panel::render(ui, state);
        });

    // Right panel: Viewer panel (central area)
    egui::CentralPanel::default().show(ctx, |ui| {
        crate::ui::panels::viewer_panel::render(ui, state);
    });
}
