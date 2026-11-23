---
title: Reverb
weight: 18
---

This check makes sure your application can communicate with your [Reverb](https://reverb.laravel.com) server.

It sends a signed request to Reverb's channels endpoint. This verifies that the server is reachable and accepts a request signed with your application's secret. The request is read-only: no event is broadcast.

## Usage

Supply a `Broadcaster` adapter. Enable `service-clients` to use `adapters::ReverbClient`.

```rust,no_run
use spatie_health::{Check, Health, checks::{ReverbCheck, Broadcaster}};

fn register(health: &mut Health, broadcaster: std::sync::Arc<dyn Broadcaster>) -> spatie_health::Result<()> {
    health.checks([ReverbCheck::new(broadcaster).registered()])?;
    Ok(())
}
```

The check fails when the server can't be reached, rejects the credentials or returns an invalid channel listing. Failure messages don't include raw client exceptions or response bodies.

### Customizing the broadcasting connection

By default, the check uses the `reverb` connection. Set `connection_name` to check another connection configured in your broadcaster adapter.

```rust,no_run
# use spatie_health::checks::{ReverbCheck, Broadcaster};
# fn example(broadcaster: std::sync::Arc<dyn Broadcaster>) {
let mut check = ReverbCheck::new(broadcaster);
check.connection_name = "other-reverb".into();
# }
```

### Customizing the timeout

By default, the check has a timeout of 1 second. Set `timeout` to change it. The minimum timeout is 1 second.

```rust,no_run
# use spatie_health::checks::{ReverbCheck, Broadcaster};
# fn example(broadcaster: std::sync::Arc<dyn Broadcaster>) {
let mut check = ReverbCheck::new(broadcaster);
check.timeout = std::time::Duration::from_secs(2);
# }
```

### What this check does not verify

Reverb's HTTP API validates the app ID and signature, but does not independently validate the app key. This is not a WebSocket handshake or subscription check.

The check verifies communication between your application server and Reverb. It doesn't verify that browsers can connect. Use an external uptime monitor on your public WebSocket host for that.
