# Changelog

## 0.1.8 - 2026-12-21

- Require Package Tools >=0.1.10, <1.0 and return `Package<HealthFactory>` from `integration::service_provider` to use its typed provider API. Thanks to Ngô Quốc Đạt (@datlechin) for reporting [#32](https://github.com/spatie/laravel-health-rust/issues/32) and proposing the fix in [#33](https://github.com/spatie/laravel-health-rust/pull/33).
- Support Laravel Rust 0.4 migrations while retaining Laravel Rust 0.3.0 as the minimum supported framework version.
- Dispatch scheduled heartbeat jobs in a context-aware task to avoid nesting queue operations on the scheduler's poll stack, preserving after-commit behavior.
- Upgrade the blocking HTTP transports to reqwest 0.13. Public HTTP client fields and `Error::Http` now use reqwest 0.13 types.
- Refresh dependencies and test Laravel Rust 0.3, 0.4, and the latest release. Thanks to Mohamed Elkmeshi (@MElkmeshi) for #30.
- Approved release exception for the known Windows scheduler stack overflow in Laravel Rust 0.4.0, tracked in [laravel/rust-framework#1278](https://github.com/laravel/rust-framework/issues/1278) and fixed by the merged but unreleased [#1311](https://github.com/laravel/rust-framework/pull/1311). This is the only approved failing-check exception; tests remain enabled and stack sizes are unchanged.

## 0.1.7 - 2026-12-09

- Support Laravel Rust 0.3's unified database API and register migrations through Package Tools 0.1.8. These are the new minimum supported versions.
- Refresh locked dependencies and test the supported minimum and latest framework releases.

## 0.1.6

- Require serde_json 1.0.157 to fix RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.1.5

- Register bundled migrations on Laravel Rust 0.1 and 0.2 through Package Tools 0.1.6. Laravel 0.1.0 remains supported.
- Test the newest published Laravel release in CI alongside the oldest supported version.

## 0.1.4

- Add `integration::service_provider(factory).without_migrations()` through Package Tools 0.1.5 without changing public configuration structs. Auto-registration remains enabled by default.
- Keep commands, views and the health factory when applications own the schema or use non-database stores. Opting out skips all bundled migrations, including future additions; applications must supply missing schema.

## 0.1.3 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## Unreleased

## 0.1.2

- Render the native dashboard through the embedded `health::dashboard` view and serve its embedded stylesheet with Laravel's vendor asset support. Applications can override either resource.
- Require an application HTML engine for `web::page`; keep MiniJinja development-only and retain the self-contained standalone dashboard renderer.
- Preserve Laravel's generated application key and isolated defaults in integration tests and the framework example; use Package Tools 0.1.2.

## 0.1.1

- Make database drivers opt-in, with SQLite enabled only for development tests.
- Watch the migration directory so adding or renaming migrations triggers recompilation.
- Use dedicated Laravel HTTP clients for Ping, Meilisearch and Slack/Teams webhooks, preserving blocking execution, explicit retry counts and bounded timeouts. Custom client fields now use the native client type; Ping headers require visible ASCII.
- Cover native HTTP fakes across blocking probes, slow response bodies, missing response headers, zero-timeout deadlines and frozen-clock heartbeat timestamps.

## 0.1.0

- Split runner orchestration, registration, results, errors and the cache bridge by topic.
- Preserve cron, date, integer, glob and SMTP source errors, with distinct registration errors.
- Add fluent disk-space configuration and flag discarded consuming builders.
- Keep `Cache::repository`, `Cache::runtime`, `Cache::wait`, notification color helpers, `HealthMail` and `MailRecipient` internal.
- Remove `RunOptions::fail_command_on_failing_check`; the CLI flag remains supported.
- Remove the ineffective `OptimizedAppCheck::check_config`, `check_routes` and `check_events` selectors.
- Reject out-of-range database history bounds instead of wrapping them.
- Enforce selected pedantic and allocation-focused Clippy lints and clarify executable usage guides.
- Rename the Cargo package to `spatie-laravel-health`, keeping the `spatie_health` library name.
- Register endpoint defaults, commands and the factory through `integration::service_provider(factory)` and package tools.
- Fresh health listings use the current run even when result storage is disabled.
- Replaced the bundled framework with published `laravel-rust` 0.1.0 services for database, cache, queue, scheduling, mail notifications, console and routing.
- Health-check runner, result stores and framework command provider.
- Built-in check logic with replaceable infrastructure probes and optional service clients.
- Throttled notifications, protected monitoring endpoints and server-rendered dashboard.
- Rust 2024, MSRV 1.99, executable documentation and real-framework integration tests.
