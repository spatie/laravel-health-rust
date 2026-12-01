---
title: Application Cache
weight: 3
---

This check makes sure the application can connect to your cache system and read/write to the cache keys. It checks the cache adapter supplied in your application's `Context`.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::CacheCheck};

let mut health = Health::new();
health.checks([CacheCheck::new().registered()])?;
```

### Specifying the cache driver

Set `CacheCheck::store` to the name of a Laravel cache store. The check writes, reads and removes a unique probe value through that native repository. With no selection, it uses the default cache.
