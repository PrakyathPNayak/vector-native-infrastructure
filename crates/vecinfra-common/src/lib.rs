//! Shared types and error definitions for VecInfra.
//!
//! This crate contains the core data models, error types, and configuration
//! structs used across all VecInfra crates.

pub mod config;
pub mod error;
pub mod models;

pub use config::ServerConfig;
pub use error::VecInfraError;
pub use models::*;
