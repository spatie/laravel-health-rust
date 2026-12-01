---
title: Schedule
weight: 19
---

This check will make sure the schedule is running. If the check detects that the schedule is not run every minute, it will fail.

This check relies on cache.

## Usage

First, you must register the `ScheduleCheck`.

```rust
use spatie_health::{Check, Health, checks::ScheduleCheck};

let mut health = Health::new();
health.checks([ScheduleCheck::new().registered()])?;
```

Next, you must schedule `health:schedule-check-heartbeat` to run every minute. We recommend putting this command as the very last command in your schedule.

### Scheduling the heartbeat

`integration::register_schedule` registers this command alongside the health runner and queue heartbeat. Your scheduler must execute the registered commands.

```rust
use spatie_health::integration::register_schedule;

register_schedule(&mut scheduler);
```

### Running the scheduler

Run Laravel's `schedule:run` once per minute or use `schedule:work`. The package no longer owns a scheduler loop. See [installation](../installation-setup.md) for registration.

### Customize the cache store

Set `ScheduleCheck::cache_store` to a named Laravel store. Both the heartbeat command and the check use that selection. Use a shared database or Redis cache across processes. You can set `cache_key` to give this application its own heartbeat key.

### Customizing the maximum heart beat age

The `health:schedule-check-heartbeat` command will write the current timestamp into the cache. The `ScheduleCheck` will verify that that timestamp is not over a minute old.

Should you get too many false positives, you can change the max age of the timestamp by setting `heartbeat_max_age`.

```rust
use spatie_health::checks::ScheduleCheck;

let mut check = ScheduleCheck::new();
check.heartbeat_max_age = std::time::Duration::from_secs(2 * 60);
```

### Checking individual scheduled tasks

This check monitors the scheduler as a whole. To monitor an individual task, record its completion time and verify it in [a custom check](../basic-usage/creating-custom-checks.md).

## Ping Configuration

The check can be configured to ping a URL when the scheduler is running successfully. This is useful for external monitoring services like Oh Dear, Pingdom, Envoyer heartbeats etc.

If a URL is configured, it will automatically be pinged each time the health checks run at the frequency you've configured. The URL will only be pinged if the check passes.

The ping is independent of the check's status, so the check may pass but the ping may fail (e.g. the ping URL is malformed or unreachable).

### Simple Setup

The easiest way to set up pinging is through your `.env` file:

```env
SCHEDULE_HEARTBEAT_URL=https://your-monitoring-service.com/ping/abc123
```

The provider reads this variable into `HealthConfig`. A check-specific URL overrides it:

```rust
use spatie_health::checks::ScheduleCheck;

let mut check = ScheduleCheck::new();
check.heartbeat_url = std::env::var("SCHEDULE_HEARTBEAT_URL").ok();
```

### Advanced Configuration

For more control, you can set the timeout and retry times in your check registration. The defaults are 3 seconds and 1 attempt.

```rust
use spatie_health::{Check, Health, checks::ScheduleCheck};

let mut check = ScheduleCheck::new();
check.ping_timeout = std::time::Duration::from_secs(5);
check.ping_retry_times = 3;

let mut health = Health::new();
health.checks([check.registered()])?;
```

Read `heartbeat_delivered` in the result metadata to see whether delivery succeeded.
