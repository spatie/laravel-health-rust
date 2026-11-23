---
title: DB size
weight: 8
---

This check makes sure your database is not too big. It supports MySQL and PostgreSQL.

If the database reaches the specified maximum size, this check will fail.

## Requirements

Supply a `DatabaseDiagnostics` adapter. Enable `service-clients` to use `adapters::SqlDiagnostics`.

## Usage

Here's how you can configure the check.

```rust,no_run
# use spatie_health::checks::{DatabaseSizeCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseSizeCheck::new(database).fail_when_size_above_gb(5.0);
# }
```

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust,no_run
# use spatie_health::checks::{DatabaseSizeCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseSizeCheck::new(database)
    .connection_name("another-connection-name")
    .fail_when_size_above_gb(5.0);
# }
```
