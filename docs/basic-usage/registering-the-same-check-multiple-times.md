---
title: Registering the same check multiple times
weight: 5
---

You might want to register some of the more generic checks more than once. Imagine for instance that you want to use the [`PingCheck`](../available-checks/ping.md) to ping multiple sites.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
let result = health.checks([
    PingCheck::new("https://your-site.com").registered(),
    PingCheck::new("https://another-site.com").registered(),
]);
assert!(result.is_err());
```

This will return an error as each check name should be unique.

By default, the name of the check is its base type name without the `Check` suffix. To override that default name, call `name` on the registered check.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([
    PingCheck::new("https://your-site.com").registered().name("Your site ping check"),
    PingCheck::new("https://another-site.com").registered().name("Another site ping check"),
])?;
```
