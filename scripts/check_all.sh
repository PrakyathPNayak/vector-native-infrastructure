#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
. "$HOME/.cargo/env"

echo "=== Formatting ==="
cargo fmt --all -- --check

echo "=== Clippy ==="
cargo clippy --workspace -- -D warnings

echo "=== Tests ==="
cargo test --workspace

echo "All checks passed!"
