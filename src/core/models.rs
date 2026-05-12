use std::path::PathBuf;

/// Project status
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectStatus {
    /// Project is valid and accessible
    Active,
    /// Project has been modified externally
    Changed,
    /// Project path is invalid or inaccessible
    Broken,
}

/// Project state
#[derive(Debug, Clone)]
pub struct ProjectState {
    /// Unique project identifier
    pub id: String,
    /// Project name (usually directory name)
    pub name: String,
    /// Project root path
    pub path: PathBuf,
    /// Current project status
    pub status: ProjectStatus,
    /// File tree root node
    pub file_tree: Option<FileTreeNode>,
}

/// File tree node
#[derive(Debug, Clone)]
pub struct FileTreeNode {
    /// Node name (file or directory name)
    pub name: String,
    /// Full path
    pub path: PathBuf,
    /// Whether this is a directory
    pub is_dir: bool,
    /// Whether this directory is expanded
    pub is_expanded: bool,
    /// Child nodes (for directories)
    pub children: Vec<FileTreeNode>,
}

/// File state
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileState {
    /// File is unchanged
    Clean,
    /// File has been modified externally
    Dirty,
    /// File has been deleted externally
    Deleted,
}

/// Viewer tab content
#[derive(Debug, Clone)]
pub enum ViewerContent {
    /// Renderable text content
    Text {
        text: String,
        is_forced: bool,
        warning: Option<String>,
    },
    /// Hex preview for binary or oversized files
    Hex {
        text: String,
        byte_len: u64,
        truncated: bool,
    },
    /// Friendly notice page for files that should not be opened directly
    Notice(ViewerNotice),
}

/// Notice shown in the viewer instead of raw file content
#[derive(Debug, Clone)]
pub struct ViewerNotice {
    pub title: String,
    pub summary: String,
    pub detail: Option<String>,
    pub can_force_open: bool,
    pub can_open_hex: bool,
}

/// Viewer tab
#[derive(Debug, Clone)]
pub struct ViewerTab {
    /// Tab identifier (usually file path)
    pub id: String,
    /// Display title
    pub title: String,
    /// File path
    pub path: PathBuf,
    /// File content or viewer notice
    pub content: ViewerContent,
    /// File state
    pub state: FileState,
}

impl ProjectState {
    pub fn new(id: String, name: String, path: PathBuf) -> Self {
        Self {
            id,
            name,
            path,
            status: ProjectStatus::Active,
            file_tree: None,
        }
    }
}

impl FileTreeNode {
    pub fn new(name: String, path: PathBuf, is_dir: bool) -> Self {
        Self {
            name,
            path,
            is_dir,
            is_expanded: false,
            children: Vec::new(),
        }
    }
}

impl ViewerTab {
    pub fn new(path: PathBuf, content: ViewerContent) -> Self {
        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Untitled")
            .to_string();

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title,
            path,
            content,
            state: FileState::Clean,
        }
    }
}
