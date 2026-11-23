---
title: Debug mode
weight: 10
---

This check makes sure debug mode is set to `false`. It will fail when `app.debug` is `true`.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::DebugModeCheck};

let mut health = Health::new();
health.checks([DebugModeCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```
