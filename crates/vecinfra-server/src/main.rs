mod routes;
mod state;

use std::sync::Arc;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;
use vecinfra_store::MemoryVectorStore;

use crate::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let store = MemoryVectorStore::new();
    let state = AppState {
        store: Arc::new(store),
    };

    let app = Router::new()
        .route("/health", get(routes::health::health_check))
        .route(
            "/api/v1/collections",
            post(routes::collections::create_collection).get(routes::collections::list_collections),
        )
        .route(
            "/api/v1/collections/{name}",
            get(routes::collections::get_collection).delete(routes::collections::drop_collection),
        )
        .route(
            "/api/v1/collections/{name}/vectors",
            post(routes::vectors::insert_vectors).delete(routes::vectors::delete_vectors),
        )
        .route(
            "/api/v1/collections/{name}/search",
            post(routes::vectors::search_vectors),
        )
        .route(
            "/api/v1/collections/{name}/vectors/{id}",
            get(routes::vectors::get_vector),
        )
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let bind_addr = "0.0.0.0:8080";
    tracing::info!("VecInfra server listening on {bind_addr}");
    let listener = tokio::net::TcpListener::bind(bind_addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
