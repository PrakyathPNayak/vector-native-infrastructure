//! The [`VectorStore`] trait defining async CRUD and search operations.

use async_trait::async_trait;
use vecinfra_common::{
    Collection, CollectionConfig, SearchRequest, SearchResult, VecInfraError, VectorRecord,
};

/// Async trait for vector storage backends.
///
/// Implementations must be `Send + Sync` to support concurrent access.
#[async_trait]
pub trait VectorStore: Send + Sync {
    /// Create a new collection.
    async fn create_collection(
        &self,
        config: CollectionConfig,
    ) -> Result<Collection, VecInfraError>;

    /// List all collections.
    async fn list_collections(&self) -> Result<Vec<Collection>, VecInfraError>;

    /// Get a collection by name.
    async fn get_collection(&self, name: &str) -> Result<Collection, VecInfraError>;

    /// Update a collection's description.
    async fn update_collection(
        &self,
        name: &str,
        description: Option<String>,
    ) -> Result<Collection, VecInfraError>;

    /// Drop a collection and all its vectors.
    async fn drop_collection(&self, name: &str) -> Result<(), VecInfraError>;

    /// Insert vectors into a collection (upsert semantics).
    ///
    /// Returns the number of distinct vector IDs inserted or updated in this batch.
    async fn insert_vectors(
        &self,
        collection: &str,
        vectors: Vec<VectorRecord>,
    ) -> Result<usize, VecInfraError>;

    /// Search for similar vectors.
    async fn search(
        &self,
        collection: &str,
        request: SearchRequest,
    ) -> Result<Vec<SearchResult>, VecInfraError>;

    /// Delete vectors by ID.
    async fn delete_vectors(
        &self,
        collection: &str,
        ids: Vec<String>,
    ) -> Result<usize, VecInfraError>;

    /// Get a single vector by ID.
    async fn get_vector(&self, collection: &str, id: &str) -> Result<VectorRecord, VecInfraError>;

    /// Get multiple vectors by ID in a single operation.
    ///
    /// Returns `(found_vectors, not_found_ids)`.
    async fn get_vectors(
        &self,
        collection: &str,
        ids: &[String],
    ) -> Result<(Vec<VectorRecord>, Vec<String>), VecInfraError> {
        let mut found = Vec::new();
        let mut not_found = Vec::new();
        if ids.is_empty() {
            self.get_collection(collection).await?;
            return Ok((found, not_found));
        }
        for id in ids {
            match self.get_vector(collection, id).await {
                Ok(v) => found.push(v),
                Err(VecInfraError::VectorNotFound(_)) => not_found.push(id.clone()),
                Err(e) => return Err(e),
            }
        }
        Ok((found, not_found))
    }
}
