use crate::core::models::ViewerContent;
use crate::fs::reader::{FileReader, ReadMode};
use crate::ui::split::SplitDirection;
use crate::ui::syntax::SyntaxHighlighter;
use eframe::egui;
use std::path::PathBuf;

/// Render the viewer panel with tabs
pub fn render(ui: &mut egui::Ui, state: &mut crate::app::state::AppState) {
    ui.heading("Viewer");

    // Split screen controls
    ui.horizontal(|ui| {
        if ui.button("Horizontal Split").clicked() {
            state.split_state.toggle_horizontal();
        }
        if ui.button("Vertical Split").clicked() {
            state.split_state.toggle_vertical();
        }

        ui.separator();

        // Line numbers toggle
        ui.checkbox(&mut state.show_line_numbers, "Line Numbers");

        ui.label(format!("Split: {:?}", state.split_state.direction));
    });

    ui.separator();

    // Render based on split direction
    match state.split_state.direction {
        SplitDirection::None => {
            render_single_view(ui, state);
        }
        SplitDirection::Horizontal => {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() * state.split_state.split_ratio);
                    render_single_view(ui, state);
                });
                ui.separator();
                ui.vertical(|ui| {
                    render_single_view(ui, state);
                });
            });
        }
        SplitDirection::Vertical => {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.set_height(ui.available_height() * state.split_state.split_ratio);
                    render_single_view(ui, state);
                });
                ui.separator();
                ui.horizontal(|ui| {
                    render_single_view(ui, state);
                });
            });
        }
    }
}

