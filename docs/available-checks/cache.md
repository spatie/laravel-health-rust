---
title: Application Cache
weight: 3
---

This check makes sure the application can connect to your cache system and read and write cache keys.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::CacheCheck};

let mut health = Health::new();
health.checks([CacheCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

### Specifying the cache driver

To check another cache driver, supply its `Cache` adapter in the `Context` used to run the checks.
