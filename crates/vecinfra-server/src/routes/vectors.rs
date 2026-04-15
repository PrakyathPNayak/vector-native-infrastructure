use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use vecinfra_common::{SearchRequest, VecInfraError, VectorRecord};

use crate::state::AppState;

#[derive(Deserialize)]
pub struct InsertBody {
    pub vectors: Vec<VectorRecord>,
}

#[derive(Deserialize)]
pub struct DeleteBody {
    pub ids: Vec<String>,
}

pub async fn insert_vectors(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(body): Json<InsertBody>,
) -> (StatusCode, Json<Value>) {
    match state.store.insert_vectors(&name, body.vectors).await {
        Ok(count) => (StatusCode::OK, Json(json!({"inserted": count}))),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("collection not found: {name}")})),
        ),
        Err(VecInfraError::DimensionMismatch { expected, got }) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("dimension mismatch: expected {expected}, got {got}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}

pub async fn search_vectors(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(request): Json<SearchRequest>,
) -> (StatusCode, Json<Value>) {
    match state.store.search(&name, request).await {
        Ok(results) => (StatusCode::OK, Json(serde_json::to_value(results).unwrap())),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("collection not found: {name}")})),
        ),
        Err(VecInfraError::DimensionMismatch { expected, got }) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": format!("dimension mismatch: expected {expected}, got {got}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}

pub async fn delete_vectors(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(body): Json<DeleteBody>,
) -> (StatusCode, Json<Value>) {
    match state.store.delete_vectors(&name, body.ids).await {
        Ok(count) => (StatusCode::OK, Json(json!({"deleted": count}))),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("collection not found: {name}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}

pub async fn get_vector(
    State(state): State<AppState>,
    Path((name, id)): Path<(String, String)>,
) -> (StatusCode, Json<Value>) {
    match state.store.get_vector(&name, &id).await {
        Ok(v) => (StatusCode::OK, Json(serde_json::to_value(v).unwrap())),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("collection not found: {name}")})),
        ),
        Err(VecInfraError::VectorNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(json!({"error": format!("vector not found: {id}")})),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error": e.to_string()})),
        ),
    }
}
