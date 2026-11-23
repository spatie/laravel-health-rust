---
title: Registering your first check
weight: 1
---

This package offers [various checks](../available-checks/overview.md) to monitor different aspects of your application.

You can register the checks you want to run by passing an array of registered checks to `Health::checks`.

Here's an example where we're going to register `UsedDiskSpaceCheck` and `DatabaseCheck`. Typically, you would put this in a service provider of your own.

```rust
use spatie_health::{Check, Health, checks::{UsedDiskSpaceCheck, DatabaseCheck}};

let mut health = Health::new();
health.checks([
    UsedDiskSpaceCheck::new().registered(),
    DatabaseCheck::new(database).registered(),
])?;
```

All due checks will run when `health:check` executes. If you followed [the installation instructions](../installation-setup.md), you have already scheduled that command to execute every minute.

If you haven't scheduled that command, you could run the checks and view the results [via HTTP](../viewing-results/on-a-webpage.md) or [JSON](../viewing-results/as-json.md).

When a check returns a warning or a failure with a message, a notification can be sent. You can learn more about notifications in [the section on configuring notifications](../configuring-notifications/general.md).

Though it's not required, you can store the results of the checks. This way, you can keep a history of [the results in your own database](../storing-results/in-the-database.md).

## Frequency

You can configure how often the checks should run. By default, the checks will run every minute. You can change this by passing a five-field cron expression and timezone to `cron`.

```rust
use spatie_health::{Check, Health, checks::{UsedDiskSpaceCheck, DatabaseCheck}};

let mut health = Health::new();
health.checks([
    UsedDiskSpaceCheck::new().registered().cron("0 0 * * *", "UTC")?,
    DatabaseCheck::new(database).registered(),
])?;
```

Additionally, you might also choose the timezone in which the checks should run. By default, the timezone is set to `UTC`. Pass the timezone alongside the cron expression to change it.

```rust
use spatie_health::{Check, Health, checks::{UsedDiskSpaceCheck, DatabaseCheck}};

let mut health = Health::new();
health.checks([
    UsedDiskSpaceCheck::new().registered().cron("0 2 * * *", "America/Los_Angeles")?,
    DatabaseCheck::new(database).registered().cron("0 2 * * *", "UTC")?,
])?;
```

The `UsedDiskSpaceCheck` will run every day at 2AM Los Angeles time, whereas `DatabaseCheck` will run every day at 2AM UTC.
