# VecInfra — Vector-Native Infrastructure

A high-performance vector database infrastructure built in Rust, designed for AI/ML workloads that require efficient similarity search over high-dimensional embeddings.

## Features

- **In-memory vector store** with brute-force similarity search (cosine, euclidean, dot product)
- **REST API** for collection and vector management
- **CLI tool** for interacting with the server
- **Extensible store trait** — swap in custom backends (e.g., disk-based, distributed)

## Quick Start

### Prerequisites

- Rust 1.75+ (`rustup` recommended)

### Build

```bash
source $HOME/.cargo/env
cargo build --workspace
```

### Run the server

```bash
cargo run --bin vecinfra-server
# Server starts on http://localhost:8080
```

### Use the CLI

```bash
# Check server health
cargo run --bin vecinfra-cli -- health

# Create a collection
cargo run --bin vecinfra-cli -- create-collection \
  --name embeddings --dimensions 384 --metric cosine

# List collections
cargo run --bin vecinfra-cli -- list-collections

# Insert vectors (from a JSON file)
cargo run --bin vecinfra-cli -- insert \
  --collection embeddings --file vectors.json

# Search
cargo run --bin vecinfra-cli -- search \
  --collection embeddings --vector '[0.1, 0.2, 0.3]' --top-k 5
```

### Run tests

```bash
cargo test --workspace
```

## API Summary

| Method   | Endpoint                                    | Description         |
|----------|---------------------------------------------|---------------------|
| `GET`    | `/health`                                   | Health check        |
| `POST`   | `/api/v1/collections`                       | Create collection   |
| `GET`    | `/api/v1/collections`                       | List collections    |
| `GET`    | `/api/v1/collections/:name`                 | Get collection info |
| `DELETE` | `/api/v1/collections/:name`                 | Drop collection     |
| `POST`   | `/api/v1/collections/:name/vectors`         | Insert vectors      |
| `POST`   | `/api/v1/collections/:name/search`          | Search vectors      |
| `DELETE` | `/api/v1/collections/:name/vectors`         | Delete vectors      |
| `GET`    | `/api/v1/collections/:name/vectors/:id`     | Get single vector   |

See [docs/api-reference.md](docs/api-reference.md) for full details.

## Architecture

See [docs/architecture.md](docs/architecture.md) for component design and data flow.

## Project Structure

```
vector-native-infrastructure/
├── crates/
│   ├── vecinfra-common/   # Shared types, config, errors
│   ├── vecinfra-store/    # VectorStore trait + in-memory implementation
│   ├── vecinfra-server/   # HTTP server (Axum)
│   └── vecinfra-cli/      # CLI client (clap + reqwest)
├── docs/                  # Documentation
├── scripts/               # CI/check scripts
└── config/                # Default configuration
```

## License

MIT
