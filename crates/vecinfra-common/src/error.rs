//! Error types for VecInfra operations.

/// Errors that can occur during VecInfra operations.
#[derive(Debug, thiserror::Error)]
pub enum VecInfraError {
    /// The requested collection was not found.
    #[error("collection not found: {0}")]
    CollectionNotFound(String),

    /// A collection with the given name already exists.
    #[error("collection already exists: {0}")]
    CollectionExists(String),

    /// Vector dimensions do not match the collection's configured dimensions.
    #[error("dimension mismatch: expected {expected}, got {got}")]
    DimensionMismatch { expected: usize, got: usize },

    /// The requested vector was not found.
    #[error("vector not found: {0}")]
    VectorNotFound(String),

    /// The request contains invalid data (e.g., NaN values).
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    /// An internal error occurred.
    #[error("internal error: {0}")]
    Internal(String),
}
