# Known Issues

## Current Limitations

### In-Memory Only
All data is stored in memory. Data is lost when the server restarts. There is no persistence layer yet.

### No Authentication
The API has no authentication or authorization. Do not expose it to untrusted networks.

### No Encryption
Data in transit is not encrypted (no TLS). Use a reverse proxy (e.g., nginx, Caddy) for HTTPS.

### Brute-Force Search
Search is O(n) — every vector is compared on every query. This limits practical use to datasets under ~100K vectors.

### Single-Node Only
There is no replication or distributed mode. The server runs on a single machine.

### No Transactions
Operations are individually atomic (via `RwLock`), but there are no multi-operation transactions.

### Limited Filtering
Metadata filtering supports only exact key-value match. No range queries, nested object matching, or logical operators (AND/OR).

## Planned Improvements

- [ ] Disk-backed storage engine
- [ ] HNSW approximate nearest neighbor index
- [ ] Authentication / API keys
- [ ] TLS support
- [ ] Distributed mode with sharding
- [ ] Advanced metadata filtering (range, nested, boolean operators)
- [ ] Bulk import/export
