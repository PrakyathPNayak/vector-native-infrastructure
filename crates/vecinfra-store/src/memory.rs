//! In-memory vector store implementation.
//!
//! Uses `Arc<RwLock<HashMap>>` for thread-safe concurrent access.
//! Features: NaN/Infinity validation, norm caching, metadata filtering,
//! and partial sort for efficient top-k retrieval.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::RwLock;
use vecinfra_common::{
    validate_collection_config, validate_description, validate_top_k, validate_vector_id,
    Collection, CollectionConfig, DistanceMetric, SearchRequest, SearchResult, VecInfraError,
    VectorRecord,
};

use crate::traits::VectorStore;

struct CollectionState {
    metadata: Collection,
    vectors: HashMap<String, VectorRecord>,
    /// Cached L2 norms for each vector, keyed by vector ID.
    norms: HashMap<String, f32>,
}

/// In-memory vector store backed by `HashMap`.
///
/// Data is not persisted — all collections and vectors are lost when dropped.
#[derive(Clone)]
pub struct MemoryVectorStore {
    collections: Arc<RwLock<HashMap<String, CollectionState>>>,
}

impl MemoryVectorStore {
    pub fn new() -> Self {
        Self {
            collections: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for MemoryVectorStore {
    fn default() -> Self {
        Self::new()
    }
}

fn l2_norm(v: &[f32]) -> f32 {
    v.iter().map(|x| x * x).sum::<f32>().sqrt()
}

/// Cosine similarity using a precomputed norm for `b`.
/// Returns 0.0 for zero vectors (well-defined behavior).
fn cosine_similarity_with_norm(a: &[f32], b: &[f32], norm_a: f32, norm_b: f32) -> f32 {
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    dot / (norm_a * norm_b)
}

fn euclidean_distance(a: &[f32], b: &[f32]) -> f32 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt()
}

fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

/// Simple key-value exact match filtering on metadata.
///
/// Non-object filters never match. Empty object filters match all records.
/// Non-empty object filters require object metadata containing every key/value pair.
fn matches_filter(metadata: &serde_json::Value, filter: &serde_json::Value) -> bool {
    let Some(filter_obj) = filter.as_object() else {
        return false;
    };
    if filter_obj.is_empty() {
        return true;
    }
    let Some(meta_obj) = metadata.as_object() else {
        return false;
    };
    filter_obj
        .iter()
        .all(|(key, val)| meta_obj.get(key) == Some(val))
}

/// Compute a score where higher is better for all metrics.
fn compute_score(metric: DistanceMetric, a: &[f32], b: &[f32], norm_a: f32, norm_b: f32) -> f32 {
    match metric {
        DistanceMetric::Cosine => cosine_similarity_with_norm(a, b, norm_a, norm_b),
        // Negate euclidean so that smaller distance => higher score
        DistanceMetric::Euclidean => -euclidean_distance(a, b),
        DistanceMetric::DotProduct => dot_product(a, b),
    }
}

#[async_trait]
impl VectorStore for MemoryVectorStore {
    async fn create_collection(
        &self,
        config: CollectionConfig,
    ) -> Result<Collection, VecInfraError> {
        validate_collection_config(&config)?;
        let mut store = self.collections.write().await;
        if store.contains_key(&config.name) {
            return Err(VecInfraError::CollectionExists(config.name));
        }
        let now = chrono::Utc::now();
        let collection = Collection {
            id: uuid::Uuid::new_v4(),
            name: config.name.clone(),
            dimensions: config.dimensions,
            metric: config.metric,
            description: config.description,
            vector_count: 0,
            created_at: now,
            updated_at: now,
        };
        store.insert(
            config.name,
            CollectionState {
                metadata: collection.clone(),
                vectors: HashMap::new(),
                norms: HashMap::new(),
            },
        );
        Ok(collection)
    }

    async fn list_collections(&self) -> Result<Vec<Collection>, VecInfraError> {
        let store = self.collections.read().await;
        Ok(store.values().map(|cs| cs.metadata.clone()).collect())
    }

    async fn get_collection(&self, name: &str) -> Result<Collection, VecInfraError> {
        let store = self.collections.read().await;
        store
            .get(name)
            .map(|cs| cs.metadata.clone())
            .ok_or_else(|| VecInfraError::CollectionNotFound(name.to_string()))
    }

    async fn update_collection(
        &self,
        name: &str,
        description: Option<String>,
    ) -> Result<Collection, VecInfraError> {
        validate_description(description.as_deref())?;
        let mut store = self.collections.write().await;
        let cs = store
            .get_mut(name)
            .ok_or_else(|| VecInfraError::CollectionNotFound(name.to_string()))?;
        cs.metadata.description = description;
        cs.metadata.updated_at = chrono::Utc::now();
        Ok(cs.metadata.clone())
    }

    async fn drop_collection(&self, name: &str) -> Result<(), VecInfraError> {
        let mut store = self.collections.write().await;
        store
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| VecInfraError::CollectionNotFound(name.to_string()))
    }

    async fn insert_vectors(
        &self,
        collection: &str,
        vectors: Vec<VectorRecord>,
    ) -> Result<usize, VecInfraError> {
        let mut store = self.collections.write().await;
        let cs = store
            .get_mut(collection)
            .ok_or_else(|| VecInfraError::CollectionNotFound(collection.to_string()))?;

        let dims = cs.metadata.dimensions;
        for v in &vectors {
            validate_vector_id(&v.id)?;
            if v.vector.len() != dims {
                return Err(VecInfraError::DimensionMismatch {
                    expected: dims,
                    got: v.vector.len(),
                });
            }
            if v.vector.iter().any(|x| x.is_nan() || x.is_infinite()) {
                return Err(VecInfraError::InvalidRequest(format!(
                    "vector '{}' contains NaN or Infinity",
                    v.id
                )));
            }
        }

        let mut upserted_ids = HashSet::with_capacity(vectors.len());
        for v in vectors {
            let norm = l2_norm(&v.vector);
            upserted_ids.insert(v.id.clone());
            cs.norms.insert(v.id.clone(), norm);
            cs.vectors.insert(v.id.clone(), v);
        }
        cs.metadata.vector_count = cs.vectors.len();
        cs.metadata.updated_at = chrono::Utc::now();
        Ok(upserted_ids.len())
    }

    async fn search(
        &self,
        collection: &str,
        request: SearchRequest,
    ) -> Result<Vec<SearchResult>, VecInfraError> {
        validate_top_k(request.top_k)?;
        let store = self.collections.read().await;
        let cs = store
            .get(collection)
            .ok_or_else(|| VecInfraError::CollectionNotFound(collection.to_string()))?;

        if request.vector.len() != cs.metadata.dimensions {
            return Err(VecInfraError::DimensionMismatch {
                expected: cs.metadata.dimensions,
                got: request.vector.len(),
            });
        }

        if request.vector.iter().any(|v| v.is_nan() || v.is_infinite()) {
            return Err(VecInfraError::InvalidRequest(
                "query vector contains NaN or Infinity".into(),
            ));
        }

        let query_norm = l2_norm(&request.vector);
        let include_metadata = request.include_metadata;

        let mut scored: Vec<SearchResult> = cs
            .vectors
            .values()
            .filter(|vr| match request.filter.as_ref() {
                Some(f) => matches_filter(&vr.metadata, f),
                None => true,
            })
            .map(|vr| {
                let stored_norm = cs
                    .norms
                    .get(&vr.id)
                    .copied()
                    .unwrap_or_else(|| l2_norm(&vr.vector));
                let score = compute_score(
                    cs.metadata.metric,
                    &request.vector,
                    &vr.vector,
                    query_norm,
                    stored_norm,
                );
                SearchResult {
                    id: vr.id.clone(),
                    score,
                    metadata: if include_metadata {
                        vr.metadata.clone()
                    } else {
                        serde_json::Value::Null
                    },
                }
            })
            .collect();

        // Use partial sort for efficiency: O(n) average via select_nth_unstable_by
        if scored.len() > request.top_k {
            scored.select_nth_unstable_by(request.top_k, |a, b| {
                b.score
                    .partial_cmp(&a.score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            scored.truncate(request.top_k);
        }
        scored.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(scored)
    }

    async fn delete_vectors(
        &self,
        collection: &str,
        ids: Vec<String>,
    ) -> Result<usize, VecInfraError> {
        let mut store = self.collections.write().await;
        let cs = store
            .get_mut(collection)
            .ok_or_else(|| VecInfraError::CollectionNotFound(collection.to_string()))?;

        let mut deleted = 0;
        for id in &ids {
            if cs.vectors.remove(id).is_some() {
                cs.norms.remove(id);
                deleted += 1;
            }
        }
        cs.metadata.vector_count = cs.vectors.len();
        cs.metadata.updated_at = chrono::Utc::now();
        Ok(deleted)
    }

    async fn get_vector(&self, collection: &str, id: &str) -> Result<VectorRecord, VecInfraError> {
        let store = self.collections.read().await;
        let cs = store
            .get(collection)
            .ok_or_else(|| VecInfraError::CollectionNotFound(collection.to_string()))?;
        cs.vectors
            .get(id)
            .cloned()
            .ok_or_else(|| VecInfraError::VectorNotFound(id.to_string()))
    }

    async fn get_vectors(
        &self,
        collection: &str,
        ids: &[String],
    ) -> Result<(Vec<VectorRecord>, Vec<String>), VecInfraError> {
        let store = self.collections.read().await;
        let cs = store
            .get(collection)
            .ok_or_else(|| VecInfraError::CollectionNotFound(collection.to_string()))?;
        let mut found = Vec::with_capacity(ids.len());
        let mut not_found = Vec::new();
        for id in ids {
            match cs.vectors.get(id) {
                Some(v) => found.push(v.clone()),
                None => not_found.push(id.clone()),
            }
        }
        Ok((found, not_found))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn test_config(name: &str, dims: usize) -> CollectionConfig {
        CollectionConfig {
            name: name.to_string(),
            dimensions: dims,
            metric: DistanceMetric::Cosine,
            description: Some("test collection".to_string()),
        }
    }

    fn make_vector(id: &str, values: Vec<f32>) -> VectorRecord {
        VectorRecord {
            id: id.to_string(),
            vector: values,
            metadata: json!({"label": id}),
        }
    }

    #[tokio::test]
    async fn test_create_and_list_collections() {
        let store = MemoryVectorStore::new();
        let col = store
            .create_collection(test_config("test", 3))
            .await
            .unwrap();
        assert_eq!(col.name, "test");
        assert_eq!(col.dimensions, 3);
        assert_eq!(col.vector_count, 0);

        let list = store.list_collections().await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "test");
    }

    #[tokio::test]
    async fn test_duplicate_collection() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("dup", 3))
            .await
            .unwrap();
        let result = store.create_collection(test_config("dup", 3)).await;
        assert!(matches!(result, Err(VecInfraError::CollectionExists(_))));
    }

    #[tokio::test]
    async fn test_get_collection() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("col", 4))
            .await
            .unwrap();
        let col = store.get_collection("col").await.unwrap();
        assert_eq!(col.dimensions, 4);

        let not_found = store.get_collection("missing").await;
        assert!(matches!(
            not_found,
            Err(VecInfraError::CollectionNotFound(_))
        ));
    }

