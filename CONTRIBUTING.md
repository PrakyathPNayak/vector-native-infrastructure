# Contributing to VecInfra

Thank you for your interest in contributing! This guide will help you get started.

## Development Setup

### Prerequisites

- **Rust 1.75+** — install via [rustup](https://rustup.rs/)
- **Git** — for version control

### Building

```bash
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cargo build --workspace
```

### Running Tests

```bash
cargo test --workspace
```

### Running All Checks

```bash
./scripts/check_all.sh
```

This runs `cargo fmt --check`, `cargo clippy`, and `cargo test`.

## Coding Standards

- **Format** — run `cargo fmt --all` before committing.
- **Lint** — ensure `cargo clippy --workspace -- -D warnings` passes with no warnings.
- **Tests** — add tests for new functionality. All tests must pass.
- **Documentation** — add doc comments (`///`) for all public types and functions.
- **Error handling** — use the `VecInfraError` enum; avoid `unwrap()` in library code.

## Pull Request Process

1. **Fork** the repository and create a feature branch from `master` (or `main` if present; CI runs on `branches: [main, master]`).
2. **Implement** your changes with tests and documentation.
3. **Run checks** — `./scripts/check_all.sh` must pass.
4. **Open a PR** with a clear title and description.
5. **Address review feedback** promptly.

## Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add disk-based storage backend
fix: handle NaN vectors in cosine similarity
docs: update API reference for search endpoint
test: add edge case tests for empty collections
refactor: optimize top-k search with partial sort
```

## Architecture Overview

See [docs/architecture.md](docs/architecture.md) for details on the crate structure.

## Reporting Issues

- Use the **Bug Report** template for bugs.
- Use the **Feature Request** template for new features.
- Include reproduction steps and expected behavior.

## Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md).
