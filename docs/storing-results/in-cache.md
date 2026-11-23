---
title: In the cache
weight: 2
---

When using the `CacheStore` result store the latest check results will be written to the cache.

Supply a cache adapter, key and expiry time.

```rust
use std::time::Duration;
use spatie_health::{Health, stores::CacheStore};

let mut health = Health::new();
health.stores.push(Box::new(CacheStore {
    cache,
    key: "health:results".into(),
    ttl: Duration::from_secs(86400),
}));
```

You can use any adapter that implements the `Cache` contract.
