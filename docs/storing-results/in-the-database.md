---
title: In the database
weight: 3
---

When using the `DatabaseStore` result store the latest check results will be written to the database. The advantage of storing results in the database is that you can build up the history of your results. The downside is that, if your database is down, no results can be written.

You can configure the store like this:

```rust
use std::time::Duration;
use spatie_health::{Health, stores::DatabaseStore};

let mut health = Health::new();
health.stores.push(Box::new(DatabaseStore::new(
    laravel::db::default_connection()?,
    Duration::from_secs(5 * 86400),
)?));
```

This store currently supports SQLite. Construct it inside your health factory, where Laravel's database connection and Tokio runtime are available. Results are written to `health_history`. Call `history(from, to, offset, limit)` to query runs between inclusive Unix timestamps, oldest first, with pagination in the database.

## Using a custom store

If you'd like to customize how results are stored, implement the `ResultStore` trait and add your store to `health.stores`.

The history schema stores whole runs. Importing an existing history table requires an explicit data migration; back up the table and verify representative results first. Run insertion and pruning share one transaction. Multiple configured stores do not share a distributed transaction.

## Pruning the results table

Pass the maximum history age to `DatabaseStore::new`. Older results are pruned when new results are saved. No separate pruning command is needed.
