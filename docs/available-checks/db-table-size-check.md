---
title: DB table size
weight: 9
---

This check makes sure the tables of your database are not too big. This check supports MySQL and Postgres.

If one of the given tables is bigger than the specific maximum, the check will fail.

## Requirements

Supply `Arc::new(LaravelDatabase)` or your own `DatabaseDiagnostics` probe. Enable `service-clients` for native MySQL and PostgreSQL drivers. SQLite has no portable per-table measurement and returns an unsupported-operation error for this check.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::DatabaseTableSizeCheck};

let mut health = Health::new();
health.checks([
    DatabaseTableSizeCheck::new(database)
        .table("your_table_name", 1_000.0)
        .table("another_table_name", 2_000.0)
        .registered(),
])?;
```

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust
use spatie_health::checks::DatabaseTableSizeCheck;

let check = DatabaseTableSizeCheck::new(database).connection_name("another-connection-name");
```
