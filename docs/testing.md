---
title: Testing
weight: 20
---

Run these checks from the repository root:

```sh
./scripts/check
cargo audit --file Cargo.lock
```

The check script runs formatting, strict Clippy with no default features and all features, integration tests, executable documentation, warning-free rustdoc and guide validation. Tests exercise real SQLite history and queue tables, a queue worker and scheduler command, cache expiry and atomic claims, and HTTP requests through Laravel routes.

Use `#[laravel::test(app = application)]` for application integration tests. The [native framework suite](https://github.com/spatie/laravel-health-rust/blob/main/tests/framework.rs) covers:

- `event::fake()` for starting, ended and completed events, with skipped and paused checks excluded.
- `queue::fake()` for the selected queue, named cache and custom job connection.
- `app.job(...)` to execute the heartbeat handler rather than treating dispatch as success.
- `storage::fake(...)` for backup files and result JSON.
- `.refresh_database()` for package migrations, model history, retention and a custom model on a separate connection.
- Native HTTP and console assertions, including unauthorized requests and fresh results without persistence.

Mail tests use `mail::fake()` to inspect native messages and notification throttling. Probe fakes replace only individual checks; they do not replace framework services.

Check the minimum supported Rust version:

```sh
cargo +1.99.0 test --locked --workspace --all-targets --all-features
cargo +1.99.0 test --locked --workspace --doc --all-features
```

Install `cargo-audit` with `cargo install cargo-audit --locked`. The advisory check requires network access to the RustSec database. CI runs stable checks on Linux, macOS and Windows, with separate MSRV and security audit jobs on Linux.

## Real database and Redis diagnostics

The live-service test needs disposable Redis, MySQL and PostgreSQL databases. It creates a `health_fixture` table. Never point it at production or a database containing a table with that name.

Set `HEALTH_TEST_REDIS`, `HEALTH_TEST_MYSQL` and `HEALTH_TEST_POSTGRES` to their connection URLs, then run:

```sh
cargo test --locked --all-features --test transports real_database_and_redis_clients -- --ignored
```

CI runs this test with service containers. Vendor mail accounts and deployed multi-process fleets still need application acceptance tests.
