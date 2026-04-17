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
│   ┌─────────────┐ ┌──────────────┐ ┌──────────────────┐     │
│   │ Validation  │ │  Pagination  │ │  Error Envelope   │     │
│   └─────────────┘ └──────────────┘ └──────────────────┘     │
└──────────────────────┬───────────────────────────────────────┘
                       │ VectorStore trait
┌──────────────────────▼───────────────────────────────────────┐
│                     vecinfra-store                            │
│         (VectorStore trait + MemoryVectorStore)               │
│   ┌──────────────┐ ┌───────────────┐ ┌───────────────┐      │
│   │ Norm Cache   │ │ Partial Sort  │ │ Filter Engine │      │
│   └──────────────┘ └───────────────┘ └───────────────┘      │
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

- **traits.rs** — `VectorStore` async trait defining CRUD + search + update operations
- **memory.rs** — In-memory implementation using `Arc<RwLock<HashMap<...>>>`
  - **Norm caching**: L2 norms are precomputed on insert and stored alongside vectors
  - **Partial sort**: Top-k uses `select_nth_unstable_by` for O(n) average selection
  - **Metadata filtering**: Simple exact-match filter applied before scoring
  - **NaN/Infinity validation**: Vectors are validated on insert and search

The `VectorStore` trait allows alternative backends (e.g., disk-backed, distributed) to be swapped in without changing the server or CLI.

### vecinfra-server

HTTP data plane server built on Axum:

- **state.rs** — `AppState` holding `Arc<dyn VectorStore>`
- **routes/** — Handler modules for health, collections, and vectors
- **main.rs** — Server bootstrap, route wiring, middleware (CORS, tracing)

Input validation is performed at the route layer before delegating to the store.

### vecinfra-cli

Command-line client using clap and reqwest:

- Subcommands for collection management, vector operations, and health checks
- Communicates with the server over HTTP/JSON

## Data Flow

### Insert Vectors

```
CLI → POST /api/v1/collections/{name}/vectors
    → Route validation (batch size, IDs)
    → VectorStore::insert_vectors()
    → Dimension check + NaN/Infinity validation
    → Compute and cache L2 norms
    → HashMap insert (upsert semantics)
    → Return inserted count
```

### Search

```
CLI → POST /api/v1/collections/{name}/search
    → Route validation (top_k range)
    → VectorStore::search()
    → Dimension check + NaN/Infinity validation
    → Apply metadata filter (if provided)
    → Compute scores using cached norms
    → Partial sort: select_nth_unstable_by for top-k
    → Sort top-k results
    → Return SearchResult[] (with or without metadata)
```

## Distance Functions

| Metric       | Formula                          | Score Meaning        |
|--------------|----------------------------------|----------------------|
| Cosine       | dot(a,b) / (‖a‖ × ‖b‖)        | 1.0 = identical      |
| Euclidean    | -√Σ(aᵢ - bᵢ)²                  | 0.0 = identical      |
| Dot Product  | Σ(aᵢ × bᵢ)                      | Higher = more similar |

All metrics are normalized so that higher scores always indicate greater similarity.

### Zero Vector Behavior

Cosine similarity returns 0.0 when either vector is zero. This is well-defined behavior — a zero vector has no direction and is equally "dissimilar" to all other vectors.
