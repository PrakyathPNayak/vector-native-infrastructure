//! Collection management route handlers.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use vecinfra_common::{validate_collection_config, validate_description, CollectionConfig};

use crate::state::AppState;

fn error_response(code: &str, message: String) -> Value {
    json!({"error": {"code": code, "message": message}})
}

#[derive(Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    100
}

#[derive(Deserialize)]
pub struct UpdateCollectionBody {
    pub description: Option<String>,
}

pub async fn create_collection(
    State(state): State<AppState>,
    Json(config): Json<CollectionConfig>,
) -> (StatusCode, Json<Value>) {
    if let Err(e) = validate_collection_config(&config) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(error_response("VALIDATION_ERROR", e.to_string())),
        );
    }

    match state.store.create_collection(config).await {
        Ok(col) => (
            StatusCode::CREATED,
            Json(serde_json::to_value(col).unwrap()),
        ),
        Err(vecinfra_common::VecInfraError::CollectionExists(name)) => (
            StatusCode::CONFLICT,
            Json(error_response(
                "CONFLICT",
                format!("collection already exists: {name}"),
            )),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
        ),
    }
}

pub async fn list_collections(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> (StatusCode, Json<Value>) {
    match state.store.list_collections().await {
        Ok(mut cols) => {
            cols.sort_by(|a, b| a.name.cmp(&b.name));
            let total = cols.len();
            let page: Vec<_> = cols
                .into_iter()
                .skip(params.offset)
                .take(params.limit)
                .collect();
            (
                StatusCode::OK,
                Json(json!({
                    "collections": page,
                    "total": total,
                    "limit": params.limit,
                    "offset": params.offset,
                })),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(error_response("INTERNAL_ERROR", e.to_string())),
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

pub async fn update_collection(
    State(state): State<AppState>,
    Path(name): Path<String>,
    Json(body): Json<UpdateCollectionBody>,
) -> (StatusCode, Json<Value>) {
    if let Err(e) = validate_description(body.description.as_deref()) {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(error_response("VALIDATION_ERROR", e.to_string())),
        );
    }
    match state.store.update_collection(&name, body.description).await {
        Ok(col) => (StatusCode::OK, Json(serde_json::to_value(col).unwrap())),
        Err(vecinfra_common::VecInfraError::CollectionNotFound(_)) => (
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
