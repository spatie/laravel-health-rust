---
title: General
weight: 1
---

When `health:check` executes, all due checks will be run. The results of these checks can be stored. Out of the box, this package offers these stores:

- `ModelStore<HealthHistory>`: stores results and history through native Laravel models
- `CacheStore`: stores the latest results in cache
- `JsonFileStore`: stores the latest results in a JSON file
- `DiskStore`: writes JSON to a configured filesystem disk
- `InMemoryStore`: keeps results only for the lifetime of the store

Configure stores through `HealthConfig::stores` and construct the runner with `Health::configured()`, or add them directly to `health.stores`. The first store supplies results for the dashboard and endpoints. A fresh request uses the run it just completed, even with no stores.

```rust
use spatie_health::{Health, stores::JsonFileStore};

let mut health = Health::new();
health.stores.push(Box::new(JsonFileStore("health.json".into())));
```

Keep in mind that you can also opt [not to store the results](not-storing-results.md) at all, but only get notifications when something is wrong.
