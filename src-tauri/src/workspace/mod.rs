//! Workspace indexing, metadata, and file watch layer.
//!
//! This module provides:
//! - File tree management with normalized paths
//! - Metadata caching for files and directories
//! - File system watching for change detection
//! - Index invalidation for dependent systems

mod index;
mod watcher;
mod tree;

pub use index::WorkspaceIndex;
pub use watcher::{FileWatcher, WatchEvent, WatchEventHandler};
pub use tree::{FileTree, FileNode, FileMetadata};

use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;

/// Workspace service that coordinates indexing, watching, and metadata.
pub struct WorkspaceService {
    /// Root path of the workspace
    root: PathBuf,
    /// File tree index
    index: Arc<RwLock<WorkspaceIndex>>,
    /// File watcher
    watcher: Option<FileWatcher>,
}

impl WorkspaceService {
    /// Create a new workspace service for the given root path.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root: root.clone(),
            index: Arc::new(RwLock::new(WorkspaceIndex::new(root))),
            watcher: None,
        }
    }

    /// Initialize the workspace service, building the initial index.
    pub async fn initialize(&mut self) -> Result<()> {
        // Build initial index
        {
            let mut index = self.index.write().await;
            index.build()?;
        }

        // Start file watcher
        let index = self.index.clone();
        let handler = Box::new(move |event: WatchEvent| {
            let index = index.clone();
            tokio::spawn(async move {
                let mut idx = index.write().await;
                match event {
                    WatchEvent::Created(path) => {
                        let _ = idx.add_path(&path);
                    }
                    WatchEvent::Modified(path) => {
                        let _ = idx.update_path(&path);
                    }
                    WatchEvent::Removed(path) => {
                        idx.remove_path(&path);
                    }
                    WatchEvent::Renamed(old_path, new_path) => {
                        idx.remove_path(&old_path);
                        let _ = idx.add_path(&new_path);
                    }
                }
            });
        });

        self.watcher = Some(FileWatcher::new(self.root.clone(), handler)?);

        Ok(())
    }

    /// Get the file tree for rendering.
    pub async fn get_tree(&self) -> FileTree {
        let index = self.index.read().await;
        index.get_tree()
    }

    /// Get metadata for a specific file.
    pub async fn get_metadata(&self, path: &PathBuf) -> Option<FileMetadata> {
        let index = self.index.read().await;
        index.get_metadata(path).cloned()
    }

    /// Check if a path exists in the index.
    pub async fn exists(&self, path: &PathBuf) -> bool {
        let index = self.index.read().await;
        index.exists(path)
    }

    /// Invalidate caches for a path (called when file changes externally).
    pub async fn invalidate(&self, path: &PathBuf) {
        let mut index = self.index.write().await;
        index.invalidate(path);
    }

    /// Stop the file watcher.
    pub fn stop(&mut self) {
        if let Some(watcher) = self.watcher.take() {
            watcher.stop();
        }
    }
}

impl Drop for WorkspaceService {
    fn drop(&mut self) {
        self.stop();
    }
}
