---
title: Schedule
weight: 19
---

This check makes sure the schedule is running. If it detects that the schedule is not run every minute, it will fail.

This check relies on cache.

## Usage

First, register `ScheduleCheck`.

```rust
use spatie_health::{Check, Health, checks::ScheduleCheck};

let mut health = Health::new();
health.checks([ScheduleCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

Next, schedule `health:schedule-check-heartbeat` to run every minute.

### Scheduling the heartbeat

`integration::register_schedule` registers this command alongside the health runner and queue heartbeat. Your scheduler must execute the registered commands.

### Running the scheduler

Call `integration::tick_schedule` once per minute if you're using the local scheduler. See [installation](../installation-setup.md) for the provider setup.

### Customize the cache store

Use the same shared cache adapter in the heartbeat command and check runner contexts. You can set `cache_key` to give this application its own heartbeat key.

### Customizing the maximum heart beat age

The heartbeat command writes the current timestamp to cache. `ScheduleCheck` verifies that the timestamp is not over a minute old.

If you get too many false positives, increase `heartbeat_max_age`.

```rust
use spatie_health::checks::ScheduleCheck;

let mut check = ScheduleCheck::new();
check.heartbeat_max_age = std::time::Duration::from_secs(2 * 60);
```

### Checking individual scheduled tasks

This check monitors the scheduler as a whole. To monitor an individual task, record its completion time and verify it in [a custom check](../basic-usage/creating-custom-checks.md).

## Ping Configuration

You can ping a URL when the scheduler is running successfully. This is useful for external monitoring services like Oh Dear, Pingdom and Envoyer heartbeats.

The URL is only pinged if the check passes. Ping delivery does not change the scheduler's health status.

### Simple Setup

Read the heartbeat URL from your environment when configuring the check.

```rust
use spatie_health::checks::ScheduleCheck;

let mut check = ScheduleCheck::new();
check.heartbeat_url = std::env::var("SCHEDULE_HEARTBEAT_URL").ok();
```

### Advanced Configuration

You can set the timeout and total number of attempts. The defaults are 3 seconds and 1 attempt.

```rust
use spatie_health::checks::ScheduleCheck;

let mut check = ScheduleCheck::new();
check.ping_timeout = std::time::Duration::from_secs(5);
check.ping_retry_times = 3;
```

Read `heartbeat_delivered` in the result metadata to see whether delivery succeeded.
