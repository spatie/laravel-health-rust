---
title: DB connection
weight: 6
---

This check makes sure your application can connect to a database. If the `default` database connection does not work, this check will fail.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::DatabaseCheck};

let mut health = Health::new();
health.checks([DatabaseCheck::new(database).registered()])?;
```

Enable `service-clients` to use `adapters::SqlDiagnostics` for MySQL and PostgreSQL.

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust
use spatie_health::checks::DatabaseCheck;

let check = DatabaseCheck::new(database).connection_name("another-connection-name");
```
