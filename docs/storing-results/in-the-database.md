---
title: In the database
weight: 3
---

When using `DatabaseStore`, check results are written to the database. This lets you keep a history of your results. If your database is down, no results can be written.

```rust,no_run
use std::time::Duration;
use spatie_health::{Health, contracts::database::Database, stores::DatabaseStore};

fn configure(health: &mut Health, database: Box<dyn Database>) -> spatie_health::Result<()> {
    health.stores.push(Box::new(DatabaseStore::new(database, Duration::from_secs(5 * 86400))?));
    Ok(())
}
```

Results are written to the `health_history` table. Call `history(from, to, offset, limit)` to query runs between inclusive Unix timestamps, oldest first.

## Using a custom store

If you'd like to customize how results are stored, implement the `ResultStore` trait and add your store to `health.stores`.

See [PARITY.md](../../PARITY.md) for database schema differences.

## Pruning the results table

Pass the maximum history age to `DatabaseStore::new`. Older results are pruned when new results are saved. No separate pruning command is needed.
