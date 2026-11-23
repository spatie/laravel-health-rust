---
title: Redis memory usage
weight: 18
---

This check makes sure Redis is not consuming too much memory. It fails when memory usage reaches the specified maximum.

## Usage

Here's how you can configure the check. Thresholds are in MiB.

```rust,no_run
# use spatie_health::checks::{RedisMemoryUsageCheck, RedisDiagnostics};
# fn example(redis: std::sync::Arc<dyn RedisDiagnostics>) {
let mut check = RedisMemoryUsageCheck::new(redis);
check.warn_when_above_mb = Some(900.0);
check.fail_when_above_mb = 1000.0;
# }
```

### Using different connection

To customize the monitored Redis connection, set `connection_name`.

```rust,no_run
# use spatie_health::checks::{RedisMemoryUsageCheck, RedisDiagnostics};
# fn example(redis: std::sync::Arc<dyn RedisDiagnostics>) {
let mut check = RedisMemoryUsageCheck::new(redis);
check.connection_name = "other-redis-connection-name".into();
# }
```
