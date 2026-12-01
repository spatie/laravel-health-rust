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

<a id="creating-results"></a>

## Creating results

The `run` method should always return a `Result<CheckResult>`. Using this object you can instruct the package to report a failure, to send a notification, and add meta information. Return an error if the check could not complete.

### Handling errors

- Return `Ok(CheckResult::make().failed(message))` for a detected health problem.
- Propagate probe errors with `?`. The runner reports them privately and records a `crashed` result without exposing their messages.
- Match registration errors by variant rather than parsing text. Registration is atomic: a rejected batch adds no checks.
- Cron, date, glob, I/O, JSON, HTTP and SMTP errors retain their original error types. `Error::Framework` retains Laravel's reportable error.

```rust
use spatie_health::{Check, Error, Health, checks::CacheCheck};

let mut health = Health::new();
health.checks([CacheCheck::new().registered()])?;

let error = health.checks([CacheCheck::new().registered()]);
assert!(matches!(error, Err(Error::DuplicateCheckName(name)) if name == "Cache"));
assert_eq!(health.registered_checks().len(), 1);
```

### Setting a status and sending notifications

The `CheckResult` object has a `status` to signify a check is ok, produces a warning, or has failed.

You can use these methods to set the `status` of a result:

```rust
use spatie_health::CheckResult;

let mut result = CheckResult::make();

result = result.ok("");
result = result.warning("");
result = result.failed("");
```

You should call `ok` when everything your check verifies is ok. You should call `failed` if you detected that there was something wrong. The `warning` should be used when the check did pass, but might fail soon.

When you pass a nonempty string to any of these methods and return that result, then the package can send a notification through your configured channels.

Here's an example check that will check for used disk space. When used disk space is above 70%, a warning notification will be sent, when above 90% an error notification will be sent.

```rust
use spatie_health::{Check, CheckResult, Context, Result};

struct UsedDiskSpaceCheck;

impl Check for UsedDiskSpaceCheck {
    fn default_name(&self) -> &'static str { "UsedDiskSpace" }

    fn run(&self, _ctx: &Context<'_>) -> Result<CheckResult> {
        let used_disk_space_percentage = self.get_disk_usage_percentage()?;

        let result = CheckResult::make();

        if used_disk_space_percentage > 90 {
            return Ok(result.failed(format!("The disk is almost full ({used_disk_space_percentage} % used)")));
        }

        if used_disk_space_percentage > 70 {
            return Ok(result.warning(format!("The disk getting full ({used_disk_space_percentage}% used)")));
        }

        Ok(result.ok(""))
    }
}

impl UsedDiskSpaceCheck {
    fn get_disk_usage_percentage(&self) -> Result<u64> {
        let total = fs2::total_space(".")?;
        let available = fs2::available_space(".")?;
        Ok((total - available) * 100 / total)
    }
}
```

## Lifecycle hooks

Register native event listeners for `events::CheckStarting`, `events::CheckEnded` and `integration::HealthChecked`. Starting and ended events fire only for checks that run. The ended event contains the finalized result, including a crashed status when a probe returns an error. The completed event fires after persistence and notifications for command, HTTP and direct runner invocations. A paused runner emits none of these events.

Custom checks can implement `Check::on_terminate`. Call `Health::terminate(request, response)` explicitly from an application lifecycle hook, passing JSON context that your checks understand. Laravel 0.1.0 has no automatic after-response termination callback; this package does not emulate one. Rust panics are not caught. Probe errors are reported through `laravel::report` without exposing their private details in public results.

## Adding a short summary

Optionally, you can add a short summary of what the check found, using the `short_summary` method.

```rust
use spatie_health::{Check, CheckResult, Context, Result};

struct UsedDiskSpaceCheck;

impl Check for UsedDiskSpaceCheck {
    fn default_name(&self) -> &'static str { "UsedDiskSpace" }

    fn run(&self, _ctx: &Context<'_>) -> Result<CheckResult> {
        let used_disk_space_percentage = self.get_disk_usage_percentage()?;

        let result = CheckResult::make();
        let result = result.short_summary(format!("{used_disk_space_percentage}%"));

        Ok(result)
    }
}

impl UsedDiskSpaceCheck {
    fn get_disk_usage_percentage(&self) -> Result<u64> {
        let total = fs2::total_space(".")?;
        let available = fs2::available_space(".")?;
        Ok((total - available) * 100 / total)
    }
}
```

This short summary will be written in [a result store](../storing-results/general.md). The summary can be used when displaying all the results on a dashboard.

## Adding meta information

You can add meta information to a result. This meta information will be written in [a result store](../storing-results/general.md). By adding meta information, external services like Oh Dear can display it in their notification, or you can keep a history of this meta information in your own database.

Meta information can be added to a check result by calling `meta` and passing it a JSON value.

```rust
use spatie_health::{Check, CheckResult, Context, Result};

struct UsedDiskSpaceCheck;

impl Check for UsedDiskSpaceCheck {
    fn default_name(&self) -> &'static str { "UsedDiskSpace" }

    fn run(&self, _ctx: &Context<'_>) -> Result<CheckResult> {
        let used_disk_space_percentage = self.get_disk_usage_percentage()?;

        let result = CheckResult::make();
        let result = result.meta(serde_json::json!({"used_disk_space": used_disk_space_percentage}));

        Ok(result)
    }
}

impl UsedDiskSpaceCheck {
    fn get_disk_usage_percentage(&self) -> Result<u64> {
        let total = fs2::total_space(".")?;
        let available = fs2::available_space(".")?;
        Ok((total - available) * 100 / total)
    }
}
```
