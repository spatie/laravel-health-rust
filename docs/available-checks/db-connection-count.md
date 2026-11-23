---
title: DB connection count
weight: 7
---

This check makes sure your database doesn't have too many active connections. It supports MySQL and PostgreSQL.

If there are more than 50 connections, this check will fail. You can customize that amount.

## Requirements

Supply a `DatabaseDiagnostics` adapter. Enable `service-clients` to use `adapters::SqlDiagnostics`.

## Usage

Here's how you can let the check fail when there are more than 100 connections. Optionally, you can also specify a warning threshold.

```rust,no_run
# use spatie_health::checks::{DatabaseConnectionCountCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseConnectionCountCheck::new(database)
    .warn_when_more_connections_than(50)
    .fail_when_more_connections_than(100);
# }
```

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust,no_run
# use spatie_health::checks::{DatabaseConnectionCountCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseConnectionCountCheck::new(database).connection_name("another-connection-name");
# }
```
