---
title: Installation & setup
weight: 2
---

Use Rust stable with rustfmt and Clippy. The minimum supported compiler is 1.89. The workspace uses edition 2024. Bundled SQLite needs a C compiler; no PHP, Node, external database, or credentials are needed.

From the parent health package directory:

```sh
cargo build --locked --workspace
./scripts/check
cargo run --locked -p spatie-laravel-standin --bin standin-artisan -- health:check
```

This is unpublished code. In another local package, add `spatie-laravel-contracts` as a path dependency pointing to
`framework/crates/contracts` inside the health package. Add `spatie-laravel-standin` only to the test application
or development dependencies. Do not add the stand-in to package domain code.

The parent lockfile records the tested dependency graph. Install MSRV separately with
`rustup toolchain install 1.89.0 --profile minimal` when testing it.
Run `cargo audit --file Cargo.lock` from that parent directory to audit both the package and framework copy.

The [workflow template](../../.github/workflows/ci.yml) can run Linux, Windows, macOS, and MSRV checks if the
health package directory later becomes a repository. It does not run from its current nested location.
Do not relocate or publish it without approval.
