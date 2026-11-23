---
title: Creating custom checks
weight: 3
---

This package offers [a few common checks](../available-checks/overview.md) out of the box. If you want to monitor another aspect of your app, you can create your own custom check.

A check is any type that implements `Check`. Give it a default name and implement `run`.

```rust
use spatie_health::{Check, CheckResult, Context, Result};

struct YourCustomCheck;

impl Check for YourCustomCheck {
    fn default_name(&self) -> &'static str { "YourCustomCheck" }

    fn run(&self, _ctx: &Context<'_>) -> Result<CheckResult> {
        Ok(CheckResult::make().ok(""))
    }
}
```

## Creating results

The `run` method returns `Result<CheckResult>`. Use `CheckResult` to report a failure, send a notification and add meta information. Return an error if the check could not complete.

### Setting a status and sending notifications

A result has a status to signify a check is ok, produces a warning, or has failed.

```rust
use spatie_health::CheckResult;

let healthy = CheckResult::make().ok("");
let warning = CheckResult::make().warning("The disk is getting full");
let failed = CheckResult::make().failed("The disk is almost full");
```

Call `ok` when everything your check verifies is ok. Call `failed` if something is wrong. Use `warning` when the check did pass, but might fail soon.

When you pass a nonempty message and return that result, the package can send a notification through your configured channels.

## Adding a short summary

Optionally, you can add a short summary of what the check found using `short_summary`.

```rust
use spatie_health::CheckResult;

let result = CheckResult::make().short_summary("75% used");
```

This summary will be written in [a result store](../storing-results/general.md) and can be displayed on the dashboard.

## Adding meta information

You can add meta information to a result. It will be written in [a result store](../storing-results/general.md), so external services like Oh Dear can display it or you can keep a history in your own database.

Call `meta` with a JSON value.

```rust
use spatie_health::CheckResult;

let result = CheckResult::make().meta(serde_json::json!({"used_disk_space": 75}));
```
