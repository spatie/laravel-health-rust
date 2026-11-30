---
title: Cached config, routes, and events
weight: 4
---

Laravel 0.1.0 has no PHP-style configuration, route or event cache state to inspect. `OptimizedAppCheck` returns an unsupported-operation error, which the runner records as `crashed`. Do not register it in this framework integration. It no longer accepts invented configuration flags as evidence of optimization.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::OptimizedAppCheck};

let mut health = Health::new();
health.checks([OptimizedAppCheck::new().registered()])?;
```

The registration above illustrates the existing check API; it does not make optimization detection available.

### Only check certain caches

The `check_config`, `check_routes` and `check_events` selectors remain available, but none can be evaluated against framework 0.1.0.

In this example, we'll only check for cached config and routes.

```rust
use spatie_health::{Check, Health, checks::OptimizedAppCheck};

let mut health = Health::new();
health.checks([
    OptimizedAppCheck::new().check_config().check_routes().registered(),
])?;
```
