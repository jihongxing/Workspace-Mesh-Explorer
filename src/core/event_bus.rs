use std::path::PathBuf;

/// File system events
#[derive(Debug, Clone)]
pub enum FileEvent {
    /// File or directory was created
    Created(PathBuf),
    /// File was modified
    Modified(PathBuf),
    /// File or directory was deleted
    Deleted(PathBuf),
    /// File or directory was renamed
    Renamed { from: PathBuf, to: PathBuf },
}

/// UI events
#[derive(Debug, Clone)]
pub enum UiEvent {
    /// Open a single file
    OpenFile(PathBuf),
    /// Open multiple files
    OpenFiles(Vec<PathBuf>),
    /// Close a tab
    CloseTab(usize),
    /// Switch to a tab
    SwitchTab(usize),
    /// Reload a file
    ReloadFile(PathBuf),
    /// Add a project
    AddProject(PathBuf),
    /// Remove a project
    RemoveProject(String),
    /// Switch active project
    SwitchProject(String),
}

/// Event bus for managing application events
#[derive(Default)]
pub struct EventBus {
    file_events: Vec<FileEvent>,
    ui_events: Vec<UiEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Push a file event
    pub fn push_file_event(&mut self, event: FileEvent) {
        self.file_events.push(event);
    }

    /// Push a UI event
    pub fn push_ui_event(&mut self, event: UiEvent) {
        self.ui_events.push(event);
    }

    /// Drain all file events
    pub fn drain_file_events(&mut self) -> Vec<FileEvent> {
        self.file_events.drain(..).collect()
    }

    /// Drain all UI events
    pub fn drain_ui_events(&mut self) -> Vec<UiEvent> {
        self.ui_events.drain(..).collect()
    }

    /// Check if there are pending file events
    pub fn has_file_events(&self) -> bool {
        !self.file_events.is_empty()
    }

    /// Check if there are pending UI events
    pub fn has_ui_events(&self) -> bool {
        !self.ui_events.is_empty()
    }
}
