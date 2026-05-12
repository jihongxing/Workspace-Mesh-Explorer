use crate::core::models::FileTreeNode;
use std::fs;
use std::path::Path;

/// Directory indexer for scanning project files
pub struct Indexer;

/// Configuration for directory scanning
pub struct ScanConfig {
    /// Maximum depth to scan (None for unlimited)
    pub max_depth: Option<usize>,
    /// Skip hidden files and directories
    pub skip_hidden: bool,
    /// Patterns to ignore (e.g., "node_modules", "target")
    pub ignore_patterns: Vec<String>,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            max_depth: Some(10),
            skip_hidden: true,
            ignore_patterns: vec![
                "node_modules".to_string(),
                "target".to_string(),
                ".git".to_string(),
                "dist".to_string(),
                "build".to_string(),
                ".idea".to_string(),
                ".vscode".to_string(),
            ],
        }
    }
}

impl Indexer {
    /// Scan a directory and build a file tree with default config
    pub fn scan_directory(path: &Path) -> Result<FileTreeNode, String> {
        Self::scan_directory_with_config(path, &ScanConfig::default())
    }

    /// Scan a directory with custom configuration
    pub fn scan_directory_with_config(
        path: &Path,
        config: &ScanConfig,
    ) -> Result<FileTreeNode, String> {
        if !path.exists() {
            return Err(format!("Path does not exist: {}", path.display()));
        }

        if !path.is_dir() {
            return Err(format!("Path is not a directory: {}", path.display()));
        }

        Self::scan_recursive(path, config, 0)
    }

    /// Recursively scan a directory
    fn scan_recursive(
        path: &Path,
        config: &ScanConfig,
        depth: usize,
    ) -> Result<FileTreeNode, String> {
        // Check depth limit
        if let Some(max_depth) = config.max_depth {
            if depth >= max_depth {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                return Ok(FileTreeNode::new(name, path.to_path_buf(), true));
            }
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        let mut node = FileTreeNode::new(name, path.to_path_buf(), true);

        // Read directory entries
        let entries = fs::read_dir(path)
            .map_err(|e| format!("Failed to read directory {}: {}", path.display(), e))?;

        let mut children = Vec::new();

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue, // Skip entries we can't read
            };

            let entry_path = entry.path();

            // Get file name for filtering
            let file_name = match entry_path.file_name().and_then(|n| n.to_str()) {
                Some(name) => name,
                None => continue,
            };

            // Skip hidden files and directories if configured
            if config.skip_hidden && file_name.starts_with('.') {
                continue;
            }

            // Skip ignored patterns
            if config
                .ignore_patterns
                .iter()
                .any(|pattern| file_name == pattern)
            {
                continue;
            }

            if entry_path.is_dir() {
                // Recursively scan subdirectory
                if let Ok(child_node) = Self::scan_recursive(&entry_path, config, depth + 1) {
                    children.push(child_node);
                }
            } else if entry_path.is_file() {
                // Add file node
                let file_node = FileTreeNode::new(file_name.to_string(), entry_path, false);
                children.push(file_node);
            }
        }

        // Sort children: directories first, then files, both alphabetically
        children.sort_by(|a, b| match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });

        node.children = children;
        Ok(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn create_test_directory() -> TempDir {
        let temp_dir = TempDir::new().unwrap();
        let base_path = temp_dir.path();

        fs::create_dir(base_path.join("src")).unwrap();
        fs::create_dir(base_path.join("src/app")).unwrap();
        fs::create_dir(base_path.join("tests")).unwrap();
        fs::create_dir(base_path.join(".git")).unwrap();
        fs::create_dir(base_path.join("node_modules")).unwrap();

        fs::write(base_path.join("README.md"), "# Test Project").unwrap();
        fs::write(base_path.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(base_path.join("src/app/mod.rs"), "pub mod app;").unwrap();
        fs::write(base_path.join("tests/test.rs"), "#[test] fn test() {}").unwrap();
        fs::write(base_path.join(".gitignore"), "target/").unwrap();

        temp_dir
    }

    #[test]
    fn test_scan_directory_basic() {
        let temp_dir = create_test_directory();
        let result = Indexer::scan_directory(temp_dir.path());

        assert!(result.is_ok());
        let tree = result.unwrap();
        assert!(tree.is_dir);
        assert!(!tree.children.is_empty());
    }

    #[test]
    fn test_scan_directory_skips_hidden() {
        let temp_dir = create_test_directory();
        let config = ScanConfig::default();
        let result = Indexer::scan_directory_with_config(temp_dir.path(), &config);

        assert!(result.is_ok());
        let tree = result.unwrap();

        let has_git = tree.children.iter().any(|child| child.name == ".git");
        let has_gitignore = tree.children.iter().any(|child| child.name == ".gitignore");

        assert!(!has_git);
        assert!(!has_gitignore);
    }

    #[test]
    fn test_scan_directory_skips_ignored_patterns() {
        let temp_dir = create_test_directory();
        let config = ScanConfig::default();
        let result = Indexer::scan_directory_with_config(temp_dir.path(), &config);

        assert!(result.is_ok());
        let tree = result.unwrap();

        let has_node_modules = tree
            .children
            .iter()
            .any(|child| child.name == "node_modules");
        assert!(!has_node_modules);
    }

    #[test]
    fn test_scan_nonexistent_directory() {
        let result = Indexer::scan_directory(&PathBuf::from("/nonexistent/path"));
        assert!(result.is_err());
    }
}
