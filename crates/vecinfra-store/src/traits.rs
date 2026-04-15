use async_trait::async_trait;
use vecinfra_common::{
    Collection, CollectionConfig, SearchRequest, SearchResult, VecInfraError, VectorRecord,
};

#[async_trait]
pub trait VectorStore: Send + Sync {
    async fn create_collection(
        &self,
        config: CollectionConfig,
    ) -> Result<Collection, VecInfraError>;

    async fn list_collections(&self) -> Result<Vec<Collection>, VecInfraError>;

    async fn get_collection(&self, name: &str) -> Result<Collection, VecInfraError>;

    async fn drop_collection(&self, name: &str) -> Result<(), VecInfraError>;

    async fn insert_vectors(
        &self,
        collection: &str,
        vectors: Vec<VectorRecord>,
    ) -> Result<usize, VecInfraError>;

    async fn search(
        &self,
        collection: &str,
        request: SearchRequest,
    ) -> Result<Vec<SearchResult>, VecInfraError>;

    async fn delete_vectors(
        &self,
        collection: &str,
        ids: Vec<String>,
    ) -> Result<usize, VecInfraError>;

    async fn get_vector(&self, collection: &str, id: &str) -> Result<VectorRecord, VecInfraError>;
}
