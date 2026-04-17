# API Reference

Base URL: `http://localhost:8080`

## Error Format

All error responses use a consistent envelope:

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "collection not found: test"
  }
}
```

Error codes: `NOT_FOUND`, `CONFLICT`, `VALIDATION_ERROR`, `DIMENSION_MISMATCH`, `INVALID_REQUEST`, `INTERNAL_ERROR`.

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

**Validation:**
- `name`: 1–128 characters, alphanumeric + hyphens + underscores only
- `dimensions`: 1–65536
- `description`: optional, max 1024 characters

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
- `422 Unprocessable Entity` — Validation error

---

### `GET /api/v1/collections`

List all collections with pagination.

**Query Parameters:**
- `limit` (default: 100) — Maximum number of results
- `offset` (default: 0) — Number of results to skip

**Response (200):**
```json
{
  "collections": [
    {
      "id": "...",
      "name": "my_vectors",
      "dimensions": 384,
      "metric": "cosine",
      "vector_count": 1000,
      "created_at": "...",
      "updated_at": "..."
    }
  ],
  "total": 1,
  "limit": 100,
  "offset": 0
}
```

---

### `GET /api/v1/collections/:name`

Get details of a specific collection.

**Response (200):** Same as collection object above.

**Errors:**
- `404 Not Found` — Collection does not exist

---

### `PATCH /api/v1/collections/:name`

Update a collection's description.

**Request Body:**
```json
{
  "description": "Updated description"
}
```

**Response (200):** Updated collection object.

**Errors:**
- `404 Not Found` — Collection does not exist
- `422 Unprocessable Entity` — Description too long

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

Insert vectors into a collection. Inserting a vector with an existing ID overwrites it (upsert).

**Validation:**
- `vectors`: non-empty, max 10000 per batch
- Each vector `id`: 1–256 characters
- Each `vector`: must match collection dimensions; no NaN or Infinity values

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
- `400 Bad Request` — Dimension mismatch or NaN/Infinity values
- `422 Unprocessable Entity` — Validation error

---

### `POST /api/v1/collections/:name/search`

Search for similar vectors.

**Validation:**
- `top_k`: 1–10000
- `vector`: must match collection dimensions; no NaN or Infinity values

**Request Body:**
```json
{
  "vector": [0.1, 0.2, 0.3],
  "top_k": 5,
  "filter": {"label": "example"},
  "include_metadata": true
}
```

- `filter` (optional): exact key-value match on metadata
- `include_metadata` (optional, default: true): set to false to omit metadata from results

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
- `400 Bad Request` — Dimension mismatch or NaN/Infinity values
- `422 Unprocessable Entity` — Validation error

---

### `GET /api/v1/collections/:name/count`

Get the vector count for a collection.

**Response (200):**
```json
{
  "count": 1000
}
```

**Errors:**
- `404 Not Found` — Collection does not exist

---

### `POST /api/v1/collections/:name/vectors/batch`

Get multiple vectors by ID.

**Request Body:**
```json
{
  "ids": ["vec-001", "vec-002", "missing"]
}
```

**Response (200):**
```json
{
  "vectors": [
    {"id": "vec-001", "vector": [0.1, 0.2, 0.3], "metadata": {"label": "example"}},
    {"id": "vec-002", "vector": [0.4, 0.5, 0.6], "metadata": {"label": "another"}}
  ],
  "not_found": ["missing"]
}
```

**Errors:**
- `404 Not Found` — Collection does not exist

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
