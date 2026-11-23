---
title: Conditionally running or modifying checks
weight: 5
---

This package provides methods to run certain checks only when specified conditions are met.

If you would like to conditionally run a check, you can use the `only_if` and `unless` methods. Their closures are evaluated every time a health check is run.

```rust
use spatie_health::{Check, Health, checks::{DebugModeCheck, RedisCheck}};

let mut health = Health::new();
health.checks([
    DebugModeCheck::new().registered()
        .unless(|ctx| ctx.config.get("app.env") == Some(serde_json::json!("local"))),
    RedisCheck::new(redis).registered()
        .only_if(move |_| some_heavy_service.should_check_health()),
])?;
```

Be cautious when conditionally running or modifying checks. By default, skipped checks are considered failures, which may impact the overall health status. You can adjust this behavior by setting `EndpointOptions::treat_skipped_as_failure` to `false`.

## Custom condition methods

You may find yourself repeating conditions for multiple checks. To avoid that, you can define a reusable condition.

```rust
use spatie_health::{Check, Context, Health, checks::DebugModeCheck};

let if_environment = |env: &'static str| {
    move |ctx: &Context<'_>| ctx.config.get("app.env") == Some(serde_json::json!(env))
};

let mut health = Health::new();
health.checks([
    DebugModeCheck::new().registered().only_if(if_environment("production")),
])?;
```

## Chaining conditions

Sometimes you need more than one condition on a check, so you may chain two or more of them simply by calling `only_if` or `unless` multiple times. They are evaluated in the order that you define them.

```rust
use spatie_health::{Check, Health, checks::DebugModeCheck};

let mut health = Health::new();
health.checks([
    DebugModeCheck::new().registered()
        .unless(|ctx| ctx.config.get("app.env") == Some(serde_json::json!("local")))
        .only_if(move |_| some_heavy_service.should_check_health()),
])?;
```

## Modifying checks on a condition

You may want to slightly change a check's configuration under a specific condition. You can do so using a Rust conditional before registering the check. In this example, a smaller memory limit is enforced on a local environment.

```rust
use spatie_health::{Check, Health, checks::RedisMemoryUsageCheck};

let mut check = RedisMemoryUsageCheck::new(redis);
check.fail_when_above_mb = 1000.0;
if context.config.get("app.env") == Some(serde_json::json!("local")) {
    check.fail_when_above_mb = 200.0;
}

let mut health = Health::new();
health.checks([check.registered()])?;
```
