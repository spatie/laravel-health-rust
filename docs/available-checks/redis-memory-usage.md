---
title: Redis memory usage
weight: 18
---

This check makes sure that Redis is not consuming too much memory.

If the memory usage reaches the specified maximum, this check will fail.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::RedisMemoryUsageCheck};

let mut check = RedisMemoryUsageCheck::new(redis);
check.warn_when_above_mb = Some(900.0);
check.fail_when_above_mb = 1000.0;

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Using different connection

To customize the monitored Redis connection name, set `connection_name`.

```rust
use spatie_health::checks::RedisMemoryUsageCheck;

let mut check = RedisMemoryUsageCheck::new(redis);
check.connection_name = "other-redis-connection-name".into();
```
