//! Core data models for VecInfra.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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
