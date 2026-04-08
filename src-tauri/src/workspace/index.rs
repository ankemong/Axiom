//! Workspace index that maintains file tree and metadata.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use anyhow::Result;

use super::tree::{FileTree, FileNode, FileMetadata, build_metadata};

/// Patterns to ignore when building the index.
const IGNORE_PATTERNS: &[&str] = &[
    "node_modules",
    ".git",
    ".hg",
    ".svn",
    "target",
    "dist",
    "build",
    ".next",
    ".nuxt",
    "__pycache__",
    ".pytest_cache",
    "venv",
    ".venv",
    "env",
    ".env",
    ".idea",
    ".vscode",
    "*.swp",
    "*.swo",
    ".DS_Store",
    "Thumbs.db",
];

/// Workspace index that maintains a file tree and metadata cache.
pub struct WorkspaceIndex {
    /// Root path of the workspace
    root: PathBuf,
    /// File tree structure
    tree: FileTree,
    /// Metadata cache by path
    metadata_cache: HashMap<PathBuf, FileMetadata>,
    /// Set of paths that have been invalidated
    invalidated: HashSet<PathBuf>,
    /// Set of ignored directories
    ignored_dirs: HashSet<String>,
}

impl WorkspaceIndex {
    /// Create a new workspace index.
    pub fn new(root: PathBuf) -> Self {
        let tree = FileTree::empty(&root);
        let mut ignored_dirs = HashSet::new();
        for pattern in IGNORE_PATTERNS {
            ignored_dirs.insert(pattern.to_string());
        }
        Self {
            root,
            tree,
            metadata_cache: HashMap::new(),
            invalidated: HashSet::new(),
            ignored_dirs,
        }
    }

    /// Build the initial index by walking the file system.
    pub fn build(&mut self) -> Result<()> {
        self.metadata_cache.clear();
        self.tree = FileTree::empty(&self.root);

        // Build the tree recursively
        let root_metadata = build_metadata(&self.root, &self.root)?;
        let mut root_node = FileNode::new(root_metadata);

        // Clone root path to avoid borrow conflict
        let root_path = self.root.clone();
        self.build_tree(&root_path, &mut root_node)?;

        self.tree.root = root_node;
        Ok(())
    }

    /// Recursively build the file tree.
    fn build_tree(&mut self, dir: &Path, node: &mut FileNode) -> Result<()> {
        let entries = match std::fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return Ok(()), // Skip directories we can't read
        };

        let mut children: Vec<FileNode> = Vec::new();

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            let path = entry.path();

            // Skip ignored patterns
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if self.ignored_dirs.contains(name) || name.starts_with('.') {
                    continue;
                }
            }

            // Build metadata
            let metadata = match build_metadata(&path, &self.root) {
                Ok(m) => m,
                Err(_) => continue,
            };

            // Cache metadata
            self.metadata_cache.insert(path.clone(), metadata.clone());

            // Create node
            let mut child_node = FileNode::new(metadata);

            // Recurse for directories
            if child_node.metadata.is_directory {
                self.build_tree(&path, &mut child_node)?;
            }

            children.push(child_node);
        }

        // Sort: directories first, then alphabetically
        children.sort_by(|a, b| {
            match (a.metadata.is_directory, b.metadata.is_directory) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.metadata.name.to_lowercase().cmp(&b.metadata.name.to_lowercase()),
            }
        });

        node.children = children;
        Ok(())
    }

    /// Add a path to the index.
    pub fn add_path(&mut self, path: &Path) -> Result<()> {
        // Check if parent exists
        if let Some(parent) = path.parent() {
            if let Some(parent_node) = self.tree.find_mut(parent) {
                let metadata = build_metadata(path, &self.root)?;
                let node = FileNode::new(metadata.clone());

                // Remove any existing entry with same name
                parent_node.children.retain(|c| {
                    PathBuf::from(&c.metadata.path) != path
                });

                parent_node.children.push(node);
                self.metadata_cache.insert(path.to_path_buf(), metadata);

                // Re-sort children
                parent_node.children.sort_by(|a, b| {
                    match (a.metadata.is_directory, b.metadata.is_directory) {
                        (true, false) => std::cmp::Ordering::Less,
                        (false, true) => std::cmp::Ordering::Greater,
                        _ => a.metadata.name.to_lowercase().cmp(&b.metadata.name.to_lowercase()),
                    }
                });
            }
        }
        Ok(())
    }

    /// Update metadata for a path.
    pub fn update_path(&mut self, path: &Path) -> Result<()> {
        let metadata = build_metadata(path, &self.root)?;
        self.metadata_cache.insert(path.to_path_buf(), metadata);

        // Update node in tree
        if let Some(node) = self.tree.find_mut(path) {
            node.metadata = self.metadata_cache.get(path).cloned().unwrap();
        }
        Ok(())
    }

    /// Remove a path from the index.
    pub fn remove_path(&mut self, path: &Path) {
        self.metadata_cache.remove(path);

        // Remove from tree
        if let Some(parent) = path.parent() {
            if let Some(parent_node) = self.tree.find_mut(parent) {
                parent_node.children.retain(|c| {
                    PathBuf::from(&c.metadata.path) != path
                });
            }
        }
    }

    /// Mark a path as invalidated.
    pub fn invalidate(&mut self, path: &Path) {
        self.invalidated.insert(path.to_path_buf());
    }

    /// Check if a path exists in the index.
    pub fn exists(&self, path: &Path) -> bool {
        self.metadata_cache.contains_key(path)
    }

    /// Get metadata for a path.
    pub fn get_metadata(&self, path: &Path) -> Option<&FileMetadata> {
        self.metadata_cache.get(path)
    }

    /// Get the file tree.
    pub fn get_tree(&self) -> FileTree {
        self.tree.clone()
    }

    /// Get all paths matching a pattern.
    pub fn find_paths(&self, pattern: &str) -> Vec<PathBuf> {
        self.metadata_cache.keys()
            .filter(|p| {
                p.to_string_lossy().to_lowercase().contains(&pattern.to_lowercase())
            })
            .cloned()
            .collect()
    }

    /// Get invalidated paths (for index rebuilding).
    pub fn get_invalidated(&self) -> &HashSet<PathBuf> {
        &self.invalidated
    }

    /// Clear invalidated paths.
    pub fn clear_invalidated(&mut self) {
        self.invalidated.clear();
    }
}
