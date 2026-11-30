---
title: DB size
weight: 8
---

This check makes sure that your database is not too big. `LaravelDatabase` supports SQLite size queries through Laravel's connection. The optional external SQL client supports MySQL and PostgreSQL.

If the database reaches the specified maximum, this check will fail.

## Requirements

Supply a `DatabaseDiagnostics` adapter. Enable `service-clients` to use `adapters::SqlDiagnostics`.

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
