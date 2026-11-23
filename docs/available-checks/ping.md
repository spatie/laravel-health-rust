---
title: Ping
weight: 15
---

This check sends a request to a given URL. It reports a failure when that URL doesn't respond with a successful response code within a second.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([PingCheck::new("https://example.com").registered()])?;
# Ok::<(), spatie_health::Error>(())
```

### Customizing the timeout

Use `timeout` to set how long the HTTP request can run before the check fails.

```rust
use spatie_health::checks::PingCheck;
use std::time::Duration;

let check = PingCheck::new("https://example.com").timeout(Duration::from_secs(2));
let precise = PingCheck::new("https://example.com").timeout(Duration::from_millis(500));
```

### Customizing the name

Use `name` to distinguish multiple ping checks.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([
    PingCheck::new("https://example.com").registered().name("Example"),
    PingCheck::new("https://spatie.be").registered().name("Spatie"),
])?;
# Ok::<(), spatie_health::Error>(())
```

### Customizing the retry times

Use `retry_times` to set the total number of attempts before failing.

```rust
use spatie_health::checks::PingCheck;

let check = PingCheck::new("https://example.com").retry_times(3);
```

### Fail after minutes

By default, the check immediately reports a failure when the URL is unreachable. Use `fail_after` to first report a warning and only fail if the URL remains unreachable for the specified duration.

```rust
use spatie_health::{Check, checks::PingCheck};

let check = PingCheck::new("https://example.com").registered()
    .fail_after(std::time::Duration::from_secs(5 * 60));
```

This avoids false alarms caused by brief service interruptions.

### Customize the cache store

The failure grace period relies on cache. Supply a shared `Cache` adapter in the `Context` used by each runner.
