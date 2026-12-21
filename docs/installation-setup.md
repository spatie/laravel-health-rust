---
title: Installation & setup
weight: 4
---

Install version 0.1.8 from crates.io, selecting your application's database driver:

```toml
[dependencies]
spatie-laravel-health = { version = "0.1.8", features = ["database-postgres"] }
```

Requires Rust 1.99+. The package depends on `laravel-rust` >=0.3.0, <1.0 and `spatie-laravel-package-tools` >=0.1.10, <1.0. Enable `service-clients` for native MySQL, PostgreSQL and Redis diagnostics and optional SMTP and Reverb clients. The `rust-health` sample binary uses Laravel's console and server without an extra feature.

No database driver is enabled by default. Select `database-postgres`, `database-mysql`, or `database-sqlite` here or on your application's `laravel-rust` dependency. SQLite is enabled only for this repository's tests. Existing SQLite applications upgrading from 0.1.0 to 0.1.1 must enable `database-sqlite` explicitly.

As of 0.1.2, the optional `web::page` dashboard uses Laravel views and requires an HTML engine such as the application's `laravel-rust/minijinja` feature. Its template and stylesheet support [application vendor overrides](viewing-results/on-a-webpage.md). JSON endpoints and commands do not need an engine; the standalone `dashboard()` renderer remains self-contained.

`PingCheck`, `MeilisearchCheck`, and `WebhookChannel` now expose a native `laravel::http::client::Client` instead of a blocking Reqwest client. Configure custom transports through its `configure_transport` method. Ping headers must contain visible ASCII; the native client sends the last value for repeated header names. Run probes and webhook delivery inside the application scope through `integration::blocking` or `integration::run`; webhook delivery outside that scope returns an error.

## Configuring the package

Register `integration::service_provider(HealthFactory(Arc::new(|| { /* build Health */ })))` with `Application::configure().with_providers(...)`. The provider registers typed defaults, migrations, commands and the heartbeat dispatcher through package tools. The [complete example](https://github.com/spatie/laravel-health-rust/blob/main/examples/framework.rs) runs a command on the framework.

The function returns `spatie_package_tools::Package<HealthFactory>`. Use this type if you explicitly annotate the provider's return type; `HealthFactory` gives the provider its own identity alongside other packages.

Build your runner with `Health::configured()` inside the factory to use these defaults. It stores history through `HealthHistory` for five days and enables configured notification channels. `Health::new()` starts without stores or channels.

Change typed settings in `.with_config(|config, env| { ... })` after provider defaults:

```rust
use spatie_health::config::{HealthConfig, StoreConfig};

let mut settings = HealthConfig::default();
settings.stores = vec![StoreConfig::Disk {
    disk: "local".into(),
    path: "health.json".into(),
}];
settings.throttle = std::time::Duration::from_secs(15 * 60);
```

Apply the settings with `config.set(settings)`, or edit `config.section_mut::<HealthConfig>()`. Set HTTP settings through `web::EndpointOptions` in the same way. Checks and factories run inside the application scope. Synchronous probes use Laravel's blocking task support, including on the native single-thread test runtime. Use `integration::run` or `integration::blocking` from async application code.

The provider reads these environment variables:

- `HEALTH_NOTIFICATIONS_ENABLED` defaults to `true`.
- `HEALTH_NOTIFICATIONS_ONLY_ON_FAILURE` defaults to `false`.
- `HEALTH_NOTIFICATION_THROTTLE_MINUTES` defaults to `60`.
- `HEALTH_TO_ADDRESS` accepts comma-separated mail recipients. `MAIL_FROM_ADDRESS` and `MAIL_FROM_NAME` set the sender.
- `HEALTH_SLACK_WEBHOOK_URL` and `HEALTH_TEAMS_WEBHOOK_URL` enable webhook channels.
- `SCHEDULE_HEARTBEAT_URL` and `HORIZON_HEARTBEAT_URL` set successful-check pings.
- `HEALTH_SECRET_TOKEN` protects routes with `X-Secret-Token`.
- `OH_DEAR_HEALTH_CHECK_SECRET` protects the Oh Dear route.
- `HEALTH_ALWAYS_SEND_FRESH_RESULTS` defaults to `false`.
- `HEALTH_JSON_RESULTS_FAILURE_STATUS` defaults to `200`.
- `HEALTH_TREAT_SKIPPED_AS_FAILURE` defaults to `true`.

Use `LaravelDatabase` and `LaravelRedis` for native named connections, `DiskBackups` for native storage and `LaravelMailer` for notification mail. Traits remain available for external diagnostic services. Routes and scheduling are application-owned and opt-in.

## Migrating the database

This package can store health check results [in various ways](storing-results/general.md). For the default `ModelStore<HealthHistory>`, run Laravel's `migrate` command after registering the provider. The package migration creates `health_history` on the default database. Custom models require their own migrations. Constructors do not create tables.

When the application owns the schema or uses a store without database tables, register
`integration::service_provider(factory).without_migrations()`. This skips all bundled
migrations, including future additions, but keeps commands, views, services and configuration.
Auto-registration remains enabled by default. Rust embeds migrations rather than publishing
PHP files. The application must supply any missing tables and columns required by its stores;
opting out does not validate or upgrade an existing schema.

Laravel's database cache and queue need their own framework tables. Add migrations using `laravel::cache::tables!()` and `laravel::queue::tables!()`, then run the application's migrations. Set `CACHE_STORE=database` and `QUEUE_CONNECTION=database` with a configured SQLite connection for a shared local setup. The package does not create framework-owned tables.

No database setup is necessary when using `JsonFileStore`.

## Running the checks by scheduling a command

If you want to let your application send notifications when something is wrong, schedule `health:check` to run every minute.

```rust
use spatie_health::integration::register_schedule;

register_schedule(&mut scheduler);
```

Register these tasks with `.with_schedule(|schedule, _| register_schedule(schedule))`. Run Laravel's `schedule:run` every minute, or use its `schedule:work` process. Use a shared Laravel database or Redis cache for separate command and worker processes; the default memory cache is process-local.

## Running the checks by sending HTTP requests

If you want a service like Oh Dear to monitor your app, you can trigger a run by visiting the [HTTP endpoint](viewing-results/on-a-webpage.md) or [JSON endpoint](viewing-results/as-json.md) with the `?fresh` parameter.
