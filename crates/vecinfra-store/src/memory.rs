use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::RwLock;
use vecinfra_common::{
    Collection, CollectionConfig, DistanceMetric, SearchRequest, SearchResult, VecInfraError,
    VectorRecord,
};

use crate::traits::VectorStore;

struct CollectionState {
    metadata: Collection,
    vectors: HashMap<String, VectorRecord>,
}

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

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }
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

/// Compute a score where higher is better for all metrics.
fn compute_score(metric: DistanceMetric, a: &[f32], b: &[f32]) -> f32 {
    match metric {
        DistanceMetric::Cosine => cosine_similarity(a, b),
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
            if v.vector.len() != dims {
                return Err(VecInfraError::DimensionMismatch {
                    expected: dims,
                    got: v.vector.len(),
                });
            }
        }

        let count = vectors.len();
        for v in vectors {
            cs.vectors.insert(v.id.clone(), v);
        }
        cs.metadata.vector_count = cs.vectors.len();
        cs.metadata.updated_at = chrono::Utc::now();
        Ok(count)
    }

    async fn search(
        &self,
        collection: &str,
        request: SearchRequest,
    ) -> Result<Vec<SearchResult>, VecInfraError> {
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

        let mut scored: Vec<SearchResult> = cs
            .vectors
            .values()
            .map(|vr| {
                let score = compute_score(cs.metadata.metric, &request.vector, &vr.vector);
                SearchResult {
                    id: vr.id.clone(),
                    score,
                    metadata: vr.metadata.clone(),
                }
            })
            .collect();

        // Sort descending by score (higher is better)
        scored.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        scored.truncate(request.top_k);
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
                },
            )
            .await
            .unwrap();

        // "near" should be closer (higher score = less negative distance)
        assert_eq!(results[0].id, "near");
    }
}
