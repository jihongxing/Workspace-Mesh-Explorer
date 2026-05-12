use crate::core::models::FileTreeNode;
use crate::core::models::ViewerContent;
use crate::fs::reader::{FileReader, ReadMode};
use crate::ui::syntax::SyntaxHighlighter;
use eframe::egui;
use std::path::PathBuf;

/// Selected files state
#[derive(Default)]
pub struct FileTreeState {
    pub selected_files: Vec<PathBuf>,
}

/// Render the file tree panel
pub fn render(ui: &mut egui::Ui, state: &mut crate::app::state::AppState) {
    ui.heading("File Tree");
    ui.separator();

    // Collect file open requests (single or batch)
    let mut files_to_open: Vec<(PathBuf, ViewerContent)> = Vec::new();

    // Get active project
    if let Some(project) = state.workspace.active_project_mut() {
        // Check if file tree needs to be loaded
        if project.file_tree.is_none() {
            // Load file tree
            match crate::fs::indexer::Indexer::scan_directory(&project.path) {
                Ok(tree) => {
                    project.file_tree = Some(tree);
                }
                Err(e) => {
                    ui.label(format!("Error loading file tree: {}", e));
                    return;
                }
            }
        }

        // Render file tree
        if let Some(ref mut tree) = project.file_tree {
            egui::ScrollArea::vertical().show(ui, |ui| {
                render_tree_node(ui, tree, 0, &mut files_to_open);
            });
        }
    } else {
        // Empty state when no project is selected
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            crate::ui::icons::folder_icon(ui, false, 42.0);
            ui.add_space(10.0);
            ui.label(egui::RichText::new("No project selected").strong());
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Select a project from the workspace panel")
                    .small()
                    .color(egui::Color32::GRAY),
            );
        });
    }

    // Process file open requests after releasing borrow
    if !files_to_open.is_empty() {
        state.tab_manager.open_files(files_to_open);
    }
}

/// Render a single tree node recursively
fn render_tree_node(
    ui: &mut egui::Ui,
    node: &mut FileTreeNode,
    depth: usize,
    files_to_open: &mut Vec<(PathBuf, ViewerContent)>,
) {
    let indent = depth as f32 * 16.0;

    ui.horizontal(|ui| {
        ui.add_space(indent);

        if node.is_dir {
            // Directory node with expand/collapse
            if crate::ui::icons::disclosure_button(ui, node.is_expanded, 16.0).clicked() {
                node.is_expanded = !node.is_expanded;
            }
            crate::ui::icons::folder_icon(ui, node.is_expanded, 18.0);
            ui.label(&node.name);
        } else {
            // File node
            ui.add_space(20.0); // Space for alignment

            let file_type = SyntaxHighlighter::get_file_type(&node.path);
            crate::ui::icons::file_icon(ui, file_type, 18.0);
            let response = ui.selectable_label(false, &node.name);
            crate::ui::icons::file_type_badge(ui, file_type);

            // Handle double-click to open file
            if response.double_clicked() {
                log::info!("File double-clicked: {}", node.path.display());

                match FileReader::read_for_viewer(&node.path, ReadMode::Default) {
                    Ok(content) => files_to_open.push((node.path.clone(), content)),
                    Err(e) => {
                        log::error!("Failed to open file: {}", e);
                    }
                }
            }

            // Handle single click for selection
            if response.clicked() {
                log::info!("File selected: {}", node.path.display());
                // TODO: Handle multi-select with Ctrl/Shift
            }

            // Handle right-click for context menu
            let node_path = node.path.clone();
            response.context_menu(|ui| {
                if ui.button("Open").clicked() {
                    match FileReader::read_for_viewer(&node_path, ReadMode::Default) {
                        Ok(content) => files_to_open.push((node_path.clone(), content)),
                        Err(e) => {
                            log::error!("Failed to open file: {}", e);
                        }
                    }
                    ui.close_menu();
                }
                if ui.button("Reveal in System").clicked() {
                    log::info!("Reveal in system: {}", node_path.display());
                    ui.close_menu();
                }
                if ui.button("Copy Path").clicked() {
                    log::info!("Copy path: {}", node_path.display());
                    ui.close_menu();
                }
            });
        }
    });

    // Render children if expanded (lazy rendering optimization)
    if node.is_dir && node.is_expanded {
        // Only render visible children within scroll area
        let children_count = node.children.len();
        if children_count > 0 {
            for child in &mut node.children {
                render_tree_node(ui, child, depth + 1, files_to_open);
            }
        }
    }
}
