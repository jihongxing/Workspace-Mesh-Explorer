use crate::app::tab_manager::TabManager;
use crate::app::workspace::WorkspaceManager;
use crate::core::event_bus::EventBus;
use crate::ui::split::SplitState;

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
}
