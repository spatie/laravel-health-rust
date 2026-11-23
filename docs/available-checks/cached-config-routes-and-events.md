---
title: Cached config, routes, and events
weight: 4
---

To improve performance, your application can cache configuration files, routes and events. Using the `OptimizedAppCheck` you can make sure these things are actually cached.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::OptimizedAppCheck};

let mut health = Health::new();
health.checks([OptimizedAppCheck::new().registered()])?;
```

Set `app.optimized.config`, `app.optimized.routes` and `app.optimized.events` in your application configuration to reflect its actual cache state. This check will pass if all three are `true`.

### Only check certain caches

By default, the check will make sure that config, routes and events are cached. If you only want to check certain caches, you can call the `check_config`, `check_routes` and `check_events` methods.

In this example, we'll only check for cached config and routes.

```rust
use spatie_health::{Check, Health, checks::OptimizedAppCheck};

let mut health = Health::new();
health.checks([
    OptimizedAppCheck::new().check_config().check_routes().registered(),
])?;
```
