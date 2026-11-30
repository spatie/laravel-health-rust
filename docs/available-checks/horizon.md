---
title: Horizon
weight: 13
---

The framework has no Horizon implementation. This check is only for monitoring an external PHP Horizon installation through an application-supplied supervisor probe. It reports a warning when that supervisor is paused, and a failure when it is not running. For Laravel's native queue worker, use `QueueCheck` and the real heartbeat job instead.

## Usage

Here's how you can register the check using your application's supervisor adapter.

```rust
use spatie_health::{Check, Health, checks::HorizonCheck};

let mut health = Health::new();
health.checks([HorizonCheck::new(supervisor).registered()])?;
```

## Ping Configuration

The check can be configured to ping a URL when Horizon is running successfully. This is useful for external monitoring services like Oh Dear, Pingdom, Envoyer heartbeats etc.

If a URL is configured, it will automatically be pinged each time the health checks run at the frequency you've configured. The URL will only be pinged if the check passes.

The ping is independent of the check's status, so the check may pass but the ping may fail (e.g. the ping URL is malformed or unreachable).

### Setting the Heartbeat URL

You can set the heartbeat URL through your `.env` file:

```env
HORIZON_HEARTBEAT_URL=https://your-monitoring-service.com/ping/abc123
```

Then read it when registering the check:

```rust
use spatie_health::{Check, Health, checks::HorizonCheck};

let mut check = HorizonCheck::new(supervisor);
check.heartbeat_url = std::env::var("HORIZON_HEARTBEAT_URL").ok();

let mut health = Health::new();
health.checks([check.registered()])?;
```

Or set it directly in your check registration:

```rust
use spatie_health::{Check, Health, checks::HorizonCheck};

let mut check = HorizonCheck::new(supervisor);
check.heartbeat_url = Some("https://your-monitoring-service.com/ping/abc123".into());

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Advanced Configuration

For more control, you can set the timeout and retry times in your check registration. The defaults are 3 seconds and 1 attempt.

```rust
use spatie_health::{Check, Health, checks::HorizonCheck};

let mut check = HorizonCheck::new(supervisor);
check.ping_timeout = std::time::Duration::from_secs(5);
check.ping_retry_times = 3;

let mut health = Health::new();
health.checks([check.registered()])?;
```

Read `heartbeat_delivered` in the result metadata to see whether delivery succeeded.

### Fail after minutes

By default, the check will immediately report a failure when Horizon is down. You can use `fail_after` to delay the failure status. When this option is set, the check will first report a **warning** status when Horizon becomes unreachable. Only if Horizon remains unreachable for the specified duration will the check transition to a **failed** status.

This is useful to avoid false alarms caused by temporary Horizon downtimes (e.g. during deployment).

```rust
use spatie_health::{Check, Health, checks::HorizonCheck};

let mut health = Health::new();
health.checks([
    HorizonCheck::new(supervisor).registered()
        .fail_after(std::time::Duration::from_secs(3 * 60)),
])?;
```

In this example, the check will return a warning for the first 3 minutes of unreachability, and only after that will it report a failure.
