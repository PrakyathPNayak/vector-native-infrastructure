# Architecture

## Overview

VecInfra is a modular vector database built as a Rust workspace with four crates:

```
┌──────────────────────────────────────────────────────────────┐
│                       vecinfra-cli                           │
│                  (CLI client, reqwest)                        │
└──────────────────────┬───────────────────────────────────────┘
                       │ HTTP
┌──────────────────────▼───────────────────────────────────────┐
│                     vecinfra-server                           │
│              (Axum HTTP server, routes)                       │
└──────────────────────┬───────────────────────────────────────┘
                       │ VectorStore trait
┌──────────────────────▼───────────────────────────────────────┐
│                     vecinfra-store                            │
│         (VectorStore trait + MemoryVectorStore)               │
└──────────────────────┬───────────────────────────────────────┘
                       │
┌──────────────────────▼───────────────────────────────────────┐
│                    vecinfra-common                            │
│            (models, errors, config types)                     │
└──────────────────────────────────────────────────────────────┘
```

## Crate Responsibilities

### vecinfra-common

Shared types used across all crates:

- **models.rs** — `Collection`, `VectorRecord`, `SearchRequest`, `SearchResult`, `DistanceMetric`
- **error.rs** — `VecInfraError` enum with `thiserror` derive
- **config.rs** — `ServerConfig` for host/port/data_dir

### vecinfra-store

Storage abstraction layer:

- **traits.rs** — `VectorStore` async trait defining CRUD + search operations
- **memory.rs** — In-memory implementation using `Arc<RwLock<HashMap<...>>>`

The `VectorStore` trait allows alternative backends (e.g., disk-backed, distributed) to be swapped in without changing the server or CLI.

### vecinfra-server

HTTP data plane server built on Axum:

- **state.rs** — `AppState` holding `Arc<dyn VectorStore>`
- **routes/** — Handler modules for health, collections, and vectors
- **main.rs** — Server bootstrap, route wiring, middleware (CORS, tracing)

### vecinfra-cli

Command-line client using clap and reqwest:

- Subcommands for collection management, vector operations, and health checks
- Communicates with the server over HTTP/JSON

## Data Flow

### Insert Vectors

```
CLI → POST /api/v1/collections/{name}/vectors
    → Axum handler (routes/vectors.rs)
    → VectorStore::insert_vectors()
    → MemoryVectorStore writes to HashMap
    → Returns inserted count
```

### Search

```
CLI → POST /api/v1/collections/{name}/search
    → Axum handler (routes/vectors.rs)
    → VectorStore::search()
    → MemoryVectorStore brute-force scan:
        1. Compute distance (cosine/euclidean/dot) for each stored vector
        2. Sort by score descending
        3. Return top-k results
    → Returns SearchResult[]
```

## Distance Functions

| Metric       | Formula                          | Score Meaning        |
|--------------|----------------------------------|----------------------|
| Cosine       | dot(a,b) / (‖a‖ × ‖b‖)        | 1.0 = identical      |
| Euclidean    | -√Σ(aᵢ - bᵢ)²                  | 0.0 = identical      |
| Dot Product  | Σ(aᵢ × bᵢ)                      | Higher = more similar |

All metrics are normalized so that higher scores always indicate greater similarity.
