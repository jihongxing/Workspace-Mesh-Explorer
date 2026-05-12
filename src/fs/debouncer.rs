use crate::core::event_bus::FileEvent;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Event debouncer to reduce high-frequency file system events
pub struct EventDebouncer {
    pending_events: HashMap<PathBuf, (FileEvent, Instant)>,
    debounce_duration: Duration,
}

impl EventDebouncer {
    /// Create a new event debouncer with specified duration
    pub fn new(debounce_duration: Duration) -> Self {
        Self {
            pending_events: HashMap::new(),
            debounce_duration,
        }
    }

    /// Add an event to the debouncer
    pub fn add_event(&mut self, event: FileEvent) {
        let path = match &event {
            FileEvent::Created(p) => p.clone(),
            FileEvent::Modified(p) => p.clone(),
            FileEvent::Deleted(p) => p.clone(),
            FileEvent::Renamed { to, .. } => to.clone(),
        };

        // Merge events for the same path
        if let Some((existing_event, _)) = self.pending_events.get(&path) {
            let merged = Self::merge_events(existing_event, &event);
            self.pending_events.insert(path, (merged, Instant::now()));
        } else {
            self.pending_events.insert(path, (event, Instant::now()));
        }
    }

    /// Get events that have passed the debounce duration
    pub fn get_ready_events(&mut self) -> Vec<FileEvent> {
        let now = Instant::now();
        let mut ready_events = Vec::new();
        let mut expired_paths = Vec::new();

        for (path, (event, timestamp)) in &self.pending_events {
            if now.duration_since(*timestamp) >= self.debounce_duration {
                ready_events.push(event.clone());
                expired_paths.push(path.clone());
            }
        }

        // Remove expired events
        for path in expired_paths {
            self.pending_events.remove(&path);
        }

        ready_events
    }

    /// Merge two events for the same path
    fn merge_events(existing: &FileEvent, new: &FileEvent) -> FileEvent {
        match (existing, new) {
            // Created followed by Modified -> Created
            (FileEvent::Created(p), FileEvent::Modified(_)) => FileEvent::Created(p.clone()),

            // Created followed by Deleted -> No event (cancel out)
            (FileEvent::Created(_), FileEvent::Deleted(p)) => FileEvent::Deleted(p.clone()),

            // Modified followed by Modified -> Modified
            (FileEvent::Modified(p), FileEvent::Modified(_)) => FileEvent::Modified(p.clone()),

            // Modified followed by Deleted -> Deleted
            (FileEvent::Modified(_), FileEvent::Deleted(p)) => FileEvent::Deleted(p.clone()),

            // Deleted followed by Created -> Modified
            (FileEvent::Deleted(_), FileEvent::Created(p)) => FileEvent::Modified(p.clone()),

            // Renamed followed by Modified -> Renamed
            (FileEvent::Renamed { from, to }, FileEvent::Modified(_)) => FileEvent::Renamed {
                from: from.clone(),
                to: to.clone(),
            },

            // Default: use new event
            _ => new.clone(),
        }
    }

    /// Clear all pending events
    pub fn clear(&mut self) {
        self.pending_events.clear();
    }

    /// Get number of pending events
    pub fn pending_count(&self) -> usize {
        self.pending_events.len()
    }
}

impl Default for EventDebouncer {
    fn default() -> Self {
        Self::new(Duration::from_millis(300))
    }
}
