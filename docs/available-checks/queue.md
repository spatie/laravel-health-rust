---
title: Queue
weight: 16
---

This check makes sure queued jobs are running. A scheduled command dispatches a test job, and the check verifies that it is handled on time.

This check relies on cache.

## Usage

First, schedule `health:queue-check` to run every minute. This command dispatches a small `health.heartbeat` job on each queue you wish to monitor.

### Scheduling the command

`integration::register_schedule` registers the queue heartbeat command alongside the health runner and scheduler heartbeat. Supply a queue factory to `HealthServiceProvider`.

### Handling the heartbeat job

Your worker must pass each `health.heartbeat` job to `handle_heartbeat_job` after dequeueing it.

```rust,no_run
use spatie_health::{Context, contracts::Job, integration::handle_heartbeat_job};

fn handle(job: &Job, ctx: &Context<'_>) -> spatie_health::Result<()> {
    handle_heartbeat_job(ctx, job)?;
    Ok(())
}
```

Next, register `QueueCheck`. By default, it monitors the `default` queue and fails if the test job isn't handled within 5 minutes.

```rust
use spatie_health::{Check, Health, checks::QueueCheck};

let mut health = Health::new();
health.checks([QueueCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

Set `queues` to monitor different queues.

```rust
use spatie_health::checks::QueueCheck;

let mut check = QueueCheck::new();
check.queues = vec!["email".into(), "payment".into()];
```

### Customizing job time

By default, the check fails when a job isn't handled within 5 minutes. Set `maximum_age` to change this.

```rust
use spatie_health::checks::QueueCheck;

let mut check = QueueCheck::new();
check.maximum_age = std::time::Duration::from_secs(10 * 60);
```

### Customize the cache store

The test job writes a timestamp to the cache that `QueueCheck` reads. Use the same shared cache adapter in the command, worker and check runner contexts.
