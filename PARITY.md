# Behavior differences

Reference: `spatie/laravel-health` at `b32359ae156dec69f531bc630a244406186f310e`.

This page collects API differences, safety changes and integration requirements.

## Feature map

| PHP behavior | Rust implementation |
| --- | --- |
| Named checks, duplicate guard, labels, registration and clear | `Health`, `RegisteredCheck`, `Check` |
| Five statuses, metadata, messages, summaries | `CheckResult`, `Status`, camelCase serialized snapshot |
| Conditions and cron/timezones | `only_if`, `unless`, five-field `cron` with Jiff's IANA timezones |
| Failure grace and recovery | `RegisteredCheck::fail_after(Duration)`; applies to any check |
| Check events and exception reporting | `run_observed` with framework `Events` and `Reporter` |
| Request termination middleware | Host calls `Health::terminate` with serialized request/response context |
| Test fakes | `Health::fake` replaces named probes without changing registration; `CallbackCheck` supplies values |
| Scheduled and manual runs, pause/resume | Six provider commands, `register_schedule`, `tick_schedule`, durable cache TTL |
| Scheduler and queue health | Cache timestamps, queued heartbeat jobs, worker-side `handle_heartbeat_job` |
| All 19 built-in checks | `checks` module; see inventory below |
| Memory, cache, JSON and database stores | `InMemoryStore`, `CacheStore`, `JsonFileStore`, `DiskStore`, `DatabaseStore` |
| Database result history and retention | Whole-run rows, transactional pruning, bounded history query |
| Notifications and throttling | `Notifications`, mail/Slack/Teams channels, atomic per-channel reservation |
| Protected JSON, simple endpoint and dashboard | Transport-independent `web::handle`, sample HTTP host |
| Oh Dear application health | Secret-header authorization and compatible snapshot shape |

Built-in inventory: Backups, Cache, Database, DatabaseSize, DatabaseTableSize,
DatabaseConnectionCount, DebugMode, Environment, FlareErrorOccurrenceCount, Horizon,
Meilisearch, OptimizedApp, Ping, Queue, Redis, RedisMemoryUsage, Reverb, Schedule and UsedDiskSpace.
CPU load, security advisories, certificate and external uptime pages in the PHP guide describe
separate companion packages, not additional checks in this package. Those companion packages are not ported here.

## Idiomatic API and integration differences

- Configuration is typed and application-owned. Constructors accept probes rather than resolving hidden global services.
  `Duration` replaces minute/millisecond overloads. Public fields replace some PHP fluent setters.
  Use a supplied `Context` or separate `Health` instance for each cache backend instead of a global cache-store name.
- `Check` and `ResultStore` are traits, not inheritable PHP base classes. Extension traits and composition replace
  dynamic macros, class-name configuration and serializable closures. Executable closures are not serialized.
- Test fakes replace individual named probes and keep their registration's conditions and schedule.
  There is no `shouldRun` override: register an unconditional check when testing a forced run.
- Infrastructure integrations are explicit: `DatabaseDiagnostics`, `RedisDiagnostics`, `Supervisor`,
  `Broadcaster`, `BackupSource`, `Mailer`. Optional `service-clients` supplies Redis, SMTP, authenticated Reverb,
  MySQL and PostgreSQL clients. Horizon status must come from the application's actual supervisor repository.
  It is not inferred from an HTTP ping. Object-storage backup listings belong in `BackupSource`;
  local glob selection and filename dates use `GlobBackups` with strftime tokens and an explicit timezone.
- Async hosts must run blocking checks/clients on a blocking worker. The SQL adapter owns a Tokio runtime.
  The package does not pretend synchronous framework contracts are asynchronous.
- Scheduler polling, shared overlap exclusion, queue persistence and process supervision belong to the host.
  Registration alone does not start a background daemon. Failed scheduler ticks are not replayed within that minute.
- Request termination uses application-selected JSON context, not PHP request/response objects. It is a host hook,
  not automatically applied to requests in other HTTP frameworks.
- Database history uses a whole-run schema, not the PHP Eloquent table. Existing PHP history needs a data migration.
  Metadata keys, message punctuation, default labels and numeric formatting are not promised byte-identical.
  Snapshot field names and the five status values are compatible. No PHP object deserialization is attempted.
- Cache result storage requires an explicit TTL; the framework cache API has no forever-write contract.
  The example durable file cache rewrites its small map under a file lock; use a shared backend for many hosts.
  The lock appends `.lock` to the complete cache filename, so `cache.lock` can also be a data filename.
  Stop older processes before upgrading: they used a lock path that replaced the filename extension.
- The dashboard is server-rendered HTML/CSS, not Blade or Tailwind. It has light/dark themes, no JavaScript,
  and no dependency on a PHP view compiler. Custom styling can be applied by the host to `dashboard()` output.
- Mail is plain text rather than a PHP Markdown mail view. Custom `NotificationChannel` implementations own
  alternate subjects, templates, Slack sender overrides, recipients and delivery infrastructure.
- Returned check errors become `crashed` and may be reported privately. Rust panics are programming bugs and
  are not caught across an unwind-safety boundary. Applications that require process isolation should use workers.
- The standalone binary is an example host, not the complete application configuration API. It exposes seven
  configuration-selected checks; applications register the full inventory through the library provider.
  It reads `health.json` (override with `--config PATH`) and writes state under `.health/`.
  It defaults to production, debug disabled, and the debug, environment and cache checks.
  Operational errors exit with code 2; failed checks exit with code 1 only when requested by the failure flag.

## Documentation structure

