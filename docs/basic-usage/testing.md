---
title: Testing
weight: 5
---

You may wish to test that your checks are handled correctly, without needing to satisfy the requirements of the check itself. The package provides the ability to fake the results of checks.

## Basic usage

The `Health` type has a `fake` method that allows you to fake the results of a check. Let's use it to make the `DatabaseCheck` fail in a test:

These examples use your application's `health` instance, with database checks and a result store already configured.

```rust
use spatie_health::{CheckResult, Context, checks::CallbackCheck};
use spatie_health::web::{self, Endpoint, EndpointOptions};

health.fake("Database", CallbackCheck::new("Database", |_: &Context<'_>| {
    Ok(CheckResult::make().failed("Database unavailable"))
}))?;

let request = web::Request { fresh: true, ..web::Request::default() };
let response = web::handle(Endpoint::Simple, &request, &EndpointOptions::default(), &mut health, &context)?;
assert_eq!(response.status, 503);
```

Even if the database is available, the health endpoint will fail thanks to our fake. You may fake as many checks as you'd like by calling the `fake` method for each named check.

## Advanced usage

Fakes keep the original conditions and schedule. To run a fake unconditionally, register the check without a condition. See [PARITY.md](https://github.com/spatie/laravel-health-rust/blob/main/PARITY.md) for testing differences.

On rare occasions, you may have multiple instances of the same check, and wish to return different results for each. Pass their registered names to `fake`:

```rust
use spatie_health::{CheckResult, Context, checks::CallbackCheck};
use spatie_health::web::{self, Endpoint, EndpointOptions};

health.fake("Users DB", CallbackCheck::new("Database", |_: &Context<'_>| {
    Ok(CheckResult::make().ok(""))
}))?;
health.fake("Other DB", CallbackCheck::new("Database", |_: &Context<'_>| {
    Ok(CheckResult::make().failed("Database unavailable"))
}))?;

let request = web::Request { fresh: true, ..web::Request::default() };
let response = web::handle(Endpoint::Simple, &request, &EndpointOptions::default(), &mut health, &context)?;
assert_eq!(response.status, 503);
```
