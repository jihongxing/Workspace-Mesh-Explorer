use crate::core::models::ProjectState;
use crate::fs::debouncer::EventDebouncer;
use crate::fs::event_handler::FileEventHandler;
use crate::fs::watcher::FileWatcher;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Workspace manager for handling multiple projects
pub struct WorkspaceManager {
    projects: HashMap<String, ProjectState>,
    active_project_id: Option<String>,
    watchers: HashMap<String, FileWatcher>,
    event_handlers: HashMap<String, FileEventHandler>,
    debouncers: HashMap<String, EventDebouncer>,
}

impl WorkspaceManager {
    pub fn new() -> Self {
        Self {
            projects: HashMap::new(),
            active_project_id: None,
            watchers: HashMap::new(),
            event_handlers: HashMap::new(),
            debouncers: HashMap::new(),
        }
    }

    /// Add a new project
    pub fn add_project(&mut self, path: PathBuf) -> Result<String, String> {
        // Validate path exists
        if !path.exists() {
            return Err(format!("Path does not exist: {}", path.display()));
        }

        if !path.is_dir() {
            return Err(format!("Path is not a directory: {}", path.display()));
        }

        // Generate project ID from path
        let id = self.generate_project_id(&path);

        // Check if project already exists
        if self.projects.contains_key(&id) {
            return Err(format!("Project already exists: {}", path.display()));
        }

        // Get project name from directory name
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unnamed")
            .to_string();

        let project = ProjectState::new(id.clone(), name.clone(), path.clone());
        self.projects.insert(id.clone(), project);

        // Initialize watcher and event handler for the project
        let mut watcher = FileWatcher::new();
        if let Err(e) = watcher.watch(&path) {
            log::warn!(
                "Failed to start file watcher for project '{}' at {}: {}",
                id,
                path.display(),
                e
            );
        } else {
            log::info!(
                "Started file watcher for project '{}' at {}",
                id,
                path.display()
            );
        }
        self.watchers.insert(id.clone(), watcher);
        self.event_handlers
            .insert(id.clone(), FileEventHandler::new());
        self.debouncers
            .insert(id.clone(), EventDebouncer::default());

        // Set as active if it's the first project
        if self.active_project_id.is_none() {
            self.active_project_id = Some(id.clone());
            log::info!("Set project '{}' as active project", id);
        }

        log::info!(
            "Successfully added project '{}' with {} at {}",
            name,
            id,
            path.display()
        );
        Ok(id)
    }

    /// Remove a project
    pub fn remove_project(&mut self, project_id: &str) -> Result<(), String> {
        if !self.projects.contains_key(project_id) {
            log::warn!("Attempted to remove non-existent project: {}", project_id);
            return Err(format!("Project not found: {}", project_id));
        }

        self.projects.remove(project_id);
        log::info!("Removed project: {}", project_id);

        // Stop watcher and remove handlers
        if let Some(mut watcher) = self.watchers.remove(project_id) {
            watcher.unwatch();
            log::info!("Stopped file watcher for project: {}", project_id);
        }
        self.event_handlers.remove(project_id);
        self.debouncers.remove(project_id);

        // Clear active project if it was removed
        if self.active_project_id.as_deref() == Some(project_id) {
            self.active_project_id = self.projects.keys().next().cloned();
            if let Some(ref new_active) = self.active_project_id {
                log::info!("Switched active project to: {}", new_active);
            } else {
                log::info!("No active project after removal");
            }
        }

        Ok(())
    }

    /// Switch active project
    pub fn switch_project(&mut self, project_id: &str) -> Result<(), String> {
        if !self.projects.contains_key(project_id) {
            log::warn!(
                "Attempted to switch to non-existent project: {}",
                project_id
            );
            return Err(format!("Project not found: {}", project_id));
        }

        self.active_project_id = Some(project_id.to_string());
        log::info!("Switched active project to: {}", project_id);
        Ok(())
    }

    /// Get active project
    pub fn active_project(&self) -> Option<&ProjectState> {
        self.active_project_id
            .as_ref()
            .and_then(|id| self.projects.get(id))
    }

    /// Get active project mutably
    pub fn active_project_mut(&mut self) -> Option<&mut ProjectState> {
        self.active_project_id
            .as_ref()
            .and_then(|id| self.projects.get_mut(id))
    }

    /// Get all projects
    pub fn projects(&self) -> &HashMap<String, ProjectState> {
        &self.projects
    }

    /// Get active project ID
    pub fn active_project_id(&self) -> Option<&str> {
        self.active_project_id.as_deref()
    }

    pub fn project_paths(&self) -> Vec<PathBuf> {
        let mut paths: Vec<PathBuf> = self
            .projects
            .values()
            .map(|project| project.path.clone())
            .collect();
        paths.sort();
        paths
    }

    pub fn active_project_path(&self) -> Option<PathBuf> {
        self.active_project_id
            .as_ref()
            .and_then(|id| self.projects.get(id))
            .map(|project| project.path.clone())
    }

    /// Generate a unique project ID from path
    fn generate_project_id(&self, path: &Path) -> String {
        let base_id = path
            .to_string_lossy()
            .replace(['\\', '/', ':', ' '], "_")
            .to_lowercase();

        // Ensure uniqueness
        let mut id = base_id.clone();
        let mut counter = 1;
        while self.projects.contains_key(&id) {
            id = format!("{}_{}", base_id, counter);
            counter += 1;
        }

        id
    }

    /// Poll file system events and update project status
    pub fn poll_events(&mut self) {
        let project_ids: Vec<String> = self.projects.keys().cloned().collect();

        for project_id in project_ids {
            if let Some(watcher) = self.watchers.get_mut(&project_id) {
                let events = watcher.poll_events();

                // Add events to debouncer
                if let Some(debouncer) = self.debouncers.get_mut(&project_id) {
                    for event in events {
                        debouncer.add_event(event);
                    }

                    // Get ready events from debouncer
                    let ready_events = debouncer.get_ready_events();

                    if !ready_events.is_empty() {
                        if let Some(handler) = self.event_handlers.get_mut(&project_id) {
                            if let Some(project) = self.projects.get_mut(&project_id) {
                                for event in &ready_events {
                                    if let Some(ref mut tree) = project.file_tree {
                                        let status = handler.handle_event(event, tree);
                                        project.status = status;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Default for WorkspaceManager {
    fn default() -> Self {
        Self::new()
    }
}
