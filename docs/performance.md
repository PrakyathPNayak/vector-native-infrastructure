# Performance Guide

## Current Implementation

VecInfra uses a brute-force approach for similarity search:

- **Indexing**: None (flat scan). Every search compares against all stored vectors.
- **Time complexity**: O(n × d) per search, where n = number of vectors, d = dimensions.
- **Top-k selection**: Uses `select_nth_unstable_by` (introselect) for O(n) average partitioning, followed by sorting only the top-k results.
- **Norm caching**: L2 norms are precomputed on insert and cached, saving ~50% of cosine similarity computation per query.

## When to Use VecInfra

VecInfra is suited for:

- **Small to medium datasets** (< 100K vectors)
- **Prototyping and development** where simplicity matters more than scale
- **Embedding exploration** where exact results are preferred over approximate

## Benchmarking

Run a simple benchmark:

```bash
# Start the server
cargo run --release --bin vecinfra-server &

# Create a collection and insert vectors
python3 -c "
import requests, time, random

BASE = 'http://localhost:8080/api/v1'
DIMS = 384
N = 10000

requests.post(f'{BASE}/collections', json={
    'name': 'bench', 'dimensions': DIMS, 'metric': 'cosine'
})

# Batch insert
batch_size = 1000
for i in range(0, N, batch_size):
    vectors = [
        {'id': f'v{j}', 'vector': [random.random() for _ in range(DIMS)], 'metadata': {}}
        for j in range(i, min(i + batch_size, N))
    ]
    requests.post(f'{BASE}/collections/bench/vectors', json={'vectors': vectors})

# Search benchmark
query = [random.random() for _ in range(DIMS)]
times = []
for _ in range(100):
    start = time.time()
    requests.post(f'{BASE}/collections/bench/search', json={'vector': query, 'top_k': 10})
    times.append(time.time() - start)

avg_ms = sum(times) / len(times) * 1000
p99_ms = sorted(times)[98] * 1000
print(f'Avg: {avg_ms:.1f}ms, P99: {p99_ms:.1f}ms ({N} vectors, {DIMS}d)')
"
```

## Scaling Considerations

For larger workloads, consider:

| Dataset Size | Recommendation |
|-------------|----------------|
| < 10K vectors | VecInfra works well as-is |
| 10K–100K vectors | Use `include_metadata: false` to reduce clone overhead |
| 100K–1M vectors | Consider adding HNSW index support |
| > 1M vectors | Use a dedicated vector database (Qdrant, Milvus, Weaviate) |

## Future Optimizations

- SIMD-accelerated distance computations
- HNSW approximate nearest neighbor index
- Disk-backed storage for datasets larger than memory
- Quantization (product quantization, scalar quantization)
