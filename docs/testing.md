---
title: Testing
weight: 20
---

Run these checks from the repository root:

```sh
./scripts/check
cargo audit --file Cargo.lock
```

The check script runs formatting, strict Clippy with no default features and all features, integration tests, executable documentation, warning-free rustdoc and guide validation. Tests boot the published framework, not a substitute runtime. They exercise real SQLite history and queue tables, a real queue worker and scheduler command, cache expiry and atomic claims, and HTTP requests through Laravel routes on a loopback TCP listener. Notification tests use Laravel's actual log mail transport and assert its output and throttling.

Check the minimum supported Rust version:

```sh
cargo +1.99.0 test --locked --workspace --all-targets --all-features
cargo +1.99.0 test --locked --workspace --doc --all-features
```

Install `cargo-audit` with `cargo install cargo-audit --locked`. The advisory check requires network access to the RustSec database. CI runs stable checks on Linux, macOS and Windows, with separate MSRV and security audit jobs on Linux.
