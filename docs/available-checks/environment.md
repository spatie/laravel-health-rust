---
title: Environment
weight: 11
---

This check makes sure your application is running in the right environment. By default, it will fail when `app.env` is not `production`.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::EnvironmentCheck};

let mut health = Health::new();
health.checks([EnvironmentCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

### Customizing the environment

To customize the expected environment, call `expect_environment`.

```rust
use spatie_health::checks::EnvironmentCheck;

let check = EnvironmentCheck::new().expect_environment("staging");
```
