#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn create_test_directory() -> TempDir {
        let temp_dir = TempDir::new().unwrap();
        let base_path = temp_dir.path();

        // Create test directory structure
        fs::create_dir(base_path.join("src")).unwrap();
        fs::create_dir(base_path.join("src/app")).unwrap();
        fs::create_dir(base_path.join("tests")).unwrap();
        fs::create_dir(base_path.join(".git")).unwrap();
        fs::create_dir(base_path.join("node_modules")).unwrap();

        // Create test files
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
        let result = crate::fs::indexer::Indexer::scan_directory(temp_dir.path());

        assert!(result.is_ok());
        let tree = result.unwrap();
        assert!(tree.is_dir);
        assert!(!tree.children.is_empty());
    }

    #[test]
    fn test_scan_directory_skips_hidden() {
        let temp_dir = create_test_directory();
        let config = crate::fs::indexer::ScanConfig::default();
        let result = crate::fs::indexer::Indexer::scan_directory_with_config(temp_dir.path(), &config);

        assert!(result.is_ok());
        let tree = result.unwrap();

        // Check that .git and .gitignore are not in the tree
        let has_git = tree.children.iter().any(|child| child.name == ".git");
        let has_gitignore = tree.children.iter().any(|child| child.name == ".gitignore");

        assert!(!has_git, ".git should be skipped");
        assert!(!has_gitignore, ".gitignore should be skipped");
    }

    #[test]
    fn test_scan_directory_skips_ignored_patterns() {
        let temp_dir = create_test_directory();
        let config = crate::fs::indexer::ScanConfig::default();
        let result = crate::fs::indexer::Indexer::scan_directory_with_config(temp_dir.path(), &config);

        assert!(result.is_ok());
        let tree = result.unwrap();

        // Check that node_modules is not in the tree
        let has_node_modules = tree.children.iter().any(|child| child.name == "node_modules");
        assert!(!has_node_modules, "node_modules should be skipped");
    }

    #[test]
    fn test_scan_directory_respects_max_depth() {
        let temp_dir = create_test_directory();
        let config = crate::fs::indexer::ScanConfig {
            max_depth: Some(1),
            skip_hidden: true,
            ignore_patterns: vec![],
        };
        let result = crate::fs::indexer::Indexer::scan_directory_with_config(temp_dir.path(), &config);

        assert!(result.is_ok());
        let tree = result.unwrap();

        // Find src directory
        let src_dir = tree.children.iter().find(|child| child.name == "src");
        assert!(src_dir.is_some());

        // src should have no children due to depth limit
        let src_dir = src_dir.unwrap();
        assert!(src_dir.children.is_empty(), "src should have no children at depth 1");
    }

    #[test]
    fn test_scan_directory_sorts_children() {
        let temp_dir = create_test_directory();
        let result = crate::fs::indexer::Indexer::scan_directory(temp_dir.path());

        assert!(result.is_ok());
        let tree = result.unwrap();

        // Check that directories come before files
        let mut found_file = false;
        for child in &tree.children {
            if !child.is_dir {
                found_file = true;
            } else if found_file {
                panic!("Directory found after file - sorting is incorrect");
            }
        }
    }

    #[test]
    fn test_scan_nonexistent_directory() {
        let result = crate::fs::indexer::Indexer::scan_directory(&PathBuf::from("/nonexistent/path"));
        assert!(result.is_err());
    }

    #[test]
    fn test_scan_file_instead_of_directory() {
        let temp_dir = create_test_directory();
        let file_path = temp_dir.path().join("README.md");
        let result = crate::fs::indexer::Indexer::scan_directory(&file_path);
        assert!(result.is_err());
    }
}
