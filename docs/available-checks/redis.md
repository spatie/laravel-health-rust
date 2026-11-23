---
title: Redis
weight: 17
---

This check makes sure Redis is running. By default, it checks the `default` connection.

## Usage

Supply a `RedisDiagnostics` adapter. Enable `service-clients` to use `adapters::RedisClient`.

```rust,no_run
use spatie_health::{Check, Health, checks::{RedisCheck, RedisDiagnostics}};

fn register(health: &mut Health, redis: std::sync::Arc<dyn RedisDiagnostics>) -> spatie_health::Result<()> {
    health.checks([RedisCheck::new(redis).registered()])?;
    Ok(())
}
```

### Customizing the thresholds

To customize the monitored Redis connection, set `connection_name`.

```rust,no_run
# use spatie_health::checks::{RedisCheck, RedisDiagnostics};
# fn example(redis: std::sync::Arc<dyn RedisDiagnostics>) {
let mut check = RedisCheck::new(redis);
check.connection_name = "other-redis-connection-name".into();
# }
```
