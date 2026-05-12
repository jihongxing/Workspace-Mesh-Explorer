use crate::core::models::FileState;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// File state cache for tracking file modifications
#[derive(Default)]
pub struct FileStateCache {
    cache: HashMap<PathBuf, CachedFileState>,
}

#[derive(Debug, Clone)]
struct CachedFileState {
    state: FileState,
    modified_time: Option<SystemTime>,
}

impl FileStateCache {
    /// Create a new file state cache
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Get file state by path
    pub fn get_state(&self, path: &Path) -> FileState {
        self.cache
            .get(path)
            .map(|cached| cached.state.clone())
            .unwrap_or(FileState::Clean)
    }

    /// Update file state
    pub fn update_state(&mut self, path: PathBuf, state: FileState) {
        let modified_time = std::fs::metadata(&path).and_then(|m| m.modified()).ok();

        self.cache.insert(
            path,
            CachedFileState {
                state,
                modified_time,
            },
        );
    }

    /// Mark file as modified
    pub fn mark_modified(&mut self, path: PathBuf) {
        self.update_state(path, FileState::Dirty);
    }

    /// Mark file as deleted
    pub fn mark_deleted(&mut self, path: PathBuf) {
        self.update_state(path, FileState::Deleted);
    }

    /// Mark file as clean
    pub fn mark_clean(&mut self, path: PathBuf) {
        self.update_state(path, FileState::Clean);
    }

    /// Remove file from cache
    pub fn remove(&mut self, path: &Path) {
        self.cache.remove(path);
    }

    /// Clear all cached states
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// Check if file has been modified since last check
    pub fn check_modified(&mut self, path: &Path) -> bool {
        if let Ok(metadata) = std::fs::metadata(path) {
            if let Ok(modified_time) = metadata.modified() {
                if let Some(cached) = self.cache.get(path) {
                    if let Some(cached_time) = cached.modified_time {
                        return modified_time > cached_time;
                    }
                }
            }
        }
        false
    }
}
