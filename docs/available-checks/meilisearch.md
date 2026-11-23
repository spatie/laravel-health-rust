---
title: Meilisearch
weight: 14
---

This check verifies that Meilisearch is running. It calls Meilisearch's [built-in health endpoint](https://www.meilisearch.com/docs/reference/api/health) and checks its status.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::MeilisearchCheck};

let mut health = Health::new();
health.checks([MeilisearchCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

### Customizing the endpoint

By default, the check requests `http://127.0.0.1:7700/health`. Set `url` to change that endpoint.

```rust
use spatie_health::checks::MeilisearchCheck;

let mut check = MeilisearchCheck::new();
check.url = "https://your-custom-url:1234/custom-endpoint".into();
```

### Customizing the timeout

By default, the check has a timeout of 1 second. Set `timeout` to change how long the HTTP request can run before it fails.

```rust
use spatie_health::checks::MeilisearchCheck;

let mut check = MeilisearchCheck::new();
check.timeout = std::time::Duration::from_secs(2);
```

### Adding an authorization header

Set `token` to add a bearer authorization header to the request.

```rust
use spatie_health::checks::MeilisearchCheck;

let mut check = MeilisearchCheck::new();
check.token = Some("example-token".into());
```
