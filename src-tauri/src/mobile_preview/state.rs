use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use tokio::sync::watch;

/// Preview state machine
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum PreviewState {
    Idle,
    Starting { message: String },
    Building { progress: Option<u8> },
    Ready { preview_url: String, port: u16 },
    Error { message: String, recoverable: bool },
}

impl PreviewState {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Starting { .. } | Self::Building { .. } | Self::Ready { .. })
    }
}

/// Preview status tracker with reactive state
pub struct StatusTracker {
    state: watch::Sender<PreviewState>,
    progress: Arc<AtomicU8>,
}

impl StatusTracker {
    pub fn new() -> Self {
        let (tx, _rx) = watch::channel(PreviewState::Idle);
        Self {
            state: tx,
            progress: Arc::new(AtomicU8::new(0)),
        }
    }

    pub fn set_state(&self, state: PreviewState) {
        let _ = self.state.send(state);
    }

    pub fn get_state(&self) -> PreviewState {
        self.state.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<PreviewState> {
        self.state.subscribe()
    }

    pub fn set_progress(&self, progress: u8) {
        self.progress.store(progress, Ordering::Relaxed);
        if let PreviewState::Building { .. } = self.get_state() {
            self.set_state(PreviewState::Building {
                progress: Some(progress),
            });
        }
    }

    pub fn set_ready(&self, url: String, port: u16) {
        self.set_state(PreviewState::Ready {
            preview_url: url,
            port,
        });
    }

    pub fn set_error(&self, message: String, recoverable: bool) {
        self.set_state(PreviewState::Error { message, recoverable });
    }

    pub fn reset(&self) {
        self.set_state(PreviewState::Idle);
        self.progress.store(0, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state_is_idle() {
        let tracker = StatusTracker::new();
        assert!(matches!(tracker.get_state(), PreviewState::Idle));
    }

    #[test]
    fn test_set_starting() {
        let tracker = StatusTracker::new();
        tracker.set_state(PreviewState::Starting {
            message: "Starting...".to_string(),
        });
        if let PreviewState::Starting { message } = tracker.get_state() {
            assert_eq!(message, "Starting...");
        } else {
            panic!("Expected Starting state");
        }
    }

    #[test]
    fn test_set_building() {
        let tracker = StatusTracker::new();
        tracker.set_state(PreviewState::Building { progress: None });
        assert!(matches!(tracker.get_state(), PreviewState::Building { .. }));
    }

    #[test]
    fn test_set_ready() {
        let tracker = StatusTracker::new();
        tracker.set_ready("http://localhost:19000".to_string(), 19000);
        if let PreviewState::Ready { preview_url, port } = tracker.get_state() {
            assert_eq!(preview_url, "http://localhost:19000");
            assert_eq!(port, 19000);
        } else {
            panic!("Expected Ready state");
        }
    }

    #[test]
    fn test_set_error_recoverable() {
        let tracker = StatusTracker::new();
        tracker.set_error("Port in use".to_string(), true);
        if let PreviewState::Error { message, recoverable } = tracker.get_state() {
            assert_eq!(message, "Port in use");
            assert!(recoverable);
        } else {
            panic!("Expected Error state");
        }
    }

    #[test]
    fn test_set_error_non_recoverable() {
        let tracker = StatusTracker::new();
        tracker.set_error("Fatal error".to_string(), false);
        if let PreviewState::Error { recoverable, .. } = tracker.get_state() {
            assert!(!recoverable);
        } else {
            panic!("Expected Error state");
        }
    }

    #[test]
    fn test_reset_goes_to_idle() {
        let tracker = StatusTracker::new();
        tracker.set_ready("http://localhost:19000".to_string(), 19000);
        tracker.reset();
        assert!(matches!(tracker.get_state(), PreviewState::Idle));
    }

    #[test]
    fn test_reset_clears_progress() {
        let tracker = StatusTracker::new();
        tracker.set_progress(50);
        tracker.reset();
        assert_eq!(tracker.progress.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_state_transitions() {
        let tracker = StatusTracker::new();

        // Idle -> Starting
        tracker.set_state(PreviewState::Starting {
            message: "Starting...".to_string(),
        });
        assert!(tracker.get_state().is_running());

        // Starting -> Building
        tracker.set_state(PreviewState::Building { progress: None });
        assert!(tracker.get_state().is_running());

        // Building -> Ready
        tracker.set_ready("http://localhost:19000".to_string(), 19000);
        assert!(tracker.get_state().is_running());

        // Ready -> Error (should not be running)
        tracker.set_error("Crashed".to_string(), true);
        assert!(!tracker.get_state().is_running());
    }

    #[test]
    fn test_subscribe_receives_updates() {
        let tracker = StatusTracker::new();
        let mut rx = tracker.subscribe();

        tracker.set_ready("http://localhost:19000".to_string(), 19000);

        // Receiver should see the latest value
        let state = rx.borrow().clone();
        assert!(matches!(state, PreviewState::Ready { .. }));
    }

    #[test]
    fn test_preview_state_is_running() {
        assert!(!PreviewState::Idle.is_running());
        assert!(PreviewState::Starting { message: "".to_string() }.is_running());
        assert!(PreviewState::Building { progress: None }.is_running());
        assert!(PreviewState::Ready { preview_url: "".to_string(), port: 0 }.is_running());
        assert!(!PreviewState::Error { message: "".to_string(), recoverable: false }.is_running());
    }
}
