//! Vector operation route handlers (insert, search, delete, get, batch).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use vecinfra_common::{SearchRequest, VecInfraError, VectorRecord};

use crate::state::AppState;

fn error_response(code: &str, message: String) -> Value {
    json!({"error": {"code": code, "message": message}})
}

#[derive(Deserialize)]
pub struct InsertBody {
    pub vectors: Vec<VectorRecord>,
}

#[derive(Deserialize)]
pub struct DeleteBody {
    pub ids: Vec<String>,
}

#[derive(Deserialize)]
pub struct BatchGetBody {
    pub ids: Vec<String>,
}

pub async fn insert_vectors(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(body): Json<InsertBody>,
) -> (StatusCode, Json<Value>) {
    // Validate non-empty vectors list
    if body.vectors.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(error_response(
                "VALIDATION_ERROR",
                "vectors list must not be empty".into(),
            )),
        );
    }
    // Validate batch size
    if body.vectors.len() > 10000 {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(error_response(
                "VALIDATION_ERROR",
                "batch size must not exceed 10000".into(),
            )),
        );
    }
    // Validate vector IDs
    for v in &body.vectors {
        if v.id.is_empty() || v.id.len() > 256 {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(error_response(
                    "VALIDATION_ERROR",
                    format!(
                        "vector id must be 1-256 characters, got {} chars",
                        v.id.len()
                    ),
                )),
            );
        }
    }

    match state.store.insert_vectors(&name, body.vectors).await {
        Ok(count) => (StatusCode::OK, Json(json!({"inserted": count}))),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(error_response(
                "NOT_FOUND",
                format!("collection not found: {name}"),
            )),
        ),
        Err(VecInfraError::DimensionMismatch { expected, got }) => (
            StatusCode::BAD_REQUEST,
            Json(error_response(
                "DIMENSION_MISMATCH",
                format!("dimension mismatch: expected {expected}, got {got}"),
            )),
        ),
        Err(VecInfraError::InvalidRequest(msg)) => (
            StatusCode::BAD_REQUEST,
            Json(error_response("INVALID_REQUEST", msg)),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
        ),
    }
}

pub async fn search_vectors(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(request): Json<SearchRequest>,
) -> (StatusCode, Json<Value>) {
    // Validate top_k
    if request.top_k < 1 || request.top_k > 10000 {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(error_response(
                "VALIDATION_ERROR",
                "top_k must be between 1 and 10000".into(),
            )),
        );
    }

    match state.store.search(&name, request).await {
        Ok(results) => (StatusCode::OK, Json(serde_json::to_value(results).unwrap())),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(error_response(
                "NOT_FOUND",
                format!("collection not found: {name}"),
            )),
        ),
        Err(VecInfraError::DimensionMismatch { expected, got }) => (
            StatusCode::BAD_REQUEST,
            Json(error_response(
                "DIMENSION_MISMATCH",
                format!("dimension mismatch: expected {expected}, got {got}"),
            )),
        ),
        Err(VecInfraError::InvalidRequest(msg)) => (
            StatusCode::BAD_REQUEST,
            Json(error_response("INVALID_REQUEST", msg)),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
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
            Json(error_response(
                "NOT_FOUND",
                format!("collection not found: {name}"),
            )),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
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
            Json(error_response(
                "NOT_FOUND",
                format!("collection not found: {name}"),
            )),
        ),
        Err(VecInfraError::VectorNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(error_response(
                "NOT_FOUND",
                format!("vector not found: {id}"),
            )),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
        ),
    }
}

pub async fn vector_count(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> (StatusCode, Json<Value>) {
    match state.store.get_collection(&name).await {
        Ok(col) => (StatusCode::OK, Json(json!({"count": col.vector_count}))),
        Err(VecInfraError::CollectionNotFound(_)) => (
            StatusCode::NOT_FOUND,
            Json(error_response(
                "NOT_FOUND",
                format!("collection not found: {name}"),
            )),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
        ),
    }
}

pub async fn batch_get_vectors(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(body): Json<BatchGetBody>,
) -> (StatusCode, Json<Value>) {
    let mut results = Vec::new();
    let mut not_found = Vec::new();

    for id in &body.ids {
        match state.store.get_vector(&name, id).await {
            Ok(v) => results.push(serde_json::to_value(v).unwrap()),
            Err(VecInfraError::VectorNotFound(_)) => not_found.push(id.clone()),
            Err(VecInfraError::CollectionNotFound(_)) => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(error_response(
                        "NOT_FOUND",
                        format!("collection not found: {name}"),
                    )),
                )
            }
            Err(e) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(error_response("INTERNAL_ERROR", e.to_string())),
                )
            }
        }
    }

    (
        StatusCode::OK,
        Json(json!({"vectors": results, "not_found": not_found})),
    )
}
