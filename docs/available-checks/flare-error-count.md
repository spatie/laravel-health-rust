---
title: Flare error count
weight: 12
---

This check monitors the amount of errors and exceptions your application throws. You'll need an account on [Flare](https://flareapp.io).

By default, this check will send:
- a warning when more than 500 errors were reported in the past 60 minutes
- a failure when more than 1000 errors were reported in the past 60 minutes

## Usage

To start using this check, you need a Flare API token and project id. Check the [Flare docs](https://flareapp.io/docs) to get these values.

```rust,no_run
use spatie_health::checks::FlareErrorOccurrenceCountCheck;

let token = std::env::var("FLARE_API_TOKEN")?;
let check = FlareErrorOccurrenceCountCheck::new(123, token);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Customizing the amount of errors

To customize the amount of errors that triggers a warning or failure, set `warning_threshold` and `error_threshold`.

```rust
use spatie_health::checks::FlareErrorOccurrenceCountCheck;

let mut check = FlareErrorOccurrenceCountCheck::new(123, "example-token");
check.warning_threshold = 20;
check.error_threshold = 50;
```
