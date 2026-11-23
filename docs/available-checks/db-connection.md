---
title: DB connection
weight: 6
---

This check makes sure your application can connect to a database. If the `default` database connection does not work, this check will fail.

## Usage

Here's how you can register the check using your application's database diagnostics adapter.

```rust,no_run
use spatie_health::{Check, Health, checks::{DatabaseCheck, DatabaseDiagnostics}};

fn register(health: &mut Health, database: std::sync::Arc<dyn DatabaseDiagnostics>) -> spatie_health::Result<()> {
    health.checks([DatabaseCheck::new(database).registered()])?;
    Ok(())
}
```

Enable `service-clients` to use `adapters::SqlDiagnostics` for MySQL and PostgreSQL.

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust,no_run
# use spatie_health::checks::{DatabaseCheck, DatabaseDiagnostics};
# fn example(database: std::sync::Arc<dyn DatabaseDiagnostics>) {
let check = DatabaseCheck::new(database).connection_name("another-connection-name");
# }
```
