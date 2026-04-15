# API Reference

Base URL: `http://localhost:8080`

## Health

### `GET /health`

Returns server health status.

**Response:**
```json
{
  "status": "ok",
  "version": "0.1.0"
}
```

---

## Collections

### `POST /api/v1/collections`

Create a new vector collection.

**Request Body:**
```json
{
  "name": "my_vectors",
  "dimensions": 384,
  "metric": "cosine",
  "description": "Sentence embeddings"
}
```

**Response (201):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "name": "my_vectors",
  "dimensions": 384,
  "metric": "cosine",
  "description": "Sentence embeddings",
  "vector_count": 0,
  "created_at": "2024-01-01T00:00:00Z",
  "updated_at": "2024-01-01T00:00:00Z"
}
```

**Errors:**
- `409 Conflict` — Collection already exists

---

### `GET /api/v1/collections`

List all collections.

**Response (200):**
```json
[
  {
    "id": "...",
    "name": "my_vectors",
    "dimensions": 384,
    "metric": "cosine",
    "vector_count": 1000,
    "created_at": "...",
    "updated_at": "..."
  }
]
```

---

### `GET /api/v1/collections/:name`

Get details of a specific collection.

**Response (200):** Same as collection object above.

**Errors:**
- `404 Not Found` — Collection does not exist

---

### `DELETE /api/v1/collections/:name`

Drop a collection and all its vectors.

**Response (200):**
```json
{
  "message": "collection 'my_vectors' dropped"
}
```

**Errors:**
- `404 Not Found` — Collection does not exist

---

## Vectors

### `POST /api/v1/collections/:name/vectors`

Insert vectors into a collection.

**Request Body:**
```json
{
  "vectors": [
    {
      "id": "vec-001",
      "vector": [0.1, 0.2, 0.3],
      "metadata": {"label": "example"}
    },
    {
      "id": "vec-002",
      "vector": [0.4, 0.5, 0.6],
      "metadata": {"label": "another"}
    }
  ]
}
```

**Response (200):**
```json
{
  "inserted": 2
}
```

**Errors:**
- `404 Not Found` — Collection does not exist
- `400 Bad Request` — Dimension mismatch

---

### `POST /api/v1/collections/:name/search`

Search for similar vectors.

**Request Body:**
```json
{
  "vector": [0.1, 0.2, 0.3],
  "top_k": 5
}
```

**Response (200):**
```json
[
  {
    "id": "vec-001",
    "score": 0.9998,
    "metadata": {"label": "example"}
  },
  {
    "id": "vec-002",
    "score": 0.8765,
    "metadata": {"label": "another"}
  }
]
```

**Errors:**
- `404 Not Found` — Collection does not exist
- `400 Bad Request` — Dimension mismatch

---

### `DELETE /api/v1/collections/:name/vectors`

Delete vectors by ID.

**Request Body:**
```json
{
  "ids": ["vec-001", "vec-002"]
}
```

**Response (200):**
```json
{
  "deleted": 2
}
```

**Errors:**
- `404 Not Found` — Collection does not exist

---

### `GET /api/v1/collections/:name/vectors/:id`

Get a single vector by ID.

**Response (200):**
```json
{
  "id": "vec-001",
  "vector": [0.1, 0.2, 0.3],
  "metadata": {"label": "example"}
}
```

**Errors:**
- `404 Not Found` — Collection or vector does not exist
