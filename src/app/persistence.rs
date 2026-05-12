use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const SESSION_DIR_NAME: &str = "WorkspaceMeshExplorer";
const SESSION_FILE_NAME: &str = "workspace-session.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceSession {
    pub project_paths: Vec<PathBuf>,
    pub active_project_path: Option<PathBuf>,
}

pub fn load_workspace_session() -> Result<WorkspaceSession, String> {
    load_workspace_session_from(&session_file_path())
}

pub fn save_workspace_session(session: &WorkspaceSession) -> Result<(), String> {
    save_workspace_session_to(&session_file_path(), session)
}

fn load_workspace_session_from(path: &Path) -> Result<WorkspaceSession, String> {
    if !path.exists() {
        return Ok(WorkspaceSession::default());
    }

    let content = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read workspace session {}: {}", path.display(), e))?;

    serde_json::from_str(&content).map_err(|e| {
        format!(
            "Failed to parse workspace session {}: {}",
            path.display(),
            e
        )
    })
}

fn save_workspace_session_to(path: &Path, session: &WorkspaceSession) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            format!(
                "Failed to create workspace session directory {}: {}",
                parent.display(),
                e
            )
        })?;
    }

    let content = serde_json::to_string_pretty(session)
        .map_err(|e| format!("Failed to serialize workspace session: {}", e))?;

    fs::write(path, content).map_err(|e| {
        format!(
            "Failed to write workspace session {}: {}",
            path.display(),
            e
        )
    })
}

fn session_file_path() -> PathBuf {
    if let Some(path) = std::env::var_os("APPDATA") {
        return PathBuf::from(path)
            .join(SESSION_DIR_NAME)
            .join(SESSION_FILE_NAME);
    }

    if let Some(path) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(path)
            .join(SESSION_DIR_NAME)
            .join(SESSION_FILE_NAME);
    }

    PathBuf::from(".")
        .join(SESSION_DIR_NAME)
        .join(SESSION_FILE_NAME)
}

#[cfg(test)]
mod tests {
    use super::{load_workspace_session_from, save_workspace_session_to, WorkspaceSession};
    use tempfile::tempdir;

    #[test]
    fn returns_default_when_session_file_is_missing() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("workspace-session.json");

        let session = load_workspace_session_from(&path).expect("load missing session");
        assert_eq!(session, WorkspaceSession::default());
    }

    #[test]
    fn saves_and_loads_workspace_session() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("workspace-session.json");
        let session = WorkspaceSession {
            project_paths: vec![
                PathBuf::from("D:/code/project-a"),
                PathBuf::from("D:/code/project-b"),
            ],
            active_project_path: Some(PathBuf::from("D:/code/project-b")),
        };

        save_workspace_session_to(&path, &session).expect("save session");
        let loaded = load_workspace_session_from(&path).expect("load session");

        assert_eq!(loaded, session);
    }

    use std::path::PathBuf;
}
