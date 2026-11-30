# Changelog

## Unreleased

- Rename the Cargo package to `spatie-laravel-health`, keeping the `spatie_health` library name.
- Register endpoint defaults, commands and the factory through `integration::service_provider(factory)` and package tools.
- Fresh health listings use the current run even when result storage is disabled.
- Replaced the bundled framework with published `laravel-rust` 0.1.0 services for database, cache, queue, scheduling, mail notifications, console and routing.
- Health-check runner, result stores and framework command provider.
- Built-in check logic with replaceable infrastructure probes and optional service clients.
- Throttled notifications, protected monitoring endpoints and server-rendered dashboard.
- Rust 2024, MSRV 1.99, executable documentation and real-framework integration tests.
