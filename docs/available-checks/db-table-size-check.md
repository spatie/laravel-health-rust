---
title: DB table size
weight: 9
---

This check makes sure the tables of your database are not too big. It supports MySQL and PostgreSQL.

If one of the given tables is bigger than its specified maximum, the check will fail.

## Requirements

Supply a `DatabaseDiagnostics` adapter. Enable `service-clients` to use `adapters::SqlDiagnostics`.

## Usage

Here's how you can configure the check. Sizes are in MiB.

```rust,no_run
# use spatie_health::checks::{DatabaseTableSizeCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseTableSizeCheck::new(database)
    .table("your_table_name", 1_000.0)
    .table("another_table_name", 2_000.0);
# }
```

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust,no_run
# use spatie_health::checks::{DatabaseTableSizeCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseTableSizeCheck::new(database).connection_name("another-connection-name");
# }
```
