use crate::core::models::{FileState, ViewerContent, ViewerTab};
use std::path::{Path, PathBuf};

/// Tab manager for viewer tabs
pub struct TabManager {
    tabs: Vec<ViewerTab>,
    active_index: Option<usize>,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_index: None,
        }
    }

    /// Open a file in a new tab or focus existing tab
    pub fn open_file(&mut self, path: PathBuf, content: ViewerContent) -> usize {
        // Check if file is already open
        if let Some(index) = self.find_tab_by_path(&path) {
            self.active_index = Some(index);
            return index;
        }

        self.tabs.push(ViewerTab::new(path, content));
        let index = self.tabs.len() - 1;
        self.active_index = Some(index);
        index
    }

    /// Close a tab by index
    pub fn close_tab(&mut self, index: usize) -> bool {
        if index >= self.tabs.len() {
            return false;
        }

        self.tabs.remove(index);

        // Update active index
        if self.tabs.is_empty() {
            self.active_index = None;
        } else if let Some(active) = self.active_index {
            if active >= self.tabs.len() {
                self.active_index = Some(self.tabs.len() - 1);
            } else if active > index {
                self.active_index = Some(active - 1);
            }
        }

        true
    }

    /// Switch to a tab by index
    pub fn switch_tab(&mut self, index: usize) -> bool {
        if index < self.tabs.len() {
            self.active_index = Some(index);
            true
        } else {
            false
        }
    }

    /// Get active tab
    pub fn active_tab(&self) -> Option<&ViewerTab> {
        self.active_index.and_then(|i| self.tabs.get(i))
    }

    /// Get active tab mutably
    pub fn active_tab_mut(&mut self) -> Option<&mut ViewerTab> {
        self.active_index.and_then(|i| self.tabs.get_mut(i))
    }

    /// Get all tabs
    pub fn tabs(&self) -> &[ViewerTab] {
        &self.tabs
    }

    /// Get active tab index
    pub fn active_index(&self) -> Option<usize> {
        self.active_index
    }

    /// Find tab by file path
    fn find_tab_by_path(&self, path: &Path) -> Option<usize> {
        self.tabs.iter().position(|tab| &tab.path == path)
    }

    /// Open multiple files
    pub fn open_files(&mut self, files: Vec<(PathBuf, ViewerContent)>) {
        for (path, content) in files {
            self.open_file(path, content);
        }
    }

    /// Reload a file with new content
    pub fn reload_file(&mut self, path: &Path, new_content: ViewerContent) -> bool {
        if let Some(index) = self.find_tab_by_path(path) {
            if let Some(tab) = self.tabs.get_mut(index) {
                tab.content = new_content;
                tab.state = FileState::Clean;
                return true;
            }
        }
        false
    }

    /// Update file state for a path
    pub fn update_file_state(&mut self, path: &Path, state: FileState) -> bool {
        if let Some(index) = self.find_tab_by_path(path) {
            if let Some(tab) = self.tabs.get_mut(index) {
                tab.state = state;
                return true;
            }
        }
        false
    }
}

impl Default for TabManager {
    fn default() -> Self {
        Self::new()
    }
}
