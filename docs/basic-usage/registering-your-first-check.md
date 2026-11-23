---
title: Registering your first check
weight: 1
---

This package offers [various checks](../available-checks/overview.md) to monitor different aspects of your application.

You can register the checks you want to run by passing an array of registered checks to `Health::checks`.

Here's an example where we're going to register `UsedDiskSpaceCheck` and `DatabaseCheck`. Typically, you would put this in a service provider of your own.

```rust,no_run
use spatie_health::{Check, Health, checks::{UsedDiskSpaceCheck, DatabaseCheck, DatabaseDiagnostics}};

fn checks(database: std::sync::Arc<dyn DatabaseDiagnostics>) -> spatie_health::Result<Health> {
    let mut health = Health::new();
    health.checks([
        UsedDiskSpaceCheck::new().registered(),
        DatabaseCheck::new(database).registered(),
    ])?;
    Ok(health)
}
```

All due checks will run when `health:check` executes. If you followed [the installation instructions](../installation-setup.md), you have already scheduled that command to execute every minute.

You can also run the checks and view the results [via HTTP](../viewing-results/on-a-webpage.md) or [JSON](../viewing-results/as-json.md).

When a check returns a warning or a failure with a message, a notification can be sent. Learn more in [configuring notifications](../configuring-notifications/general.md).

Though it's not required, you can store the results of the checks. This way, you can keep a history of [the results in your own database](../storing-results/in-the-database.md).

## Frequency

By default, checks run every minute. You can change this by passing a five-field cron expression and timezone to `cron`.

```rust
use spatie_health::{Check, checks::UsedDiskSpaceCheck};

let check = UsedDiskSpaceCheck::new().registered()
    .cron("0 2 * * *", "America/Los_Angeles")?;
# Ok::<(), spatie_health::Error>(())
```

This check will run every day at 2AM Los Angeles time. Use `UTC` to schedule it in UTC instead.
