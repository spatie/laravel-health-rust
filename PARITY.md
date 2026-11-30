# Framework integration and behavior differences

This private package uses the published `laravel-rust` 0.1.0 crate and requires Rust 1.99+.
The bundled substitute framework has been removed. Do not publish this package or its documentation.

## Real framework services

- `integration::service_provider(factory)` registers six Laravel console commands and the application's `HealthFactory` through package tools.
- `register_schedule` adds scheduler heartbeat, queue dispatch and health commands to Laravel's schedule.
  Run `schedule:run` every minute or use `schedule:work`; registration starts no background processes.
- `HeartbeatJob` uses Laravel's queue serialization, dispatch and worker. Dispatch alone does not mark a queue healthy.
- `integration::Cache` bridges synchronous probes to a real Laravel cache repository, including atomic claims and expiry.
  Use a shared Laravel database or Redis cache across web, scheduler and queue processes. Memory cache is process-local.
- `LaravelDatabase` uses real default or named connections for connectivity and SQLite database-size probes.
- `DatabaseStore` uses real SQLite queries and transactions. Each row holds one complete run; pruning and insertion
  share a transaction, and history pagination happens in the database. Existing PHP history needs migration.
- `DiskStore` uses Laravel storage. `CacheStore` uses its repository. Atomic `JsonFileStore` remains available.
- `LaravelMailer` sends plain-text health messages through Laravel notifications and mail transports.
- The four web handlers use real Laravel requests, injected factories and responses. Authorization precedes probes.
  `HealthChecked` is dispatched through Laravel events after successful command runs; direct `Health::run` calls
  and HTTP-triggered runs do not emit this event.

Probes remain synchronous for blocking network and filesystem clients. Commands and routes use `block_in_place`
on a multithread Tokio runtime. Direct callers must enter an application scope and use the same blocking boundary.
The cache bridge captures that scope for its async calls; it does not implement a second cache backend.

## Gaps and explicit limits

- The framework has no PHP-style optimized config/routes/events flags. `OptimizedAppCheck` reports unsupported
  rather than accepting invented flags. Omit it from this integration.
- There is no Horizon. `HorizonCheck` can monitor an external PHP Horizon supervisor through an application probe;
  native workers are monitored with queue heartbeat jobs instead.
- Native mail supports log, Resend and SES, not SMTP. The optional `service-clients` SMTP adapter remains an explicit
  external client. It is not a replacement Laravel transport. Tests use log mail and a loopback SMTP fixture, not vendor accounts.
- Database history currently supports SQLite only. The framework diagnostics adapter does not implement SQLite
  connection-count or per-table-size measurements; these return errors. Optional MySQL/PostgreSQL probes retain
  their explicit external clients for their engine-specific queries.
- The dashboard uses the existing escaped HTML/CSS renderer, not Blade. No view compiler is emulated.
- Request termination remains an explicit `Health::terminate` application hook, not automatic middleware.
- Checks returning errors are reported through `laravel::report` and become public `crashed` results without private
  error details. Rust panics are not caught.
- Individual check fakes are test helpers for probe outcomes, not substitutes for framework services.
  Documentation fixtures for external services are illustrative; integration tests boot the actual framework.

## Verification

Run `./scripts/check` for formatting, strict Clippy with and without optional clients, package tests,
executable guide examples, warning-free rustdoc and guide-link checks. CI runs stable on Linux, macOS and Windows,
plus Linux MSRV 1.99 and `cargo audit` jobs.

Integration tests exercise real SQLite history and retention, the database queue and `queue:work`,
`schedule:run`, console options, pause/resume, cache expiry and concurrent atomic claims, and real HTTP requests
over a loopback TCP listener through Laravel routes. HTTP tests verify unauthorized requests write no results,
failure and recovery statuses, stored results and database/cache probes. Mail tests inspect the real log transport
and cache-backed notification throttling. Other transport tests cover webhooks, retries and subprocess CLI results.

The optional live-service test requires disposable Redis, MySQL and PostgreSQL instances with a nonempty table
named `health_fixture`. It is not part of the default suite and must never target production:

```sh
cargo test --all-features --test transports real_database_and_redis_clients -- --ignored
```

Set `HEALTH_TEST_REDIS`, `HEALTH_TEST_MYSQL` and `HEALTH_TEST_POSTGRES` to test URLs. Live vendor accounts,
production TLS and deployed multi-process fleets require application acceptance tests.
