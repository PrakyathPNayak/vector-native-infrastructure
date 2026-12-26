//! Health check endpoint.

use axum::Json;
use serde_json::{json, Value};

/// Returns server health status and version.
pub async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
