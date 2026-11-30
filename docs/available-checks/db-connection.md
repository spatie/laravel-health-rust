---
title: DB connection
weight: 6
---

This check makes sure your application can connect to a database. If the `default` database connection does not work, this check will fail.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::{DatabaseCheck, LaravelDatabase}};

let mut health = Health::new();
health.checks([DatabaseCheck::new(std::sync::Arc::new(LaravelDatabase)).registered()])?;
```

`LaravelDatabase` resolves default or named connections from Laravel's real database manager. Enable `service-clients` to use the external `adapters::SqlDiagnostics` client for MySQL and PostgreSQL instead.

### Specifying the database connection

To check another database connection, call `connection_name`.

```rust
use spatie_health::checks::DatabaseCheck;

let check = DatabaseCheck::new(database).connection_name("another-connection-name");
```
