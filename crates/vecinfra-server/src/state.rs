//! Application state shared across all route handlers.

use std::sync::Arc;

use vecinfra_store::VectorStore;

/// Shared application state containing the vector store.
#[derive(Clone)]
pub struct AppState {
    /// The vector store backend.
    pub store: Arc<dyn VectorStore>,
}
