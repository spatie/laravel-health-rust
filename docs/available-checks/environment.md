---
title: Environment
weight: 11
---

This check will make sure your application is running in the right environment. By default, this check will fail when the environment is not equal to `production`.

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::EnvironmentCheck};

let mut health = Health::new();
health.checks([EnvironmentCheck::new().registered()])?;
```

### Customizing the environment

To customize the expected environment, call `expect_environment`.

```rust
use spatie_health::checks::EnvironmentCheck;

let check = EnvironmentCheck::new().expect_environment("staging");
```
