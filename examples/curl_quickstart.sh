#!/usr/bin/env bash
# Quick-start curl examples for VecInfra.
# Requires: curl, jq (optional, for pretty-printing)
set -euo pipefail

BASE="http://localhost:8080/api/v1"

echo "=== Health Check ==="
curl -s "$BASE/../health" | jq .

echo ""
echo "=== Create Collection ==="
curl -s -X POST "$BASE/collections" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "demo",
    "dimensions": 3,
    "metric": "cosine",
    "description": "Quick-start demo"
  }' | jq .

echo ""
echo "=== Insert Vectors ==="
curl -s -X POST "$BASE/collections/demo/vectors" \
  -H "Content-Type: application/json" \
  -d '{
    "vectors": [
      {"id": "v1", "vector": [1.0, 0.0, 0.0], "metadata": {"color": "red"}},
      {"id": "v2", "vector": [0.0, 1.0, 0.0], "metadata": {"color": "green"}},
      {"id": "v3", "vector": [0.0, 0.0, 1.0], "metadata": {"color": "blue"}},
      {"id": "v4", "vector": [0.7, 0.7, 0.0], "metadata": {"color": "yellow"}}
    ]
  }' | jq .

echo ""
echo "=== Search (closest to red) ==="
curl -s -X POST "$BASE/collections/demo/search" \
  -H "Content-Type: application/json" \
  -d '{
    "vector": [0.9, 0.1, 0.0],
    "top_k": 3
  }' | jq .

echo ""
echo "=== Search with Filter ==="
curl -s -X POST "$BASE/collections/demo/search" \
  -H "Content-Type: application/json" \
  -d '{
    "vector": [0.9, 0.1, 0.0],
    "top_k": 3,
    "filter": {"color": "green"}
  }' | jq .

echo ""
echo "=== Get Vector Count ==="
curl -s "$BASE/collections/demo/count" | jq .

echo ""
echo "=== Batch Get Vectors ==="
curl -s -X POST "$BASE/collections/demo/vectors/batch" \
  -H "Content-Type: application/json" \
  -d '{"ids": ["v1", "v3", "missing"]}' | jq .

echo ""
echo "=== List Collections ==="
curl -s "$BASE/collections?limit=10&offset=0" | jq .

echo ""
echo "=== Update Collection ==="
curl -s -X PATCH "$BASE/collections/demo" \
  -H "Content-Type: application/json" \
  -d '{"description": "Updated description"}' | jq .

echo ""
echo "=== Delete Collection ==="
curl -s -X DELETE "$BASE/collections/demo" | jq .

echo ""
echo "Done!"
