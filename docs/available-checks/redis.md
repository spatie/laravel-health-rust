---
title: Redis
weight: 17
---

This check will make sure Redis is running. By default, this check will make sure the `default` connection is working.

Enable `service-clients` and supply `Arc::new(LaravelRedis)` to use Laravel's named Redis connections. The same probe supports `RedisMemoryUsageCheck`; it reads the `used_memory` field from `INFO memory`. No separate Redis pool is created by the package.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::RedisCheck};

let mut health = Health::new();
health.checks([RedisCheck::new(redis).registered()])?;
```

### Customizing the thresholds

To customize the monitored Redis connection name, set `connection_name`.

```rust
use spatie_health::checks::RedisCheck;

let mut check = RedisCheck::new(redis);
check.connection_name = "other-redis-connection-name".into();
```
