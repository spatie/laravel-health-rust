---
title: Ping
weight: 15
---

This check will send a request to a given URL. It will report a failure when that URL doesn't respond with a successful response code within a second.

Requests use a dedicated Laravel HTTP client, so `laravel::http::client::fake()` intercepts them. The synchronous check runs at the package's blocking boundary with the application context preserved. Each attempt has its own timeout; `retry_times(3)` makes at most three attempts, with no hidden transport retries. The check reads response headers only, so a slow or unbounded body does not delay the result.

The failure grace period relies on cache.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([PingCheck::new("https://example.com").registered()])?;
```

### Customizing the timeout

You can use `timeout` to set the maximum duration the HTTP request should run for before the `PingCheck` fails.

```rust
use spatie_health::{Check, Health, checks::PingCheck};
use std::time::Duration;

let mut health = Health::new();
health.checks([
    PingCheck::new("https://example.com").timeout(Duration::from_secs(2)).registered(),
])?;
```

If you need more precise control, you can use `Duration::from_millis` to set the timeout in milliseconds.

```rust
use spatie_health::{Check, Health, checks::PingCheck};
use std::time::Duration;

let mut health = Health::new();
health.checks([
    PingCheck::new("https://example.com").timeout(Duration::from_millis(500)).registered(),
])?;
```

### Customizing the name

You can use `name` to change the title of the `PingCheck`. This is useful when you have multiple `PingCheck`s and you want to distinguish them from each other easily.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([
    PingCheck::new("https://example.com").registered().name("Example"),
    PingCheck::new("https://spatie.be").registered().name("Spatie"),
])?;
```

### Customizing the retry times

You can use `retry_times` to set the total number of attempts before failing.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([PingCheck::new("https://example.com").retry_times(3).registered()])?;
```

### Fail after minutes

By default, the check will immediately report a failure when the URL is unreachable. You can use `fail_after` to delay the failure status. When this option is set, the check will first report a **warning** status when the URL becomes unreachable. Only if the URL remains unreachable for the specified duration will the check transition to a **failed** status.

This is useful to avoid false alarms caused by temporary network issues or brief service interruptions.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([
    PingCheck::new("https://example.com").registered()
        .fail_after(std::time::Duration::from_secs(5 * 60)),
])?;
```

In this example, the check will return a warning for the first 5 minutes of unreachability, and only after that will it report a failure.

### Customize the cache store

The `fail_after` feature relies on cache to work. It writes a timestamp of the first failure into the cache and verifies it on subsequent checks. Supply a shared `Cache` adapter in the `Context` used by each runner. Use a separate context or health instance for each cache backend.
