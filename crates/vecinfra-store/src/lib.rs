//! Vector storage backend implementations for VecInfra.
//!
//! This crate defines the [`VectorStore`] trait and provides an in-memory
//! implementation ([`MemoryVectorStore`]).

pub mod memory;
pub mod traits;

pub use memory::MemoryVectorStore;
pub use traits::VectorStore;
