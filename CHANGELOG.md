# Changelog

## Unreleased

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