The guide keeps all 59 PHP page paths, titles and ordering weights. Of 106 section headings,
99 match exactly, including their heading level. The complete ordered heading list matches on 54 pages.
Seven headings differ on five pages:

- Installation uses “Configuring the package” instead of “Publishing the config file”: configuration is typed,
  with no publishable PHP config file.
- Queue and schedule each replace the two PHP framework-version sections with scheduler and worker setup.
  PHP version-specific file locations do not apply.
- Database storage uses “Using a custom store” instead of “Using a custom model”: storage is a trait, not an Eloquent model.
- Oh Dear uses “Adding a health check endpoint to your app” without the PHP framework name.

Examples use Rust APIs. The manual-run page uses success code 0 and failure code 1 rather than copying
the reversed codes in the PHP guide. The JSON example uses the timestamp and field names emitted by the implementation.

## Deliberate safety changes

1. Disk capacity uses native filesystem calls. Filesystem paths are never evaluated as shell commands.
2. Dashboard labels, summaries and messages are HTML-escaped; scripts, framing and asset loading are blocked by CSP.
3. Missing/empty secrets deny access. Authorization runs before fresh probes. Equal-length secret comparisons are constant-time.
4. The simple readiness endpoint returns 503 before any run, rather than claiming an unprobed app is healthy.
5. Public crash results omit exception details. The optional private reporter receives the original error.
6. Notification claims use atomic cache insertion, and delivery failure releases the claim. Results save before delivery,
   so a notification outage cannot erase the current evidence. This is not an exactly-once delivery guarantee.
7. JSON replacement is atomic and syncs the new file; no delete-before-write window. Database run insertion and pruning
   share a transaction. Multiple configured stores are not a distributed transaction.
8. Invalid or incomplete service payloads do not silently become healthy. HTTP probes use deadlines; SQL table names
   are bound parameters, not interpolated SQL. Reverb app IDs cannot escape the signed request path.
9. Duplicate registration is rejected atomically, leaving the existing registry intact.
10. Cache probe keys are unique and cleaned up; probe failures do not leak backend error strings to public results.
11. Invalid backup filename dates return an error rather than being treated as epoch timestamps.
    Optional scheduler/supervisor ping delivery remains nonfatal, with `heartbeat_delivered` metadata for diagnosis.

Probe URLs, configured filesystem paths, credentials and notification recipients are trusted application configuration.
This package does not sandbox arbitrary user-supplied URLs or paths. Do not expose those settings to unauthenticated callers.

## Framework contract requirements

- `Cache::add(key, value, ttl)` provides atomic insert-if-absent. Its default returns an unsupported-operation error;
  adapters cannot silently substitute a racy get/put. `MemoryCache` implements it atomically.
- `scheduling::ScheduledCommand` and `Scheduler` model registrations; `LocalScheduler` is the local adapter.
  Execution remains host-owned and is demonstrated by `tick_schedule`.
- SQLite dependency upgraded to `rusqlite 0.41.1` / bundled `libsqlite3-sys 0.39.1` for RUSTSEC-2026-0459.
  No database API change is required. Framework and package share one workspace lockfile.
- The shared lockfile uses `url 2.5.9` to fix RUSTSEC-2026-0592 (nested `blob:` URL stack overflow).

## Verification

`./scripts/check` runs rustfmt, strict Clippy, workspace tests, all executable Markdown and warning-free rustdoc.
The transport tests use actual loopback HTTP and subprocess CLI runs. They inspect Slack/Teams payloads,
Ping retries, Meilisearch status rejection, Flare thresholds and Reverb's independently calculated HMAC.
Behavior tests cover registration, cron weekdays/day-OR/timezones, grace, pause, store history,
concurrent cache reservations, notifications, endpoint authorization, scheduler dispatch and worker completion.

Validated locally on Linux with Rust 1.89.0 and stable 1.100.0: the complete quality script passes on both.
There are 19 package integration tests plus 21 framework tests. Rust examples in the README and guide are doctests.
The additional real-service test passes against Redis, MariaDB and PostgreSQL. SMTP delivery uses a loopback
SMTP server; authenticated Reverb, Flare, Meilisearch, Slack and Teams use loopback HTTP fixtures.
The unchanged PHP reference also passes 33 selected tests (74 assertions) for debug, environment, ping,
Meilisearch, scheduler and queue behavior; this is supporting evidence, not an exhaustive differential proof.
Healthy light, unhealthy dark, 390px-width and empty dashboard states were rendered in Chromium and inspected.

`cargo audit --file Cargo.lock` passes for the shared package/framework dependency graph with no vulnerabilities
and no advisory ignores. There is one informational unmaintained-dependency warning:
`rustls-pemfile 2.2.0` via MySQL TLS (RUSTSEC-2025-0134, no fixed release).
The MySQL client avoids SQLx's vulnerable RSA dependency; date/time handling uses Jiff rather than unmaintained Chrono crates.
macOS/Windows CI, real vendor accounts and replacement-framework integration have not been executed here.

The optional real-service test requires disposable databases with a nonempty table named `health_fixture`:

```sh
cargo test --all-features --test transports real_database_and_redis_clients -- --ignored
```

Set `HEALTH_TEST_REDIS`, `HEALTH_TEST_MYSQL` and `HEALTH_TEST_POSTGRES` to local test URLs.
Never point this fixture at production. It checks connectivity, memory, size/count queries and parameter binding.
Live vendor accounts, production SMTP/TLS, a deployed worker fleet and replacement-framework compatibility
require application-level acceptance tests. Loopback fixtures cannot certify those deployments.