    #[tokio::test]
    async fn test_drop_collection() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("drop_me", 2))
            .await
            .unwrap();
        store.drop_collection("drop_me").await.unwrap();
        let list = store.list_collections().await.unwrap();
        assert!(list.is_empty());

        let err = store.drop_collection("drop_me").await;
        assert!(matches!(err, Err(VecInfraError::CollectionNotFound(_))));
    }

    #[tokio::test]
    async fn test_insert_and_get_vectors() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("vecs", 3))
            .await
            .unwrap();

        let vectors = vec![
            make_vector("v1", vec![1.0, 0.0, 0.0]),
            make_vector("v2", vec![0.0, 1.0, 0.0]),
        ];
        let count = store.insert_vectors("vecs", vectors).await.unwrap();
        assert_eq!(count, 2);

        let col = store.get_collection("vecs").await.unwrap();
        assert_eq!(col.vector_count, 2);

        let v1 = store.get_vector("vecs", "v1").await.unwrap();
        assert_eq!(v1.vector, vec![1.0, 0.0, 0.0]);
    }

    #[tokio::test]
    async fn test_dimension_mismatch() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("dim", 3))
            .await
            .unwrap();

        let bad = vec![make_vector("bad", vec![1.0, 2.0])];
        let result = store.insert_vectors("dim", bad).await;
        assert!(matches!(
            result,
            Err(VecInfraError::DimensionMismatch {
                expected: 3,
                got: 2
            })
        ));
    }

    #[tokio::test]
    async fn test_search_cosine() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("search", 3))
            .await
            .unwrap();

        let vectors = vec![
            make_vector("a", vec![1.0, 0.0, 0.0]),
            make_vector("b", vec![0.0, 1.0, 0.0]),
            make_vector("c", vec![0.9, 0.1, 0.0]),
        ];
        store.insert_vectors("search", vectors).await.unwrap();

        let results = store
            .search(
                "search",
                SearchRequest {
                    vector: vec![1.0, 0.0, 0.0],
                    top_k: 2,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        assert_eq!(results.len(), 2);
        // "a" is exact match (score ~1.0), "c" is close
        assert_eq!(results[0].id, "a");
        assert!((results[0].score - 1.0).abs() < 1e-5);
        assert_eq!(results[1].id, "c");
    }

    #[tokio::test]
    async fn test_search_dimension_mismatch() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("sdim", 3))
            .await
            .unwrap();

        let result = store
            .search(
                "sdim",
                SearchRequest {
                    vector: vec![1.0, 2.0],
                    top_k: 5,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await;
        assert!(matches!(
            result,
            Err(VecInfraError::DimensionMismatch { .. })
        ));
    }

    #[tokio::test]
    async fn test_search_top_k() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(CollectionConfig {
                name: "topk".to_string(),
                dimensions: 2,
                metric: DistanceMetric::DotProduct,
                description: None,
            })
            .await
            .unwrap();

        let vectors = vec![
            make_vector("x1", vec![1.0, 0.0]),
            make_vector("x2", vec![0.5, 0.5]),
            make_vector("x3", vec![0.0, 1.0]),
        ];
        store.insert_vectors("topk", vectors).await.unwrap();

        let results = store
            .search(
                "topk",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 1,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "x1");
    }

    #[tokio::test]
    async fn test_delete_vectors() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("del", 2))
            .await
            .unwrap();

        let vectors = vec![
            make_vector("d1", vec![1.0, 0.0]),
            make_vector("d2", vec![0.0, 1.0]),
            make_vector("d3", vec![1.0, 1.0]),
        ];
        store.insert_vectors("del", vectors).await.unwrap();

        let deleted = store
            .delete_vectors("del", vec!["d1".to_string(), "d3".to_string()])
            .await
            .unwrap();
        assert_eq!(deleted, 2);

        let col = store.get_collection("del").await.unwrap();
        assert_eq!(col.vector_count, 1);

        let err = store.get_vector("del", "d1").await;
        assert!(matches!(err, Err(VecInfraError::VectorNotFound(_))));
    }

    #[tokio::test]
    async fn test_delete_nonexistent_vectors() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("dne", 2))
            .await
            .unwrap();

        let deleted = store
            .delete_vectors("dne", vec!["nope".to_string()])
            .await
            .unwrap();
        assert_eq!(deleted, 0);
    }

    #[tokio::test]
    async fn test_euclidean_search() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(CollectionConfig {
                name: "euc".to_string(),
                dimensions: 2,
                metric: DistanceMetric::Euclidean,
                description: None,
            })
            .await
            .unwrap();

        let vectors = vec![
            make_vector("near", vec![1.1, 0.1]),
            make_vector("far", vec![10.0, 10.0]),
        ];
        store.insert_vectors("euc", vectors).await.unwrap();

        let results = store
            .search(
                "euc",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 2,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        // "near" should be closer (higher score = less negative distance)
        assert_eq!(results[0].id, "near");
    }

    #[tokio::test]
    async fn test_search_empty_collection() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("empty", 3))
            .await
            .unwrap();

        let results = store
            .search(
                "empty",
                SearchRequest {
                    vector: vec![1.0, 0.0, 0.0],
                    top_k: 5,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_search_top_k_zero_rejected() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("topk0", 2))
            .await
            .unwrap();

        let vectors = vec![make_vector("v1", vec![1.0, 0.0])];
        store.insert_vectors("topk0", vectors).await.unwrap();

        let result = store
            .search(
                "topk0",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 0,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await;

        assert!(matches!(result, Err(VecInfraError::InvalidRequest(_))));

        let too_large = store
            .search(
                "topk0",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 10_001,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await;
        assert!(matches!(too_large, Err(VecInfraError::InvalidRequest(_))));
    }

    #[tokio::test]
    async fn test_store_validates_collection_config() {
        let store = MemoryVectorStore::new();

        assert!(matches!(
            store.create_collection(test_config("", 3)).await,
            Err(VecInfraError::InvalidRequest(_))
        ));
        assert!(matches!(
            store.create_collection(test_config("bad name!", 3)).await,
            Err(VecInfraError::InvalidRequest(_))
        ));
        assert!(matches!(
            store.create_collection(test_config("zero_dim", 0)).await,
            Err(VecInfraError::InvalidRequest(_))
        ));
        assert!(matches!(
            store
                .create_collection(test_config("huge_dim", 65_537))
                .await,
            Err(VecInfraError::InvalidRequest(_))
        ));
    }

    #[tokio::test]
    async fn test_insert_duplicate_ids_deduplicated_count() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("dedup", 2))
            .await
            .unwrap();

        let count = store
            .insert_vectors(
                "dedup",
                vec![
                    make_vector("v1", vec![1.0, 0.0]),
                    make_vector("v1", vec![0.0, 1.0]),
                    make_vector("v2", vec![1.0, 1.0]),
                ],
            )
            .await
            .unwrap();
        assert_eq!(count, 2);

        let col = store.get_collection("dedup").await.unwrap();
        assert_eq!(col.vector_count, 2);
        let v1 = store.get_vector("dedup", "v1").await.unwrap();
        assert_eq!(v1.vector, vec![0.0, 1.0]);
    }

    #[tokio::test]
    async fn test_filter_null_and_non_object_metadata_and_filters() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("flt_edge", 2))
            .await
            .unwrap();

        store
            .insert_vectors(
                "flt_edge",
                vec![
                    VectorRecord {
                        id: "obj".to_string(),
                        vector: vec![1.0, 0.0],
                        metadata: json!({"category": "science"}),
                    },
                    VectorRecord {
                        id: "null_meta".to_string(),
                        vector: vec![0.99, 0.01],
                        metadata: serde_json::Value::Null,
                    },
                    VectorRecord {
                        id: "array_meta".to_string(),
                        vector: vec![0.98, 0.02],
                        metadata: json!(["science"]),
                    },
                    VectorRecord {
                        id: "str_meta".to_string(),
                        vector: vec![0.97, 0.03],
                        metadata: json!("science"),
                    },
                    VectorRecord {
                        id: "num_meta".to_string(),
                        vector: vec![0.96, 0.04],
                        metadata: json!(42),
                    },
                ],
            )
            .await
            .unwrap();

        // Non-empty object filter must NOT match null or non-object metadata
        let res = store
            .search(
                "flt_edge",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 10,
                    filter: Some(json!({"category": "science"})),
                    include_metadata: true,
                },
            )
            .await
            .unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].id, "obj");

        // Empty object filter matches all records, including null/non-object metadata
        let res = store
            .search(
                "flt_edge",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 10,
                    filter: Some(json!({})),
                    include_metadata: true,
                },
            )
            .await
            .unwrap();
        assert_eq!(res.len(), 5);

        // Non-object filters must never match
        for bad_filter in [
            serde_json::Value::Null,
            json!("science"),
            json!(123),
            json!(["category"]),
        ] {
            let res = store
                .search(
                    "flt_edge",
                    SearchRequest {
                        vector: vec![1.0, 0.0],
                        top_k: 10,
                        filter: Some(bad_filter),
                        include_metadata: true,
                    },
                )
                .await
                .unwrap();
            assert!(res.is_empty());
        }
    }

    #[tokio::test]
    async fn test_get_vectors_batch() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("batch_get", 2))
            .await
            .unwrap();
        store
            .insert_vectors(
                "batch_get",
                vec![
                    make_vector("a", vec![1.0, 0.0]),
                    make_vector("b", vec![0.0, 1.0]),
                ],
            )
            .await
            .unwrap();

        let (found, not_found) = store
            .get_vectors(
                "batch_get",
                &["a".to_string(), "missing".to_string(), "b".to_string()],
            )
            .await
            .unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].id, "a");
        assert_eq!(found[1].id, "b");
        assert_eq!(not_found, vec!["missing".to_string()]);

        let err = store.get_vectors("nope", &[]).await;
        assert!(matches!(err, Err(VecInfraError::CollectionNotFound(_))));
    }

    #[tokio::test]
    async fn test_search_top_k_larger_than_collection() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("small", 2))
            .await
            .unwrap();

        let vectors = vec![
            make_vector("a", vec![1.0, 0.0]),
            make_vector("b", vec![0.0, 1.0]),
        ];
        store.insert_vectors("small", vectors).await.unwrap();

        let results = store
            .search(
                "small",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 100,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_insert_nan_vector_rejected() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("nan", 3))
            .await
            .unwrap();

        let bad = vec![make_vector("bad", vec![1.0, f32::NAN, 0.0])];
        let result = store.insert_vectors("nan", bad).await;
        assert!(matches!(result, Err(VecInfraError::InvalidRequest(_))));

        let bad_inf = vec![make_vector("inf", vec![1.0, f32::INFINITY, 0.0])];
        let result = store.insert_vectors("nan", bad_inf).await;
        assert!(matches!(result, Err(VecInfraError::InvalidRequest(_))));
    }

    #[tokio::test]
    async fn test_search_nan_query_rejected() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("nanq", 3))
            .await
            .unwrap();

        let result = store
            .search(
                "nanq",
                SearchRequest {
                    vector: vec![1.0, f32::NAN, 0.0],
                    top_k: 5,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await;
        assert!(matches!(result, Err(VecInfraError::InvalidRequest(_))));
    }

    #[tokio::test]
    async fn test_cosine_zero_vector() {
        // cosine_similarity returns 0.0 for zero vectors (well-defined behavior)
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("zero", 3))
            .await
            .unwrap();

        let vectors = vec![make_vector("zero", vec![0.0, 0.0, 0.0])];
        store.insert_vectors("zero", vectors).await.unwrap();

        let results = store
            .search(
                "zero",
                SearchRequest {
                    vector: vec![1.0, 0.0, 0.0],
                    top_k: 1,
                    filter: None,
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].score, 0.0);
    }

    #[tokio::test]
    async fn test_insert_empty_batch() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("emptybatch", 3))
            .await
            .unwrap();

        let count = store.insert_vectors("emptybatch", vec![]).await.unwrap();
        assert_eq!(count, 0);

        let col = store.get_collection("emptybatch").await.unwrap();
        assert_eq!(col.vector_count, 0);
    }

    #[tokio::test]
    async fn test_upsert_overwrites() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("upsert", 2))
            .await
            .unwrap();

        let vectors = vec![make_vector("v1", vec![1.0, 0.0])];
        store.insert_vectors("upsert", vectors).await.unwrap();

        // Insert again with same ID but different vector
        let vectors2 = vec![make_vector("v1", vec![0.0, 1.0])];
        store.insert_vectors("upsert", vectors2).await.unwrap();

        let v = store.get_vector("upsert", "v1").await.unwrap();
        assert_eq!(v.vector, vec![0.0, 1.0]);

        let col = store.get_collection("upsert").await.unwrap();
        assert_eq!(col.vector_count, 1);
    }

    #[tokio::test]
    async fn test_search_with_filter() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("filtered", 2))
            .await
            .unwrap();

        let vectors = vec![
            VectorRecord {
                id: "a".to_string(),
                vector: vec![1.0, 0.0],
                metadata: json!({"category": "science"}),
            },
            VectorRecord {
                id: "b".to_string(),
                vector: vec![0.9, 0.1],
                metadata: json!({"category": "art"}),
            },
            VectorRecord {
                id: "c".to_string(),
                vector: vec![0.8, 0.2],
                metadata: json!({"category": "science"}),
            },
        ];
        store.insert_vectors("filtered", vectors).await.unwrap();

        let results = store
            .search(
                "filtered",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 10,
                    filter: Some(json!({"category": "science"})),
                    include_metadata: true,
                },
            )
            .await
            .unwrap();

        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.id == "a" || r.id == "c"));
    }

    #[tokio::test]
    async fn test_search_exclude_metadata() {
        let store = MemoryVectorStore::new();
        store
            .create_collection(test_config("nometa", 2))
            .await
            .unwrap();

        let vectors = vec![make_vector("v1", vec![1.0, 0.0])];
        store.insert_vectors("nometa", vectors).await.unwrap();

        let results = store
            .search(
                "nometa",
                SearchRequest {
                    vector: vec![1.0, 0.0],
                    top_k: 1,
                    filter: None,
                    include_metadata: false,
                },
            )
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(results[0].metadata.is_null());
    }
}
