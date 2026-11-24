---
title: Testing
weight: 20
---

Run these checks from the repository root:

```sh
./scripts/check
cargo audit --file Cargo.lock
```

The check script runs formatting, strict Clippy with no default features, standalone features and all features, workspace tests, executable documentation, warning-free rustdoc and guide validation. The workspace includes the bundled framework.

Check the minimum supported Rust version:

```sh
cargo +1.89.0 test --locked --workspace --all-targets --all-features
cargo +1.89.0 test --locked --workspace --doc --all-features
```

Install `cargo-audit` with `cargo install cargo-audit --locked`. The advisory check requires network access to the RustSec database. CI runs stable checks on Linux, macOS and Windows, with separate MSRV and security audit jobs on Linux.
