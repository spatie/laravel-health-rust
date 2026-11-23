---
title: Reverb
weight: 18
---

This check will make sure your application can communicate with your [Reverb](https://reverb.laravel.com) server.

It sends a signed request to the channels endpoint of Reverb's HTTP API, using your application's broadcaster adapter. This verifies that the Reverb server is reachable and accepts a request signed with your application's secret for the configured app ID. The request is read-only: no event is broadcast.

## Usage

Supply a `Broadcaster` adapter. Enable `service-clients` to use `adapters::ReverbClient`.

```rust
use spatie_health::{Check, Health, checks::ReverbCheck};

let mut health = Health::new();
health.checks([ReverbCheck::new(broadcaster).registered()])?;
```

The check will fail when:

- the broadcasting connection is not configured, or is missing its app ID, key, secret or host
- the Reverb server can't be reached
- the Reverb server rejects the credentials
- the Reverb server returns any other error or an invalid channel listing

Failure messages do not include raw client exceptions or response bodies, which may contain credentials or signed URLs.

### Customizing the broadcasting connection

By default, the check will use the `reverb` connection. You can set `connection_name` to check another connection configured in your broadcaster adapter.

```rust
use spatie_health::{Check, Health, checks::ReverbCheck};

let mut check = ReverbCheck::new(broadcaster);
check.connection_name = "other-reverb".into();

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Customizing the timeout

By default, the check has a timeout of 1 second.

You can set `timeout` to set the maximum duration the HTTP request should run for before it fails. The timeout must be at least 1 second.

```rust
use spatie_health::{Check, Health, checks::ReverbCheck};

let mut check = ReverbCheck::new(broadcaster);
check.timeout = std::time::Duration::from_secs(2);

let mut health = Health::new();
health.checks([check.registered()])?;
```

### What this check does not verify

Reverb's HTTP API validates the app ID and request signature, but does not independently validate the app key. An incorrect key can therefore still produce a successful result; this check is not a WebSocket handshake or subscription check.

This check verifies the communication between your application server and Reverb. It doesn't verify that browsers can connect to Reverb, as they usually go through a different path (public host, TLS, reverse proxy). To monitor that, use an external uptime monitor on your public WebSocket host.
