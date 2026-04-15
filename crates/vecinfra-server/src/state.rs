use std::sync::Arc;

use vecinfra_store::VectorStore;

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<dyn VectorStore>,
}
