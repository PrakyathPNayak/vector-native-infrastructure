#!/usr/bin/env python3
"""Semantic search example using sentence-transformers for real embeddings.

Prerequisites:
    pip install requests sentence-transformers
"""

import json

import requests

BASE = "http://localhost:8080/api/v1"


def main():
    try:
        from sentence_transformers import SentenceTransformer
    except ImportError:
        print("Install sentence-transformers: pip install sentence-transformers")
        return

    model = SentenceTransformer("all-MiniLM-L6-v2")  # 384-dimensional embeddings
    dims = model.get_sentence_embedding_dimension()

    # Create collection
    resp = requests.post(
        f"{BASE}/collections",
        json={
            "name": "semantic",
            "dimensions": dims,
            "metric": "cosine",
            "description": "Semantic search with sentence-transformers",
        },
    )
    print("Collection:", resp.status_code)

    # Documents to index
    documents = [
        "The quick brown fox jumps over the lazy dog",
        "Machine learning is a subset of artificial intelligence",
        "Python is a popular programming language",
        "Vector databases enable similarity search over embeddings",
        "Rust is a systems programming language focused on safety",
    ]

    # Generate embeddings and insert
    embeddings = model.encode(documents)
    vectors = [
        {"id": f"doc-{i}", "vector": emb.tolist(), "metadata": {"text": doc}}
        for i, (doc, emb) in enumerate(zip(documents, embeddings))
    ]
    resp = requests.post(
        f"{BASE}/collections/semantic/vectors", json={"vectors": vectors}
    )
    print(f"Inserted {resp.json().get('inserted', 0)} vectors")

    # Search
    query = "programming languages"
    query_embedding = model.encode(query).tolist()
    resp = requests.post(
        f"{BASE}/collections/semantic/search",
        json={"vector": query_embedding, "top_k": 3},
    )
    results = resp.json()

    print(f"\nQuery: '{query}'")
    print("Results:")
    for r in results:
        print(f"  [{r['score']:.4f}] {r['metadata']['text']}")

    # Cleanup
    requests.delete(f"{BASE}/collections/semantic")


if __name__ == "__main__":
    main()
