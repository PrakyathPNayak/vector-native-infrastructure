# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- NaN/Infinity validation for vector insert and search operations
- Input validation for all API endpoints (collection names, dimensions, batch sizes)
- Metadata filtering support in search queries
- Pagination for list collections endpoint (`limit` and `offset` query params)
- Collection update endpoint (`PATCH /api/v1/collections/:name`)
- Vector count endpoint (`GET /api/v1/collections/:name/count`)
- Batch get vectors endpoint (`POST /api/v1/collections/:name/vectors/batch`)
- `include_metadata` option in search requests
- Consistent error response format: `{"error": {"code": "...", "message": "..."}}`
- Comprehensive edge case tests (empty collections, zero vectors, NaN, top_k bounds)
- HTTP API integration tests
- CI workflow (GitHub Actions)
- LICENSE, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY documents
- Python and curl usage examples
- Dockerfile and improved docker-compose.yml
- Module-level and public API documentation

### Changed
- Optimized top-k search using partial sort (`select_nth_unstable_by`) instead of full sort
- Precompute and cache vector L2 norms for faster cosine similarity
- Search results exclude metadata when `include_metadata: false`

### Fixed
- Cosine similarity now correctly returns 0.0 for zero vectors (documented behavior)
- Inserting a vector with an existing ID now overwrites (upsert semantics)

## [0.1.0] - 2024-01-01

### Added
- Initial release
- In-memory vector store with cosine, euclidean, and dot product metrics
- REST API for collection and vector management
- CLI client for server interaction
- Extensible `VectorStore` trait
