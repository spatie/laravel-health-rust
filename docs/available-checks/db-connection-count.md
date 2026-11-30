---
title: DB connection count
weight: 7
---

This check makes sure your database doesn't have too many active connections. It supports MySQL and PostgreSQL.

If there are more than 50 connections, this check will fail. You can customize that amount.

## Requirements

Supply a `DatabaseDiagnostics` adapter. Enable `service-clients` to use `adapters::SqlDiagnostics`. The framework's SQLite `LaravelDatabase` probe has no server connection-count query and returns an unsupported-operation error for this check.

## Usage

Here's how you can register the check and let it fail when there are more than 100 connections.

```rust
use spatie_health::{Check, Health, checks::DatabaseConnectionCountCheck};

let mut health = Health::new();
health.checks([
    DatabaseConnectionCountCheck::new(database)
        .fail_when_more_connections_than(100)
        .registered(),
])?;
```

Optionally, you can also specify a warning threshold.

```rust
use spatie_health::{Check, Health, checks::DatabaseConnectionCountCheck};

let mut health = Health::new();
health.checks([
    DatabaseConnectionCountCheck::new(database)
        .warn_when_more_connections_than(50)
        .fail_when_more_connections_than(100)
        .registered(),
])?;
```

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust
use spatie_health::checks::DatabaseConnectionCountCheck;

let check = DatabaseConnectionCountCheck::new(database).connection_name("another-connection-name");
```
