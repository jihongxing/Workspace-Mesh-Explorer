use crate::app::persistence::{load_workspace_session, save_workspace_session, WorkspaceSession};
use crate::app::tab_manager::TabManager;
use crate::app::workspace::WorkspaceManager;
use crate::core::event_bus::EventBus;
use crate::ui::split::SplitState;
use std::path::PathBuf;

/// Global application state
#[derive(Default)]
pub struct AppState {
    /// Workspace manager for projects
    pub workspace: WorkspaceManager,
    /// Tab manager for viewer tabs
    pub tab_manager: TabManager,
    /// Split screen state
    pub split_state: SplitState,
    /// Event bus for managing events
    pub event_bus: EventBus,
    /// Show line numbers in viewer
    pub show_line_numbers: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load() -> Self {
        let mut state = Self::default();

        match load_workspace_session() {
            Ok(session) => {
                state.restore_workspace_session(session);
            }
            Err(error) => {
                log::warn!("Failed to load workspace session: {}", error);
            }
        }

        state
    }

    pub fn add_project(&mut self, path: PathBuf) -> Result<String, String> {
        let project_id = self.workspace.add_project(path)?;
        self.persist_workspace_session();
        Ok(project_id)
    }

    pub fn remove_project(&mut self, project_id: &str) -> Result<(), String> {
        self.workspace.remove_project(project_id)?;
        self.persist_workspace_session();
        Ok(())
    }

    pub fn switch_project(&mut self, project_id: &str) -> Result<(), String> {
        self.workspace.switch_project(project_id)?;
        self.persist_workspace_session();
        Ok(())
    }

    pub fn persist_workspace_session(&self) {
        let session = WorkspaceSession {
            project_paths: self.workspace.project_paths(),
            active_project_path: self.workspace.active_project_path(),
        };

        if let Err(error) = save_workspace_session(&session) {
            log::error!("Failed to save workspace session: {}", error);
        }
    }

    fn restore_workspace_session(&mut self, session: WorkspaceSession) {
        let mut active_project_id: Option<String> = None;

        for path in session.project_paths {
            if !path.is_dir() {
                log::warn!(
                    "Skipping saved project path because it is unavailable: {}",
                    path.display()
                );
                continue;
            }

            match self.workspace.add_project(path.clone()) {
                Ok(project_id) => {
                    if session.active_project_path.as_ref() == Some(&path) {
                        active_project_id = Some(project_id);
                    }
                }
                Err(error) => {
                    log::warn!(
                        "Failed to restore saved project {}: {}",
                        path.display(),
                        error
                    );
                }
            }
        }

        if let Some(project_id) = active_project_id {
            if let Err(error) = self.workspace.switch_project(&project_id) {
                log::warn!("Failed to restore active project: {}", error);
            }
        }
    }
}
