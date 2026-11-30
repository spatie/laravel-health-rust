---
title: Queue
weight: 16
---

This check will make sure that queued jobs are running. This check works by dispatching a test job (this will be done via a scheduled command), and verifying if that test job is handled on time.

This check relies on cache.

## Usage

First, schedule `health:queue-check-heartbeat` every minute. This command dispatches a small job on each queue you monitor. `health:queue-check` remains a command alias.

### Scheduling the command

`integration::register_schedule` registers the queue heartbeat command alongside the health runner and scheduler heartbeat. Jobs use Laravel's configured queue connection.

```rust
use spatie_health::integration::register_schedule;

register_schedule(&mut scheduler);
```

### Handling the heartbeat job

Run Laravel's `queue:work` with the queues you monitor. Laravel registers `HeartbeatJob` through its job macro, then restores, executes and acknowledges it. A heartbeat is written by its handler. Use an asynchronous connection such as `QUEUE_CONNECTION=database`; a synchronous connection executes inline and cannot prove a worker is alive. A database queue needs Laravel's queue tables. Configure a shared Laravel cache for separate scheduler and worker processes.

Register a `QueueCheck`. With no explicit queues, it monitors the default connection's configured queue name. It fails if the job dispatched by `health:queue-check-heartbeat` isn't handled within 5 minutes. Duplicate queue names dispatch only one heartbeat.

```rust
use spatie_health::{Check, Health, checks::QueueCheck};

let mut health = Health::new();
health.checks([QueueCheck::new().registered()])?;
```

You can monitor a different queue by setting `queues`.

```rust
use spatie_health::{Check, Health, checks::QueueCheck};

let mut check = QueueCheck::new();
check.queues = vec!["email".into()];

let mut health = Health::new();
health.checks([check.registered()])?;
```

The `queues` field can accept multiple queues.

```rust
use spatie_health::{Check, Health, checks::QueueCheck};

let mut check = QueueCheck::new();
check.queues = vec!["email".into(), "payment".into()];

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Customizing job time

By default, `QueueCheck` fails when its heartbeat job isn't handled within 5 minutes. Customize that time using `maximum_age`.

```rust
use spatie_health::checks::QueueCheck;

let mut check = QueueCheck::new();
check.maximum_age = std::time::Duration::from_secs(10 * 60);
```

### Customize the cache store

Set `QueueCheck::cache_store` to a named Laravel cache store. Both the dispatched job and the reader use it. Use shared database or Redis cache across scheduler, worker and HTTP processes.

### Customizing the job and connection

Override the native `HeartbeatDispatcher` container service in `.with_services(...)` to choose dispatch options:

```rust
use spatie_health::integration::HeartbeatDispatcher;

let dispatcher = HeartbeatDispatcher::using(|heartbeat| {
    heartbeat.dispatch().on_connection("database")
});
```

Register it with `services.instance(dispatcher)`. To use a different job, return your own native job's `PendingDispatch` from this closure. The dispatcher applies each monitored queue after the closure, while preserving your selected connection and native job options. Define attempts and timeouts with `#[laravel::queue::job]`. Its handler can call `heartbeat.record().await` to write to the selected cache. The [native job test](https://github.com/spatie/laravel-health-rust/blob/main/tests/framework.rs) demonstrates a custom job, seven attempts, an eleven-second timeout and a custom connection.
