//! Integration tests for the VecInfra HTTP API.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

fn app() -> axum::Router {
    vecinfra_server::build_default_app()
}

async fn body_json(body: Body) -> Value {
    let bytes = body.collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn test_health() {
    let app = app();
    let resp = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn test_create_collection() {
    let app = app();
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "test", "dimensions": 3, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["name"], "test");
    assert_eq!(body["dimensions"], 3);
}

#[tokio::test]
async fn test_duplicate_collection() {
    let app = app();

    // First create
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "dup", "dimensions": 3, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Duplicate
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "dup", "dimensions": 3, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_get_missing_collection() {
    let app = app();
    let resp = app
        .oneshot(
            Request::get("/api/v1/collections/nonexistent")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn test_insert_vectors() {
    let app = app();

    // Create collection first
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "ins", "dimensions": 2, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Insert
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections/ins/vectors")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vectors": [
                        {"id": "v1", "vector": [1.0, 0.0], "metadata": {}},
                        {"id": "v2", "vector": [0.0, 1.0], "metadata": {}}
                    ]})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["inserted"], 2);
}

#[tokio::test]
async fn test_insert_wrong_dimensions() {
    let app = app();

    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "dims", "dimensions": 3, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = app
        .oneshot(
            Request::post("/api/v1/collections/dims/vectors")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vectors": [
                        {"id": "v1", "vector": [1.0, 0.0], "metadata": {}}
                    ]})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_search() {
    let app = app();

    // Create + insert
    app.clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "srch", "dimensions": 2, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections/srch/vectors")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vectors": [
                        {"id": "v1", "vector": [1.0, 0.0], "metadata": {"label": "x"}},
                        {"id": "v2", "vector": [0.0, 1.0], "metadata": {"label": "y"}}
                    ]})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    // Search
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections/srch/search")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vector": [1.0, 0.0], "top_k": 2}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    let results = body.as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["id"], "v1");
}

#[tokio::test]
async fn test_delete_collection() {
    let app = app();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "del", "dimensions": 2, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let resp = app
        .oneshot(
            Request::delete("/api/v1/collections/del")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_validation_empty_name() {
    let app = app();
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "", "dimensions": 3, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_validation_zero_dimensions() {
    let app = app();
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "zd", "dimensions": 0, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_validation_top_k() {
    let app = app();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "tk", "dimensions": 2, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    // top_k = 0 should be rejected
    let resp = app
        .oneshot(
            Request::post("/api/v1/collections/tk/search")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vector": [1.0, 0.0], "top_k": 0}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_vector_count() {
    let app = app();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "cnt", "dimensions": 2, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections/cnt/vectors")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vectors": [
                        {"id": "v1", "vector": [1.0, 0.0], "metadata": {}}
                    ]})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let resp = app
        .oneshot(
            Request::get("/api/v1/collections/cnt/count")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["count"], 1);
}

#[tokio::test]
async fn test_update_collection() {
    let app = app();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "upd", "dimensions": 2, "metric": "cosine", "description": "old"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let resp = app
        .oneshot(
            Request::patch("/api/v1/collections/upd")
                .header("content-type", "application/json")
                .body(Body::from(json!({"description": "new"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["description"], "new");
}

#[tokio::test]
async fn test_search_with_filter() {
    let app = app();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"name": "flt", "dimensions": 2, "metric": "cosine"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    app.clone()
        .oneshot(
            Request::post("/api/v1/collections/flt/vectors")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vectors": [
                        {"id": "v1", "vector": [1.0, 0.0], "metadata": {"type": "a"}},
                        {"id": "v2", "vector": [0.9, 0.1], "metadata": {"type": "b"}}
                    ]})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let resp = app
        .oneshot(
            Request::post("/api/v1/collections/flt/search")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"vector": [1.0, 0.0], "top_k": 10, "filter": {"type": "a"}}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    let results = body.as_array().unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["id"], "v1");
}
