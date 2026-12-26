# VecInfra — Vector-Native Infrastructure

[![CI](https://github.com/PrakyathPNayak/vector-native-infrastructure/actions/workflows/ci.yml/badge.svg)](https://github.com/PrakyathPNayak/vector-native-infrastructure/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

A high-performance vector database infrastructure built in Rust, designed for AI/ML workloads that require efficient similarity search over high-dimensional embeddings.

## Features

- **In-memory vector store** with brute-force similarity search (cosine, euclidean, dot product)
- **REST API** for collection and vector management
- **CLI tool** for interacting with the server
- **Extensible store trait** — swap in custom backends (e.g., disk-based, distributed)
- **Input validation** — NaN/Infinity rejection, dimension checks, name/size limits
- **Metadata filtering** — filter search results by exact key-value matches
- **Optimized search** — partial sort for top-k, precomputed norm caching

## Architecture

```
 ┌─────────────┐       ┌─────────────────┐
 │ vecinfra-cli│──HTTP──▶ vecinfra-server │
 └─────────────┘       │  (Axum routes)  │
                       │  ┌───────────┐  │
                       │  │ Validation│  │
                       │  └─────┬─────┘  │
                       └────────┼────────┘
                                │ VectorStore trait
                       ┌────────▼────────┐
                       │ vecinfra-store   │
                       │ (MemoryStore)    │
                       │ ┌──────────────┐│
                       │ │Norm│Filter│Sort││
                       │ └──────────────┘│
                       └────────┬────────┘
                       ┌────────▼────────┐
                       │ vecinfra-common  │
                       │ (types, errors)  │
                       └─────────────────┘
```

## Quick Start

### Prerequisites

- Rust 1.75+ (`rustup` recommended)

### Build & Run

```bash
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cargo build --workspace
cargo run --bin vecinfra-server
# Server starts on http://localhost:8080
```

### Quick Test with curl

```bash
# Create a collection
curl -X POST http://localhost:8080/api/v1/collections \
  -H "Content-Type: application/json" \
  -d '{"name": "demo", "dimensions": 3, "metric": "cosine"}'

# Insert vectors
curl -X POST http://localhost:8080/api/v1/collections/demo/vectors \
  -H "Content-Type: application/json" \
  -d '{"vectors": [
    {"id": "v1", "vector": [1.0, 0.0, 0.0], "metadata": {"color": "red"}},
    {"id": "v2", "vector": [0.0, 1.0, 0.0], "metadata": {"color": "green"}}
  ]}'

# Search
curl -X POST http://localhost:8080/api/v1/collections/demo/search \
  -H "Content-Type: application/json" \
  -d '{"vector": [0.9, 0.1, 0.0], "top_k": 2}'

# Search with metadata filter
curl -X POST http://localhost:8080/api/v1/collections/demo/search \
  -H "Content-Type: application/json" \
  -d '{"vector": [0.9, 0.1, 0.0], "top_k": 2, "filter": {"color": "red"}}'
```

### Use the CLI

```bash
cargo run --bin vecinfra-cli -- health
cargo run --bin vecinfra-cli -- create-collection \
  --name embeddings --dimensions 384 --metric cosine
cargo run --bin vecinfra-cli -- list-collections
cargo run --bin vecinfra-cli -- search \
  --collection embeddings --vector '[0.1, 0.2, 0.3]' --top-k 5
```

### Run Tests

```bash
cargo test --workspace
```

### Docker

```bash
docker compose up --build
# Server available at http://localhost:8080
```

## API Endpoints

| Method   | Endpoint                                    | Description              |
|----------|---------------------------------------------|--------------------------|
| `GET`    | `/health`                                   | Health check             |
| `POST`   | `/api/v1/collections`                       | Create collection        |
| `GET`    | `/api/v1/collections?limit=N&offset=M`      | List collections (paged) |
| `GET`    | `/api/v1/collections/:name`                 | Get collection info      |
| `PATCH`  | `/api/v1/collections/:name`                 | Update collection        |
| `DELETE` | `/api/v1/collections/:name`                 | Drop collection          |
| `POST`   | `/api/v1/collections/:name/vectors`         | Insert vectors           |
| `POST`   | `/api/v1/collections/:name/search`          | Search vectors           |
| `GET`    | `/api/v1/collections/:name/count`           | Get vector count         |
| `POST`   | `/api/v1/collections/:name/vectors/batch`   | Batch get vectors        |
| `DELETE` | `/api/v1/collections/:name/vectors`         | Delete vectors           |
| `GET`    | `/api/v1/collections/:name/vectors/:id`     | Get single vector        |

See [docs/api-reference.md](docs/api-reference.md) for full details.

## Performance

| Dataset Size | Latency (search, 384d) | Notes |
|-------------|------------------------|-------|
| 1K vectors  | < 1ms                  | Near instant |
| 10K vectors | ~5ms                   | Good for dev/prototyping |
| 100K vectors| ~50ms                  | Practical limit for brute-force |

Optimizations: partial sort for top-k (O(n) average), cached L2 norms for cosine similarity, optional metadata exclusion.

See [docs/performance.md](docs/performance.md) for benchmarking guide.

## Comparison

| Feature | VecInfra | Qdrant | Milvus | Weaviate |
|---------|----------|--------|--------|----------|
| Language | Rust | Rust | Go/C++ | Go |
| Index | Flat (brute-force) | HNSW | IVF/HNSW | HNSW |
| Persistence | In-memory only | Disk + memory | Disk + memory | Disk + memory |
| Scale | Single-node | Distributed | Distributed | Distributed |
| Best for | Prototyping, < 100K vectors | Production | Large-scale | GraphQL integration |

VecInfra is designed for simplicity and extensibility — use it for development and small workloads, and swap in a production database when you need scale.

## Configuration

Server config file: `config/default.toml`

```toml
[server]
host = "0.0.0.0"
port = 8080
data_dir = "./data"
```

Environment variables:
- `VECINFRA_CONFIG` — optional path to a TOML config file (defaults to `config/default.toml` when present)
- `VECINFRA_HOST` — overrides `server.host`
- `VECINFRA_PORT` — overrides `server.port`
- `VECINFRA_DATA_DIR` — overrides `server.data_dir`
- `RUST_LOG` — log level (e.g., `info`, `debug`, `trace`)

## Project Structure

```
vector-native-infrastructure/
├── crates/
│   ├── vecinfra-common/   # Shared types, config, errors
│   ├── vecinfra-store/    # VectorStore trait + in-memory implementation
│   ├── vecinfra-server/   # HTTP server (Axum)
│   └── vecinfra-cli/      # CLI client (clap + reqwest)
├── docs/                  # Documentation
├── examples/              # Usage examples (Python, curl)
├── scripts/               # CI/check scripts
└── config/                # Default configuration
```

## Documentation

- [API Reference](docs/api-reference.md) — Full endpoint documentation
- [Architecture](docs/architecture.md) — Storage engine design
- [Performance](docs/performance.md) — Benchmarking guide
- [Known Issues](docs/known-issues.md) — Current limitations
- [Contributing](CONTRIBUTING.md) — Development setup and PR process
- [Changelog](CHANGELOG.md) — Release history

## Known Limitations

- In-memory only — data is lost on restart
- No authentication or TLS (use a reverse proxy)
- Brute-force search — practical limit ~100K vectors
- Metadata filtering supports exact match only

See [docs/known-issues.md](docs/known-issues.md) for full details.

## License

MIT — see [LICENSE](LICENSE).