/// Render a single view with tabs and content
fn render_single_view(ui: &mut egui::Ui, state: &mut crate::app::state::AppState) {
    // Collect tab data to avoid borrow checker issues
    let tabs: Vec<_> = state
        .tab_manager
        .tabs()
        .iter()
        .map(|tab| (tab.title.clone(), tab.path.clone()))
        .collect();
    let active_index = state.tab_manager.active_index();

    if tabs.is_empty() {
        // Empty state when no files are open
        ui.vertical_centered(|ui| {
            ui.add_space(50.0);
            crate::ui::icons::file_icon(ui, crate::ui::syntax::FileType::Unknown, 42.0);
            ui.add_space(10.0);
            ui.label(egui::RichText::new("No files open").strong());
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Double-click a file in the tree to open it")
                    .small()
                    .color(egui::Color32::GRAY),
            );
        });
        return;
    }

    // Render tab bar
    let mut switch_to: Option<usize> = None;
    let mut close_tab: Option<usize> = None;

    ui.horizontal(|ui| {
        for (index, (title, _path)) in tabs.iter().enumerate() {
            let is_active = active_index == Some(index);

            ui.horizontal(|ui| {
                // Tab button
                if ui.selectable_label(is_active, title).clicked() {
                    switch_to = Some(index);
                }

                // Close button
                if ui.small_button("x").clicked() {
                    close_tab = Some(index);
                }
            });
        }
    });

    // Apply tab operations after iteration
    if let Some(index) = switch_to {
        state.tab_manager.switch_tab(index);
    }
    if let Some(index) = close_tab {
        state.tab_manager.close_tab(index);
    }

    ui.separator();

    // Status prompt area
    let mut open_request: Option<(PathBuf, ReadMode)> = None;
    let active_tab = state.tab_manager.active_tab().cloned();

    if let Some(tab) = active_tab.as_ref() {
        let tab_path = tab.path.clone();
        let tab_state = tab.state.clone();
        let file_type = SyntaxHighlighter::get_file_type(&tab_path);

        ui.horizontal(|ui| {
            crate::ui::icons::file_icon(ui, file_type, 18.0);
            ui.label(tab_path.display().to_string());
            crate::ui::icons::file_type_badge(ui, file_type);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if matches!(&tab.content, ViewerContent::Notice(notice) if notice.can_force_open)
                    || matches!(&tab.content, ViewerContent::Hex { .. })
                {
                    if ui.button("Force Open").clicked() {
                        open_request = Some((tab_path.clone(), ReadMode::ForceText));
                    }
                    ui.separator();
                }

                if matches!(&tab.content, ViewerContent::Notice(notice) if notice.can_open_hex) {
                    if ui.button("Hex View").clicked() {
                        open_request = Some((tab_path.clone(), ReadMode::HexPreview));
                    }
                    ui.separator();
                }

                // Reload button for modified or deleted files
                if tab_state != crate::core::models::FileState::Clean {
                    if ui.button("Reload").clicked() {
                        open_request = Some((tab_path.clone(), ReadMode::Default));
                    }
                    ui.separator();
                }

                if matches!(
                    &tab.content,
                    ViewerContent::Text {
                        is_forced: true,
                        ..
                    }
                ) {
                    ui.label(
                        egui::RichText::new("Forced")
                            .small()
                            .color(egui::Color32::from_rgb(196, 122, 33)),
                    );
                    ui.separator();
                }

                if matches!(&tab.content, ViewerContent::Hex { .. }) {
                    ui.label(
                        egui::RichText::new("Hex")
                            .small()
                            .color(egui::Color32::from_rgb(79, 113, 186)),
                    );
                    ui.separator();
                }

                match tab_state {
                    crate::core::models::FileState::Clean => {
                        ui.label("Clean");
                    }
                    crate::core::models::FileState::Dirty => {
                        ui.label("Modified");
                    }
                    crate::core::models::FileState::Deleted => {
                        ui.label("Deleted");
                    }
                }
            });
        });
        ui.separator();
    }

    // Handle reload after borrowing ends
    if let Some((path, mode)) = open_request.take() {
        match FileReader::read_for_viewer(&path, mode) {
            Ok(new_content) => {
                state.tab_manager.reload_file(&path, new_content);
            }
            Err(error) => {
                log::error!("Failed to reload file {}: {}", path.display(), error);
            }
        }
    }

    // Render active tab content
    if let Some(tab) = active_tab.as_ref() {
        let file_type = SyntaxHighlighter::get_file_type(&tab.path);
        let content = tab.content.clone();
        let show_line_numbers = state.show_line_numbers;
        let tab_path = tab.path.clone();

        egui::ScrollArea::vertical().show(ui, |ui| match content {
            ViewerContent::Text {
                text,
                is_forced,
                warning,
            } => {
                ui.horizontal(|ui| {
                    ui.label(format!("Type: {}", file_type.display_name()));
                    crate::ui::icons::file_type_badge(ui, file_type);
                    if is_forced {
                        ui.label(
                            egui::RichText::new("Force Text")
                                .small()
                                .color(egui::Color32::from_rgb(196, 122, 33)),
                        );
                    }
                });
                if let Some(warning) = warning {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(warning)
                            .small()
                            .color(egui::Color32::from_rgb(163, 104, 24)),
                    );
                }
                ui.separator();

                if show_line_numbers {
                    let lines: Vec<&str> = text.lines().collect();
                    let max_line_num = lines.len().max(1);
                    let line_num_width = format!("{max_line_num}").len();

                    if lines.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{:>width$} ",
                                    1,
                                    width = line_num_width
                                ))
                                .monospace()
                                .color(egui::Color32::GRAY),
                            );
                            ui.label(egui::RichText::new("").monospace());
                        });
                    } else {
                        for (i, line) in lines.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{:>width$} ",
                                        i + 1,
                                        width = line_num_width
                                    ))
                                    .monospace()
                                    .color(egui::Color32::GRAY),
                                );
                                ui.label(egui::RichText::new(*line).monospace());
                            });
                        }
                    }
                } else {
                    ui.add(
                        egui::TextEdit::multiline(&mut text.as_str())
                            .font(egui::TextStyle::Monospace)
                            .desired_width(f32::INFINITY)
                            .interactive(false),
                    );
                }
            }
            ViewerContent::Hex {
                text,
                byte_len,
                truncated,
            } => {
                ui.horizontal(|ui| {
                    ui.label("Type: Hex Preview");
                    ui.label(
                        egui::RichText::new(format!("{} bytes", byte_len))
                            .small()
                            .color(egui::Color32::GRAY),
                    );
                    if truncated {
                        ui.label(
                            egui::RichText::new("Preview truncated")
                                .small()
                                .color(egui::Color32::from_rgb(163, 104, 24)),
                        );
                    }
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "Each row shows offset, hexadecimal bytes, and printable ASCII preview.",
                    )
                    .small()
                    .color(egui::Color32::GRAY),
                );
                ui.separator();
                ui.add(
                    egui::TextEdit::multiline(&mut text.as_str())
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .interactive(false),
                );
            }
            ViewerContent::Notice(notice) => {
                ui.add_space(32.0);
                ui.vertical_centered(|ui| {
                    crate::ui::icons::file_icon(ui, file_type, 36.0);
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(notice.title).strong().size(18.0));
                    ui.add_space(6.0);
                    ui.label(notice.summary);
                    if let Some(detail) = notice.detail {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(detail)
                                .small()
                                .color(egui::Color32::GRAY),
                        );
                    }
                    if notice.can_force_open {
                        ui.add_space(12.0);
                        if ui.button("Force Open as Text").clicked() {
                            open_request = Some((tab_path.clone(), ReadMode::ForceText));
                        }
                    }
                    if notice.can_open_hex {
                        ui.add_space(8.0);
                        if ui.button("Open Hex Preview").clicked() {
                            open_request = Some((tab_path.clone(), ReadMode::HexPreview));
                        }
                    }
                });
            }
        });
    }

    if let Some((path, mode)) = open_request {
        match FileReader::read_for_viewer(&path, mode) {
            Ok(new_content) => {
                state.tab_manager.reload_file(&path, new_content);
            }
            Err(error) => {
                log::error!("Failed to open file {}: {}", path.display(), error);
            }
        }
    }
}
