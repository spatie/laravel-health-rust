---
title: In the cache
weight: 2
---

When using `CacheStore`, the latest check results are written to cache.

Supply a cache adapter, key and expiry time.

```rust,no_run
use std::{sync::Arc, time::Duration};
use spatie_health::{contracts::Cache, stores::CacheStore};

fn store(cache: Arc<dyn Cache>) -> CacheStore {
    CacheStore {
        cache,
        key: "health:results".into(),
        ttl: Duration::from_secs(86400),
    }
}
```

You can use any adapter that implements the `Cache` contract.
