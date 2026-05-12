use crate::core::event_bus::FileEvent;
use crate::core::models::{FileTreeNode, ProjectStatus};
use crate::fs::file_state::FileStateCache;
use std::path::Path;

/// Handles file system events and updates state
pub struct FileEventHandler {
    state_cache: FileStateCache,
}

impl FileEventHandler {
    pub fn new() -> Self {
        Self {
            state_cache: FileStateCache::new(),
        }
    }

    /// Process a file event and return updated project status
    pub fn handle_event(&mut self, event: &FileEvent, root: &mut FileTreeNode) -> ProjectStatus {
        match event {
            FileEvent::Created(path) => self.handle_created(path, root),
            FileEvent::Modified(path) => self.handle_modified(path),
            FileEvent::Deleted(path) => self.handle_deleted(path, root),
            FileEvent::Renamed { from, to } => self.handle_renamed(from, to, root),
        }
    }

    /// Handle file created event
    fn handle_created(&mut self, path: &Path, root: &mut FileTreeNode) -> ProjectStatus {
        self.state_cache.mark_clean(path.to_path_buf());
        self.update_tree_created(path, root);
        ProjectStatus::Changed
    }

    /// Handle file modified event
    fn handle_modified(&mut self, path: &Path) -> ProjectStatus {
        self.state_cache.mark_modified(path.to_path_buf());
        ProjectStatus::Changed
    }

    /// Handle file deleted event
    fn handle_deleted(&mut self, path: &Path, root: &mut FileTreeNode) -> ProjectStatus {
        self.state_cache.mark_deleted(path.to_path_buf());
        self.update_tree_deleted(path, root);
        ProjectStatus::Changed
    }

    /// Handle file renamed event
    fn handle_renamed(&mut self, from: &Path, to: &Path, root: &mut FileTreeNode) -> ProjectStatus {
        self.state_cache.remove(from);
        self.state_cache.mark_clean(to.to_path_buf());
        self.update_tree_deleted(from, root);
        self.update_tree_created(to, root);
        ProjectStatus::Changed
    }

    /// Update file tree when file is created
    fn update_tree_created(&self, path: &Path, root: &mut FileTreeNode) {
        if let Some(parent_path) = path.parent() {
            if let Some(parent_node) = Self::find_node_mut(root, parent_path) {
                if let Some(file_name) = path.file_name() {
                    let new_node = FileTreeNode {
                        name: file_name.to_string_lossy().to_string(),
                        path: path.to_path_buf(),
                        is_dir: path.is_dir(),
                        children: Vec::new(),
                        is_expanded: false,
                    };
                    parent_node.children.push(new_node);
                    parent_node
                        .children
                        .sort_by(|a, b| match (a.is_dir, b.is_dir) {
                            (true, false) => std::cmp::Ordering::Less,
                            (false, true) => std::cmp::Ordering::Greater,
                            _ => a.name.cmp(&b.name),
                        });
                }
            }
        }
    }

    /// Update file tree when file is deleted
    fn update_tree_deleted(&self, path: &Path, root: &mut FileTreeNode) {
        if let Some(parent_path) = path.parent() {
            if let Some(parent_node) = Self::find_node_mut(root, parent_path) {
                parent_node.children.retain(|child| child.path != path);
            }
        }
    }

    /// Find a mutable node in the tree by path
    fn find_node_mut<'a>(node: &'a mut FileTreeNode, path: &Path) -> Option<&'a mut FileTreeNode> {
        if node.path == path {
            return Some(node);
        }

        for child in &mut node.children {
            if let Some(found) = Self::find_node_mut(child, path) {
                return Some(found);
            }
        }

        None
    }

    /// Get file state for a path
    pub fn get_state(&self, path: &Path) -> crate::core::models::FileState {
        self.state_cache.get_state(path)
    }

    /// Check if file has been modified since last check
    pub fn check_modified(&mut self, path: &Path) -> bool {
        self.state_cache.check_modified(path)
    }

    /// Clear all cached states
    pub fn clear(&mut self) {
        self.state_cache.clear();
    }
}

impl Default for FileEventHandler {
    fn default() -> Self {
        Self::new()
    }
}
