use crate::core::event_bus::FileEvent;
use notify::{RecursiveMode, Result as NotifyResult, Watcher};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver};

/// File system watcher for monitoring project directories
pub struct FileWatcher {
    watcher: Option<notify::RecommendedWatcher>,
    receiver: Option<Receiver<notify::Result<notify::Event>>>,
}

impl FileWatcher {
    /// Create a new file watcher
    pub fn new() -> Self {
        Self {
            watcher: None,
            receiver: None,
        }
    }

    /// Start watching a directory
    pub fn watch(&mut self, path: &Path) -> NotifyResult<()> {
        let (tx, rx) = channel();

        let mut watcher = notify::recommended_watcher(move |res| {
            if let Err(e) = tx.send(res) {
                log::error!("Failed to send file event: {}", e);
            }
        })?;

        watcher.watch(path, RecursiveMode::Recursive)?;

        self.watcher = Some(watcher);
        self.receiver = Some(rx);

        log::info!("Started watching: {}", path.display());
        Ok(())
    }

    /// Stop watching
    pub fn unwatch(&mut self) {
        self.watcher = None;
        self.receiver = None;
        log::info!("Stopped watching");
    }

    /// Poll for file system events
    pub fn poll_events(&mut self) -> Vec<FileEvent> {
        let mut events = Vec::new();

        if let Some(receiver) = &self.receiver {
            while let Ok(result) = receiver.try_recv() {
                match result {
                    Ok(event) => {
                        if let Some(file_event) = Self::convert_event(event) {
                            events.push(file_event);
                        }
                    }
                    Err(e) => {
                        log::error!("File watcher error: {}", e);
                    }
                }
            }
        }

        events
    }

    /// Convert notify event to FileEvent
    fn convert_event(event: notify::Event) -> Option<FileEvent> {
        use notify::EventKind;

        match event.kind {
            EventKind::Create(_) => event.paths.first().map(|p| FileEvent::Created(p.clone())),
            EventKind::Modify(_) => event.paths.first().map(|p| FileEvent::Modified(p.clone())),
            EventKind::Remove(_) => event.paths.first().map(|p| FileEvent::Deleted(p.clone())),
            _ => None,
        }
    }

    /// Check if watcher is active
    pub fn is_watching(&self) -> bool {
        self.watcher.is_some()
    }
}

impl Default for FileWatcher {
    fn default() -> Self {
        Self::new()
    }
}
