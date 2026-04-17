#!/usr/bin/env python3
"""Basic VecInfra usage: create collection, insert vectors, search."""

import json

import requests

BASE = "http://localhost:8080/api/v1"


def main():
    # Create collection
    resp = requests.post(
        f"{BASE}/collections",
        json={
            "name": "documents",
            "dimensions": 384,
            "metric": "cosine",
            "description": "Document embeddings",
        },
    )
    print("Created:", resp.json())

    # Insert vectors
    vectors = [
        {"id": "doc1", "vector": [0.1] * 384, "metadata": {"title": "Hello World"}},
        {
            "id": "doc2",
            "vector": [0.2] * 384,
            "metadata": {"title": "Goodbye World"},
        },
    ]
    resp = requests.post(
        f"{BASE}/collections/documents/vectors", json={"vectors": vectors}
    )
    print("Inserted:", resp.json())

    # Search
    resp = requests.post(
        f"{BASE}/collections/documents/search",
        json={"vector": [0.15] * 384, "top_k": 2},
    )
    print("Search results:", json.dumps(resp.json(), indent=2))

    # Get vector count
    resp = requests.get(f"{BASE}/collections/documents/count")
    print("Count:", resp.json())

    # Get single vector
    resp = requests.get(f"{BASE}/collections/documents/vectors/doc1")
    print("Vector doc1:", resp.json()["id"])

    # Cleanup
    resp = requests.delete(f"{BASE}/collections/documents")
    print("Deleted:", resp.json())


if __name__ == "__main__":
    main()
