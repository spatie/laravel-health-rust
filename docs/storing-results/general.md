---
title: General
weight: 1
---

When `health:check` executes, all due checks run. The results can be stored. Out of the box, this package offers these stores:

- `DatabaseStore`: stores results and history in the database
- `CacheStore`: stores the latest results in cache
- `JsonFileStore`: stores the latest results in a JSON file
- `DiskStore`: writes JSON to a configured filesystem disk
- `InMemoryStore`: keeps results only for the lifetime of the store

You can configure one or more stores by adding them to `health.stores`. The first store supplies results for the dashboard and endpoints.

```rust
use spatie_health::{Health, stores::JsonFileStore};

let mut health = Health::new();
health.stores.push(Box::new(JsonFileStore("health.json".into())));
```

You can also choose [not to store results](not-storing-results.md), but only get notifications when something is wrong.
