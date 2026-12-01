---
title: In the database
weight: 3
---

`ModelStore<M>` keeps complete runs through a native Laravel model. `Health::configured()` uses `ModelStore<HealthHistory>` by default, with five days of history. If the database is unavailable, storing results returns an error.

You can configure the store like this:

```rust
use std::time::Duration;
use spatie_health::{Health, stores::{HealthHistory, ModelStore}};

let mut health = Health::new();
health.stores.push(Box::new(ModelStore::<HealthHistory>::new(
    Duration::from_secs(5 * 86400),
)?));
```

Run Laravel's `migrate` command after registering the provider. The package migration creates `health_history` on the default database, with `id`, `finished_at` and `snapshot` columns. Construct stores inside your health factory or `integration::blocking`. Call `history(from, to, offset, limit)` for inclusive timestamp bounds, oldest first, with database pagination. `latest()` returns the newest run, with insertion order breaking timestamp ties.

History bounds must fit the database's signed 64-bit timestamp column. Larger bounds return `Error::Integer` instead of wrapping to a negative timestamp.

An existing whole-run `health_history` table with those columns is retained by the migration. It does not convert a differently shaped table. Back up existing data before upgrading.

## Using a custom model

Define your model with `#[laravel::model::model(table = "...", connection = "...")]` and implement `HistoryModel`:

- `query()` returns your native model builder.
- `store(snapshot)` creates your model, including any extra required columns and model hooks.
- `snapshot()` decodes a stored run.
- Keep `id` and `finished_at` columns for ordering and retention. Register a migration for your table on its selected connection.

Select it through `StoreConfig::model::<YourHistory>(retention)` in `HealthConfig::stores`, or use `ModelStore::<YourHistory>::new(retention)` directly. The model's native connection metadata governs insertion, queries and the retention transaction. The [custom model test](https://github.com/spatie/laravel-health-rust/blob/main/tests/framework.rs) uses a separate monitoring connection, custom table and extra required column, then runs the actual health command.

Implement `ResultStore` if you need a different persistence backend.

The history schema stores whole runs. Importing an existing history table requires an explicit data migration; back up the table and verify representative results first. Run insertion and pruning share one transaction. Multiple configured stores do not share a distributed transaction.

## Pruning the results table

Pass the maximum history age to `ModelStore::new` or `StoreConfig::model`. Older results are pruned when new results are saved. Results exactly at the retention boundary remain. No separate pruning command is needed.
