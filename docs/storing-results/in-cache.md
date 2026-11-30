---
title: In the cache
weight: 2
---

When using the `CacheStore` result store the latest check results will be written to the cache.

Supply a synchronous bridge to a Laravel cache repository, a key and expiry time. Construct it in an application scope.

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

Build `cache` with `Arc::new(integration::Cache::new(laravel::cache::manager().default_store()?)?)`. You can select a named Laravel store instead. The bridge delegates storage, TTL and atomic insertion to Laravel.
