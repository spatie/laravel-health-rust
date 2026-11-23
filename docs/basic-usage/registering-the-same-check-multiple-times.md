---
title: Registering the same check multiple times
weight: 5
---

You might want to register some of the more generic checks more than once. Imagine you want to use [`PingCheck`](../available-checks/ping.md) to ping multiple sites.

Each check name should be unique. Registering two checks with the same name returns an error.

To override the default name, call `name` on the registered check.

```rust
use spatie_health::{Check, Health, checks::PingCheck};

let mut health = Health::new();
health.checks([
    PingCheck::new("https://your-site.com").registered().name("Your site ping check"),
    PingCheck::new("https://another-site.com").registered().name("Another site ping check"),
])?;
# Ok::<(), spatie_health::Error>(())
```
