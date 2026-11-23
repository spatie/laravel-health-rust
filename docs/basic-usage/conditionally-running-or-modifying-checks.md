---
title: Conditionally running or modifying checks
weight: 5
---

This package provides methods to run certain checks only when specified conditions are met.

You can use `only_if` and `unless`. Their closures are evaluated every time a health check is run.

```rust
use spatie_health::{Check, checks::DebugModeCheck};

let check = DebugModeCheck::new().registered()
    .unless(|ctx| ctx.config.get("app.env") == Some(serde_json::json!("local")));
```

By default, skipped checks are considered unhealthy by the HTTP endpoints. Set `EndpointOptions::treat_skipped_as_failure` to `false` to change this.

## Custom condition methods

You may find yourself repeating conditions for multiple checks. To avoid that, use a named function or an extension trait.

```rust
use spatie_health::{Check, Context, checks::DebugModeCheck};

fn in_production(ctx: &Context<'_>) -> bool {
    ctx.config.get("app.env") == Some(serde_json::json!("production"))
}

let check = DebugModeCheck::new().registered().only_if(in_production);
```

## Chaining conditions

Sometimes you need more than one condition on a check. You can call `only_if` or `unless` multiple times. All conditions must pass, in the order you define them.

```rust
use spatie_health::{Check, checks::DebugModeCheck};

let check = DebugModeCheck::new().registered()
    .unless(|ctx| ctx.config.get("app.env") == Some(serde_json::json!("local")))
    .only_if(|ctx| ctx.config.get("health.enabled") == Some(serde_json::json!(true)));
```

## Modifying checks on a condition

You may want to change a check's configuration under a specific condition. Use a Rust conditional before registering the check.

```rust
use spatie_health::checks::UsedDiskSpaceCheck;

let environment = std::env::var("APP_ENV").unwrap_or_else(|_| "production".into());
let mut check = UsedDiskSpaceCheck::new();
check.error_threshold = if environment == "local" { 80 } else { 90 };
```
