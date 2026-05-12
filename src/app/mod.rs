pub mod persistence;
pub mod state;
pub mod tab_manager;
pub mod workspace;

use eframe::egui;
use state::AppState;

pub struct WorkspaceMeshApp {
    state: AppState,
}

impl Default for WorkspaceMeshApp {
    fn default() -> Self {
        Self {
            state: AppState::load(),
        }
    }
}

impl eframe::App for WorkspaceMeshApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll file system events
        self.state.workspace.poll_events();

        crate::ui::layout::render_layout(ctx, &mut self.state);

        // Request repaint for continuous event polling
        ctx.request_repaint();
    }
}

impl Drop for WorkspaceMeshApp {
    fn drop(&mut self) {
        self.state.persist_workspace_session();
    }
}
