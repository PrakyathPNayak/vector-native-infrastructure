//! Core data models for VecInfra.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::VecInfraError;

/// Maximum length for collection names.
pub const MAX_COLLECTION_NAME_LEN: usize = 128;
/// Maximum allowed vector dimensionality.
pub const MAX_DIMENSIONS: usize = 65_536;
/// Maximum length for collection descriptions.
pub const MAX_DESCRIPTION_LEN: usize = 1024;
/// Maximum length for vector identifiers.
pub const MAX_VECTOR_ID_LEN: usize = 256;
/// Maximum number of items allowed in batch insert, get, or delete requests.
pub const MAX_BATCH_SIZE: usize = 10_000;
/// Maximum allowed `top_k` value for search requests.
pub const MAX_TOP_K: usize = 10_000;

/// Validate a collection name (1–128 chars, alphanumeric + hyphens + underscores).
pub fn validate_collection_name(name: &str) -> Result<(), VecInfraError> {
    if name.is_empty() || name.len() > MAX_COLLECTION_NAME_LEN {
        return Err(VecInfraError::InvalidRequest(format!(
            "collection name must be 1-{MAX_COLLECTION_NAME_LEN} characters"
        )));
    }
    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    {
        return Err(VecInfraError::InvalidRequest(
            "collection name must contain only alphanumeric characters, hyphens, and underscores"
                .into(),
        ));
    }
    Ok(())
}

/// Validate vector dimensions (1–65536).
pub fn validate_dimensions(dimensions: usize) -> Result<(), VecInfraError> {
    if dimensions == 0 || dimensions > MAX_DIMENSIONS {
        return Err(VecInfraError::InvalidRequest(format!(
            "dimensions must be between 1 and {MAX_DIMENSIONS}"
        )));
    }
    Ok(())
}

/// Validate an optional collection description (max 1024 chars).
pub fn validate_description(description: Option<&str>) -> Result<(), VecInfraError> {
    if let Some(desc) = description {
        if desc.len() > MAX_DESCRIPTION_LEN {
            return Err(VecInfraError::InvalidRequest(format!(
                "description must be at most {MAX_DESCRIPTION_LEN} characters"
            )));
        }
    }
    Ok(())
}

/// Validate a [`CollectionConfig`] (name, dimensions, and description).
pub fn validate_collection_config(config: &CollectionConfig) -> Result<(), VecInfraError> {
    validate_collection_name(&config.name)?;
    validate_dimensions(config.dimensions)?;
    validate_description(config.description.as_deref())?;
    Ok(())
}

/// Validate a vector ID (1–256 chars).
pub fn validate_vector_id(id: &str) -> Result<(), VecInfraError> {
    if id.is_empty() || id.len() > MAX_VECTOR_ID_LEN {
        return Err(VecInfraError::InvalidRequest(format!(
            "vector id must be 1-{MAX_VECTOR_ID_LEN} characters, got {} chars",
            id.len()
        )));
    }
    Ok(())
}

/// Validate `top_k` for search requests (1–10000).
pub fn validate_top_k(top_k: usize) -> Result<(), VecInfraError> {
    if !(1..=MAX_TOP_K).contains(&top_k) {
        return Err(VecInfraError::InvalidRequest(format!(
            "top_k must be between 1 and {MAX_TOP_K}"
        )));
    }
    Ok(())
}

/// Distance metric used for similarity search.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DistanceMetric {
    /// Cosine similarity: dot(a,b) / (‖a‖ × ‖b‖). Range: [-1, 1].
    Cosine,
    /// Euclidean distance (negated so higher = more similar).
    Euclidean,
    /// Dot product: Σ(aᵢ × bᵢ). Higher = more similar.
    DotProduct,
}

/// Configuration for creating a new collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionConfig {
    /// Collection name (1–128 chars, alphanumeric + hyphens + underscores).
    pub name: String,
    /// Number of dimensions for each vector (1–65536).
    pub dimensions: usize,
    /// Distance metric for similarity search.
    pub metric: DistanceMetric,
    /// Optional human-readable description (max 1024 chars).
    pub description: Option<String>,
}

/// A vector collection with metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Collection {
    /// Unique collection identifier.
    pub id: Uuid,
    /// Collection name.
    pub name: String,
    /// Number of dimensions per vector.
    pub dimensions: usize,
    /// Distance metric used for search.
    pub metric: DistanceMetric,
    /// Optional description.
    pub description: Option<String>,
    /// Number of vectors stored in the collection.
    pub vector_count: usize,
    /// Timestamp when the collection was created.
    pub created_at: DateTime<Utc>,
    /// Timestamp of the last modification.
    pub updated_at: DateTime<Utc>,
}

/// A stored vector with its ID, embedding, and metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorRecord {
    /// Unique vector identifier within the collection.
    pub id: String,
    /// The embedding vector.
    pub vector: Vec<f32>,
    /// Arbitrary JSON metadata associated with the vector.
    pub metadata: serde_json::Value,
}

/// A search request against a collection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    /// The query vector to search for.
    pub vector: Vec<f32>,
    /// Maximum number of results to return (1–10000).
    pub top_k: usize,
    /// Optional metadata filter (exact key-value match).
    pub filter: Option<serde_json::Value>,
    /// Whether to include metadata in results (default: true).
    #[serde(default = "default_true")]
    pub include_metadata: bool,
}

fn default_true() -> bool {
    true
}

/// A single search result with score and optional metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// The ID of the matched vector.
    pub id: String,
    /// Similarity score (higher = more similar for all metrics).
    pub score: f32,
    /// Metadata from the matched vector (null if `include_metadata` was false).
    pub metadata: serde_json::Value,
}
