---
title: DB size
weight: 8
---

This check makes sure that your database is not too big. `LaravelDatabase` supports SQLite, MySQL, MariaDB and PostgreSQL through Laravel's named connections.

If the database reaches the specified maximum, this check will fail.

## Requirements

Supply `Arc::new(LaravelDatabase)` or your own `DatabaseDiagnostics` probe. Enable `service-clients` for native MySQL and PostgreSQL drivers.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::DatabaseSizeCheck};

let mut health = Health::new();
health.checks([
    DatabaseSizeCheck::new(database).fail_when_size_above_gb(5.0).registered(),
])?;
```

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust
use spatie_health::checks::DatabaseSizeCheck;

let check = DatabaseSizeCheck::new(database)
    .connection_name("another-connection-name")
    .fail_when_size_above_gb(5.0);
```
