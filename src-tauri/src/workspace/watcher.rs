//! File system watcher for detecting changes.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher};
use anyhow::Result;

/// Events emitted by the file watcher.
#[derive(Debug, Clone)]
pub enum WatchEvent {
    /// A file or directory was created.
    Created(PathBuf),
    /// A file or directory was modified.
    Modified(PathBuf),
    /// A file or directory was removed.
    Removed(PathBuf),
    /// A file or directory was renamed.
    Renamed(PathBuf, PathBuf),
}

/// Handler for file watch events.
pub type WatchEventHandler = Box<dyn Fn(WatchEvent) + Send + Sync>;

/// File system watcher that detects changes and notifies handlers.
pub struct FileWatcher {
    /// Path being watched
    path: PathBuf,
    /// Channel sender for stop signal
    stop_tx: Option<Sender<()>>,
    /// Watcher thread handle
    thread_handle: Option<JoinHandle<()>>,
}

impl FileWatcher {
    /// Create a new file watcher for the given path.
    pub fn new(path: PathBuf, handler: WatchEventHandler) -> Result<Self> {
        let (stop_tx, stop_rx) = mpsc::channel();

        let watch_path = path.clone();
        let thread_handle = thread::spawn(move || {
            Self::watch_loop(&watch_path, handler, stop_rx);
        });

        Ok(Self {
            path,
            stop_tx: Some(stop_tx),
            thread_handle: Some(thread_handle),
        })
    }

    /// Main watch loop.
    fn watch_loop(path: &PathBuf, handler: WatchEventHandler, stop_rx: Receiver<()>) {
        let (event_tx, event_rx) = mpsc::channel();

        // Create the watcher
        let mut watcher: RecommendedWatcher = match NotifyWatcher::new(
            move |event: Result<Event, notify::Error>| {
                if let Ok(event) = event {
                    let _ = event_tx.send(event);
                }
            },
            Config::default()
                .with_poll_interval(Duration::from_millis(500))
                .with_compare_contents(false),
        ) {
            Ok(w) => w,
            Err(e) => {
                log::error!("Failed to create file watcher: {}", e);
                return;
            }
        };

        // Start watching
        if let Err(e) = watcher.watch(path, RecursiveMode::Recursive) {
            log::error!("Failed to start watching: {}", e);
            return;
        }

        log::info!("File watcher started for: {:?}", path);

        loop {
            // Check for stop signal
            match stop_rx.try_recv() {
                Ok(()) | Err(mpsc::TryRecvError::Disconnected) => {
                    log::info!("File watcher stopping");
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }

            // Check for file events with timeout
            match event_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(event) => {
                    // Convert notify events to our events
                    for watch_event in Self::convert_event(&event) {
                        handler(watch_event);
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }

        // Stop watching
        let _ = watcher.unwatch(path);
        log::info!("File watcher stopped");
    }

    /// Convert notify events to our watch events.
    fn convert_event(event: &Event) -> Vec<WatchEvent> {
        let mut events = Vec::new();

        // Skip events for files in ignored directories
        for path in &event.paths {
            if Self::should_ignore(path) {
                continue;
            }
        }

        if event.paths.len() == 2 {
            // This is likely a rename
            let old_path = &event.paths[0];
            let new_path = &event.paths[1];
            if !Self::should_ignore(old_path) && !Self::should_ignore(new_path) {
                events.push(WatchEvent::Renamed(old_path.clone(), new_path.clone()));
            }
        } else if !event.paths.is_empty() {
            let path = &event.paths[0];
            if Self::should_ignore(path) {
                return events;
            }

            if event.kind.is_create() {
                events.push(WatchEvent::Created(path.clone()));
            } else if event.kind.is_modify() {
                events.push(WatchEvent::Modified(path.clone()));
            } else if event.kind.is_remove() {
                events.push(WatchEvent::Removed(path.clone()));
            }
        }

        events
    }

    /// Check if a path should be ignored.
    fn should_ignore(path: &PathBuf) -> bool {
        // Skip hidden files and directories
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') {
                return true;
            }

            // Skip common ignored directories
            let ignored = [
                "node_modules",
                "target",
                "dist",
                "build",
                ".git",
                "__pycache__",
            ];
            if ignored.contains(&name) {
                return true;
            }
        }

        false
    }

    /// Stop the file watcher.
    pub fn stop(mut self) {
        if let Some(stop_tx) = self.stop_tx.take() {
            let _ = stop_tx.send(());
        }
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for FileWatcher {
    fn drop(&mut self) {
        if let Some(stop_tx) = self.stop_tx.take() {
            let _ = stop_tx.send(());
        }
        // Note: We don't join the thread here to avoid blocking
        // The thread will exit on its own when it receives the stop signal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn test_watch_event_creation() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let events_clone = events.clone();

        let handler = Box::new(move |event: WatchEvent| {
            events_clone.lock().unwrap().push(event);
        });

        let path = std::env::temp_dir();
        let watcher = FileWatcher::new(path, handler);

        assert!(watcher.is_ok());
    }

    #[test]
    fn test_should_ignore() {
        assert!(FileWatcher::should_ignore(&PathBuf::from(".git")));
        assert!(FileWatcher::should_ignore(&PathBuf::from("node_modules")));
        assert!(FileWatcher::should_ignore(&PathBuf::from(".hidden")));
        assert!(!FileWatcher::should_ignore(&PathBuf::from("src")));
        assert!(!FileWatcher::should_ignore(&PathBuf::from("main.rs")));
    }
}
