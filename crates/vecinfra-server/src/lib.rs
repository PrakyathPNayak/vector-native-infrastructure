//! HTTP API server for VecInfra vector database.

pub mod routes;
pub mod state;

use std::sync::Arc;

use axum::{
    extract::DefaultBodyLimit,
    handler::Handler,
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use vecinfra_store::MemoryVectorStore;

use crate::state::AppState;

/// Build the application router with all routes and middleware.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(routes::health::health_check))
        .route(
            "/api/v1/collections",
            post(routes::collections::create_collection).get(routes::collections::list_collections),
        )
        .route(
            "/api/v1/collections/{name}",
            get(routes::collections::get_collection)
                .patch(routes::collections::update_collection)
                .delete(routes::collections::drop_collection),
        )
        .route(
            "/api/v1/collections/{name}/vectors",
            post(routes::vectors::insert_vectors.layer(DefaultBodyLimit::max(
                routes::vectors::MAX_INSERT_BODY_BYTES,
            )))
            .delete(routes::vectors::delete_vectors),
        )
        .route(
            "/api/v1/collections/{name}/search",
            post(routes::vectors::search_vectors),
        )
        .route(
            "/api/v1/collections/{name}/count",
            get(routes::vectors::vector_count),
        )
        .route(
            "/api/v1/collections/{name}/vectors/batch",
            post(routes::vectors::batch_get_vectors),
        )
        .route(
            "/api/v1/collections/{name}/vectors/{id}",
            get(routes::vectors::get_vector),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// Create a default application with an in-memory store.
pub fn build_default_app() -> Router {
    let store = MemoryVectorStore::new();
    let state = AppState {
        store: Arc::new(store),
    };
    build_router(state)
}
