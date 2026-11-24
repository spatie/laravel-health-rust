---
title: Installation & setup
weight: 4
---

You can install the package using a local path dependency:

```toml
[dependencies]
spatie-health = { path = "../health-rust" }
```

Enable `service-clients` to use the supplied SQL, Redis, SMTP or Reverb clients. Enable `standalone` to use the `rust-health` command.

## Configuring the package

You can configure checks, result stores and notifications on your `Health` instance.

Examples use your application's adapters: `database`, `redis`, `supervisor`, `broadcaster`, `backups` and `mailer`. Supply the adapter for the service you want to check. Async hosts must run blocking checks and service clients on a blocking worker. Scheduler polling, queue persistence and process supervision belong to the host; registration does not start a background daemon.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck, stores::JsonFileStore};

let mut health = Health::new();
health.checks([UsedDiskSpaceCheck::new().registered()])?;
health.stores.push(Box::new(JsonFileStore("health.json".into())));
health.notifications.enabled = true;
```

Register `HealthServiceProvider` to make the health commands available in your application. The [complete example](https://github.com/spatie/laravel-health-rust/blob/main/examples/framework.rs) shows how to supply your checks, cache and clock.

## Migrating the database

This package can store health check results [in various ways](storing-results/general.md). When using `DatabaseStore`, the check results will be stored in the database. Its constructor creates the `health_history` table automatically.

No database setup is necessary when using `JsonFileStore`.

## Running the checks by scheduling a command

If you want to let your application send notifications when something is wrong, schedule `health:check` to run every minute.

```rust
use spatie_health::integration::register_schedule;

register_schedule(&mut scheduler)?;
```

Your scheduler must execute the registered commands. Call `tick_schedule` once per minute when using the local scheduler.

## Running the checks by sending HTTP requests

If you want a service like Oh Dear to monitor your app, you can trigger a run by visiting the [HTTP endpoint](viewing-results/on-a-webpage.md) or [JSON endpoint](viewing-results/as-json.md) with the `?fresh` parameter.
