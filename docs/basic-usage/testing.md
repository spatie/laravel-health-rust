---
title: Testing
weight: 5
---

You may wish to test that your checks are handled correctly without satisfying the requirements of the check itself. The package lets you fake check results.

## Basic usage

Use `Health::fake` to replace a named check. Here's how to make a cache check fail in a test:

```rust
use spatie_health::{Check, CheckResult, Context, Health, checks::{CallbackCheck, CacheCheck}};

let mut health = Health::new();
health.checks([CacheCheck::new().registered()])?;
health.fake("Cache", CallbackCheck::new("Cache", |_: &Context<'_>| {
    Ok(CheckResult::make().failed("Cache unavailable"))
}))?;
# Ok::<(), spatie_health::Error>(())
```

Even if the cache is available, the check will fail thanks to the fake. Call `fake` for each check you want to replace.

## Advanced usage

You may have multiple instances of the same check and wish to return different results for each. Pass their registered names to `fake`.

```rust
use spatie_health::{Check, CheckResult, Context, Health, checks::{CallbackCheck, CacheCheck}};

let mut health = Health::new();
health.checks([
    CacheCheck::new().registered().name("Primary"),
    CacheCheck::new().registered().name("Secondary"),
])?;
health.fake("Primary", CallbackCheck::new("Cache", |_: &Context<'_>| {
    Ok(CheckResult::make().ok(""))
}))?;
health.fake("Secondary", CallbackCheck::new("Cache", |_: &Context<'_>| {
    Ok(CheckResult::make().failed("Cache unavailable"))
}))?;
# Ok::<(), spatie_health::Error>(())
```

Fakes keep the original conditions and schedule. See [PARITY.md](../../PARITY.md) for testing differences.
