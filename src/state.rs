use crate::storage::{InMemoryRepository, Repository};
use std::sync::Arc;

/// Application state held in shared arc
pub struct AppState {
    pub repository: Arc<dyn Repository>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            repository: Arc::new(InMemoryRepository::new()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
