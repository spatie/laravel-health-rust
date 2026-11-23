---
title: Horizon
weight: 13
---

This check makes sure Horizon is running. It reports a warning when Horizon is paused and a failure when it is not running.

## Usage

Supply a `Supervisor` adapter that reads your application's supervisor status.

```rust,no_run
use spatie_health::{Check, Health, checks::{HorizonCheck, Supervisor}};

fn register(health: &mut Health, supervisor: std::sync::Arc<dyn Supervisor>) -> spatie_health::Result<()> {
    health.checks([HorizonCheck::new(supervisor).registered()])?;
    Ok(())
}
```

## Ping Configuration

You can ping a URL when Horizon is running successfully. This is useful for external monitoring services like Oh Dear, Pingdom and Envoyer heartbeats.

The URL is only pinged if the supervisor is running. Ping delivery does not change the check's status.

### Setting the Heartbeat URL

Set `heartbeat_url` when configuring the check. You can read it from your environment.

```rust,no_run
# use spatie_health::checks::{HorizonCheck, Supervisor};
# fn example(supervisor: std::sync::Arc<dyn Supervisor>) {
let mut check = HorizonCheck::new(supervisor);
check.heartbeat_url = std::env::var("HORIZON_HEARTBEAT_URL").ok();
# }
```

### Advanced Configuration

You can set the timeout and total number of attempts. The defaults are 3 seconds and 1 attempt.

```rust,no_run
# use spatie_health::checks::{HorizonCheck, Supervisor};
# fn example(supervisor: std::sync::Arc<dyn Supervisor>) {
let mut check = HorizonCheck::new(supervisor);
check.ping_timeout = std::time::Duration::from_secs(5);
check.ping_retry_times = 3;
# }
```

Read `heartbeat_delivered` in the result metadata to see whether delivery succeeded.

### Fail after minutes

By default, the check immediately reports a failure when Horizon is down. Use `fail_after` to first report a warning. Only if Horizon remains down for the specified duration will it report a failure.

```rust,no_run
# use spatie_health::{Check, checks::{HorizonCheck, Supervisor}};
# fn example(supervisor: std::sync::Arc<dyn Supervisor>) {
let check = HorizonCheck::new(supervisor).registered()
    .fail_after(std::time::Duration::from_secs(3 * 60));
# }
```
