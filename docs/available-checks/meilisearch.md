---
title: Meilisearch
weight: 14
---

This check will verify if Meilisearch is running. It will call Meilisearch's [built-in health endpoint](https://www.meilisearch.com/docs/reference/api/health) and verify that its status returns `available`.

The dedicated Laravel HTTP client honors `laravel::http::client::fake()`. Requests keep the configured timeout and do not retry automatically. A successful JSON response with `available` or `running` is healthy; missing or other status values fail the check.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::MeilisearchCheck};

let mut health = Health::new();
health.checks([MeilisearchCheck::new().registered()])?;
```

### Customizing the endpoint

By default, the check will try to get a response from `http://127.0.0.1:7700/health`.

You can set `url` to change that URL.

```rust
use spatie_health::{Check, Health, checks::MeilisearchCheck};

let mut check = MeilisearchCheck::new();
check.url = "https://your-custom-url:1234/custom-endpoint".into();

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Customizing the timeout

By default, the check has a timeout of 1 second.

You can set `timeout` to set the maximum duration the HTTP request should run for before it fails.

```rust
use spatie_health::{Check, Health, checks::MeilisearchCheck};

let mut check = MeilisearchCheck::new();
check.timeout = std::time::Duration::from_secs(2);

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Adding an authorization header

You can set `token` to add an authorization header to the request.

```rust
use spatie_health::{Check, Health, checks::MeilisearchCheck};

let mut check = MeilisearchCheck::new();
check.token = Some("auth-token".into());

let mut health = Health::new();
health.checks([check.registered()])?;
```
