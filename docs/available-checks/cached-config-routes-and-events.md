---
title: Cached config, routes, and events
weight: 4
---

Using `OptimizedAppCheck`, you can make sure configuration, routes and events are cached.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::OptimizedAppCheck};

let mut health = Health::new();
health.checks([OptimizedAppCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

Set `app.optimized.config`, `app.optimized.routes` and `app.optimized.events` in your application configuration to reflect its actual cache state. This check will pass if all three are `true`.

### Only check certain caches

By default, the check makes sure config, routes and events are cached. To check only certain caches, call `check_config`, `check_routes` or `check_events`.

In this example, we'll only check for cached config and routes.

```rust
use spatie_health::checks::OptimizedAppCheck;

let check = OptimizedAppCheck::new().check_config().check_routes();
```
