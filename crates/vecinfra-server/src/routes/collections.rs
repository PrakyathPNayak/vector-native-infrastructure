use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};
use vecinfra_common::CollectionConfig;

use crate::state::AppState;

pub async fn create_collection(
    State(state): State<AppState>,
    Json(config): Json<CollectionConfig>,
) -> (StatusCode, Json<Value>) {
    match state.store.create_collection(config).await {
        Ok(col) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(col).unwrap()),
        ),
        Err(vecinfra_common::VecInfraError::CollectionExists(name)) => (
            StatusCode::CONFLICT,
            Json(json!({"error": format!("collection already exists: {name}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}

pub async fn list_collections(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    match state.store.list_collections().await {
        Ok(cols) => (StatusCode::OK, Json(serde_json::to_value(cols).unwrap())),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}

pub async fn get_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> (StatusCode, Json<Value>) {
    match state.store.get_collection(&name).await {
        Ok(col) => (StatusCode::OK, Json(serde_json::to_value(col).unwrap())),
        Err(vecinfra_common::VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("collection not found: {name}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}

pub async fn drop_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> (StatusCode, Json<Value>) {
    match state.store.drop_collection(&name).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({"message": format!("collection '{name}' dropped")})),
        ),
        Err(vecinfra_common::VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("collection not found: {name}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}
