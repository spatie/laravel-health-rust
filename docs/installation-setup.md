---
title: Installation & setup
weight: 4
---

You can install the package using a local path dependency:

```toml
[dependencies]
spatie-laravel-health = { path = "../laravel-health-rust" }
```

Requires Rust 1.99+. The package depends on the published `laravel-rust` 0.1.0 framework. Enable `service-clients` for optional external SQL, Redis, SMTP or Reverb probes. The `rust-health` sample binary uses Laravel's console and server without an extra feature.

## Configuring the package

You can configure checks, result stores and notifications on your `Health` instance.

Examples use your application's probes: `database`, `redis`, `supervisor`, `broadcaster`, `backups` and `mailer`. Use `checks::LaravelDatabase` for the framework database and `notifications::LaravelMailer` for framework notifications. External services can supply their own diagnostic probes. Laravel commands and routes run blocking checks inside `block_in_place`; direct callers must do the same inside a multithread runtime and application scope.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck, stores::JsonFileStore};

let mut health = Health::new();
health.checks([UsedDiskSpaceCheck::new().registered()])?;
health.stores.push(Box::new(JsonFileStore("health.json".into())));
health.notifications.enabled = true;
```

Register `integration::service_provider(HealthFactory(Arc::new(|| { /* build Health */ })))` with `Application::configure().with_providers(...)`. The provider uses `spatie-laravel-package-tools` for endpoint defaults, the factory binding and console commands. The [complete example](https://github.com/spatie/laravel-health-rust/blob/main/examples/framework.rs) boots the real framework and runs a command. The factory runs in application context, so it can resolve `laravel::db::default_connection()` and construct stores using the application's services. Scheduling and routes remain application-owned and opt-in.

## Migrating the database

This package can store health check results [in various ways](storing-results/general.md). When using `DatabaseStore`, the check results will be stored in the database. Its constructor creates the `health_history` table automatically.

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
