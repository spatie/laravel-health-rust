---
title: Queue
weight: 16
---

This check will make sure that queued jobs are running. This check works by dispatching a test job (this will be done via a scheduled command), and verifying if that test job is handled on time.

This check relies on cache.

## Usage

First, you must schedule `health:queue-check` to run every minute. This command will dispatch a very light job on the queue you wish to monitor.

### Scheduling the command

`integration::register_schedule` registers the queue heartbeat command alongside the health runner and scheduler heartbeat. Supply a queue factory to `HealthServiceProvider`.

```rust
use spatie_health::integration::register_schedule;

register_schedule(&mut scheduler)?;
```

### Handling the heartbeat job

Your worker must pass each `health.heartbeat` job to `handle_heartbeat_job` after dequeueing it.

```rust
use spatie_health::integration::handle_heartbeat_job;

handle_heartbeat_job(&context, &job)?;
```

Next, you must register a `QueueCheck`. When providing no options, this check will monitor the `default` queue, and will fail if the job dispatched by `health:queue-check` isn't handled within 5 minutes.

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

By default, the `QueueCheck` will fail when the job dispatched by `health:queue-check` isn't handled within 5 minutes. You can customize the amount of time using the `maximum_age` field.

```rust
use spatie_health::checks::QueueCheck;

let mut check = QueueCheck::new();
check.maximum_age = std::time::Duration::from_secs(10 * 60);
```

### Customize the cache store

This queue check relies on cache to work. The test job dispatched by `health:queue-check` will write a timestamp in that cache that will be verified by `QueueCheck`. Use the same shared cache adapter in the command, worker and check runner contexts.
