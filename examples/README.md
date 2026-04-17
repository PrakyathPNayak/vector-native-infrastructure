# Examples

Usage examples for VecInfra.

## Prerequisites

Start the server:

```bash
cargo run --bin vecinfra-server
```

## Examples

| File | Description |
|------|-------------|
| [basic_usage.py](basic_usage.py) | Create a collection, insert vectors, and search using Python |
| [semantic_search.py](semantic_search.py) | Real semantic search with sentence-transformers |
| [curl_quickstart.sh](curl_quickstart.sh) | All API operations via curl |

## Running

```bash
# Python examples
pip install requests
python examples/basic_usage.py

# Semantic search (requires sentence-transformers)
pip install requests sentence-transformers
python examples/semantic_search.py

# Curl examples (requires jq for pretty output)
bash examples/curl_quickstart.sh
```
