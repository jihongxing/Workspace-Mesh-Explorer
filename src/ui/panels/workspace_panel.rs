use crate::core::models::ProjectStatus;
use eframe::egui;

/// Render the workspace/project panel
pub fn render(ui: &mut egui::Ui, state: &mut crate::app::state::AppState) {
    ui.heading("Projects");
    ui.separator();

    // Collect project data to avoid borrow checker issues
    let projects: Vec<_> = state
        .workspace
        .projects()
        .iter()
        .map(|(id, project)| (id.clone(), project.name.clone(), project.status.clone()))
        .collect();
    let active_id = state.workspace.active_project_id().map(|s| s.to_string());

    if projects.is_empty() {
        // Empty state UI
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            crate::ui::icons::folder_icon(ui, false, 42.0);
            ui.add_space(10.0);
            ui.label(egui::RichText::new("No projects yet").strong());
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Add a project to get started")
                    .small()
                    .color(egui::Color32::GRAY),
            );
        });
    } else {
        let mut switch_to: Option<String> = None;
        let mut remove_project: Option<String> = None;

        for (id, name, status) in projects {
            let is_active = active_id.as_deref() == Some(id.as_str());

            ui.horizontal(|ui| {
                // Active indicator
                crate::ui::icons::active_marker(ui, is_active, 12.0);

                // Project name with status color
                let text = match status {
                    ProjectStatus::Active => egui::RichText::new(&name),
                    ProjectStatus::Changed => {
                        egui::RichText::new(&name).color(egui::Color32::YELLOW)
                    }
                    ProjectStatus::Broken => egui::RichText::new(&name).color(egui::Color32::RED),
                };

                let response = ui.selectable_label(is_active, text);
                if response.clicked() {
                    switch_to = Some(id.clone());
                }

                response.context_menu(|ui| {
                    if ui.button("Remove Project").clicked() {
                        remove_project = Some(id.clone());
                        ui.close_menu();
                    }
                });
            });
        }

        // Apply project switch after iteration
        if let Some(id) = switch_to {
            let _ = state.switch_project(&id);
        }

        if let Some(id) = remove_project {
            let _ = state.remove_project(&id);
        }
    }

    ui.add_space(10.0);

    if ui.button("+ Add Project").clicked() {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            match state.add_project(path.clone()) {
                Ok(id) => log::info!("Successfully added project: {}", id),
                Err(e) => log::error!("Failed to add project: {}", e),
            }
        }
    }
}
