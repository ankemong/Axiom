//! File tree structure with normalized paths.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use anyhow::Result;

/// Metadata for a file or directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    /// File name
    pub name: String,
    /// Full path
    pub path: String,
    /// Whether this is a directory
    pub is_directory: bool,
    /// File size in bytes (None for directories)
    pub size: Option<u64>,
    /// Last modified timestamp
    pub modified: Option<u64>,
    /// File extension (None for directories)
    pub extension: Option<String>,
    /// Whether the file is hidden
    pub is_hidden: bool,
    /// Whether the file is binary (heuristic)
    pub is_binary: bool,
    /// Number of lines (for text files)
    pub line_count: Option<usize>,
}

/// A node in the file tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNode {
    /// Metadata for this node
    pub metadata: FileMetadata,
    /// Children (for directories)
    pub children: Vec<FileNode>,
    /// Whether this node is expanded in the UI
    #[serde(default)]
    pub is_expanded: bool,
}

impl FileNode {
    /// Create a new file node.
    pub fn new(metadata: FileMetadata) -> Self {
        Self {
            metadata,
            children: Vec::new(),
            is_expanded: false,
        }
    }

    /// Check if this node is a directory.
    pub fn is_directory(&self) -> bool {
        self.metadata.is_directory
    }

    /// Get the file name.
    pub fn name(&self) -> &str {
        &self.metadata.name
    }

    /// Get the full path.
    pub fn path(&self) -> &str {
        &self.metadata.path
    }
}

/// A tree structure representing the workspace files.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTree {
    /// Root node
    pub root: FileNode,
}

impl FileTree {
    /// Create an empty tree with just the root directory.
    pub fn empty(root_path: &Path) -> Self {
        let metadata = FileMetadata {
            name: root_path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "workspace".to_string()),
            path: root_path.to_string_lossy().to_string(),
            is_directory: true,
            size: None,
            modified: None,
            extension: None,
            is_hidden: false,
            is_binary: false,
            line_count: None,
        };
        Self {
            root: FileNode::new(metadata),
        }
    }

    /// Find a node by path.
    pub fn find(&self, path: &Path) -> Option<&FileNode> {
        find_node(&self.root, path)
    }

    /// Find a mutable node by path.
    pub fn find_mut(&mut self, path: &Path) -> Option<&mut FileNode> {
        find_node_mut(&mut self.root, path)
    }

    /// Collect all files matching a predicate.
    pub fn collect_files<F>(&self, predicate: F) -> Vec<&FileNode>
    where
        F: Fn(&FileNode) -> bool + Copy,
    {
        let mut result = Vec::new();
        collect_nodes(&self.root, predicate, &mut result);
        result
    }

    /// Get all file paths in the tree.
    pub fn all_paths(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        collect_paths(&self.root, &mut paths);
        paths
    }
}

fn find_node<'a>(node: &'a FileNode, path: &Path) -> Option<&'a FileNode> {
    let node_path = PathBuf::from(&node.metadata.path);
    if node_path == path {
        return Some(node);
    }
    if path.starts_with(&node_path) && node.metadata.is_directory {
        for child in &node.children {
            if let Some(found) = find_node(child, path) {
                return Some(found);
            }
        }
    }
    None
}

fn find_node_mut<'a>(node: &'a mut FileNode, path: &Path) -> Option<&'a mut FileNode> {
    let node_path = PathBuf::from(&node.metadata.path);
    if node_path == path {
        return Some(node);
    }
    if path.starts_with(&node_path) && node.metadata.is_directory {
        for child in &mut node.children {
            if let Some(found) = find_node_mut(child, path) {
                return Some(found);
            }
        }
    }
    None
}

fn collect_nodes<'a, F>(node: &'a FileNode, predicate: F, result: &mut Vec<&'a FileNode>)
where
    F: Fn(&FileNode) -> bool + Copy,
{
    if predicate(node) {
        result.push(node);
    }
    for child in &node.children {
        collect_nodes(child, predicate, result);
    }
}

fn collect_paths(node: &FileNode, paths: &mut Vec<PathBuf>) {
    paths.push(PathBuf::from(&node.metadata.path));
    for child in &node.children {
        collect_paths(child, paths);
    }
}

/// Build file metadata from a path.
pub fn build_metadata(path: &Path, root: &Path) -> Result<FileMetadata> {
    let metadata = std::fs::metadata(path)?;
    let name = path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let is_directory = metadata.is_dir();
    let is_hidden = name.starts_with('.');
    let extension = if is_directory {
        None
    } else {
        path.extension().map(|e| e.to_string_lossy().to_string())
    };

    let modified = metadata.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());

    let (size, is_binary, line_count) = if is_directory {
        (None, false, None)
    } else {
        let size = Some(metadata.len());
        let is_binary = is_binary_file(path, metadata.len())?;
        let line_count = if !is_binary && metadata.len() < 1024 * 1024 {
            std::fs::read_to_string(path)
                .ok()
                .map(|s| s.lines().count())
        } else {
            None
        };
        (size, is_binary, line_count)
    };

    Ok(FileMetadata {
        name,
        path: path.to_string_lossy().to_string(),
        is_directory,
        size,
        modified,
        extension,
        is_hidden,
        is_binary,
        line_count,
    })
}

/// Heuristically determine if a file is binary.
fn is_binary_file(path: &Path, size: u64) -> Result<bool> {
    // Skip large files
    if size > 1024 * 1024 {
        return Ok(true);
    }

    // Check extension first
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        let binary_exts = [
            "exe", "dll", "so", "dylib", "a", "o", "obj",
            "png", "jpg", "jpeg", "gif", "bmp", "ico", "svg",
            "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx",
            "zip", "tar", "gz", "bz2", "xz", "7z", "rar",
            "mp3", "mp4", "avi", "mov", "wav", "flac",
            "sqlite", "db", "bin",
        ];
        if binary_exts.contains(&ext.to_lowercase().as_str()) {
            return Ok(true);
        }
    }

    // Read first chunk and check for null bytes
    let mut file = std::fs::File::open(path)?;
    use std::io::Read;
    let mut buffer = [0u8; 8192];
    let bytes_read = file.read(&mut buffer)?;
    let content = &buffer[..bytes_read];

    // If we find null bytes, it's likely binary
    Ok(content.contains(&0))
}
