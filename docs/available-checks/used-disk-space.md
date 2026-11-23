---
title: Used disk space
weight: 21
---

This check monitors the percentage of used disk space.

By default, this check will send:
- a warning when used disk space is above 70%
- a failure when used disk space is above 90%

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut health = Health::new();
health.checks([UsedDiskSpaceCheck::new().registered()])?;
# Ok::<(), spatie_health::Error>(())
```

### Customizing the thresholds

To customize the disk space percentages, set `warning_threshold` and `error_threshold`.

```rust
use spatie_health::checks::UsedDiskSpaceCheck;

let mut check = UsedDiskSpaceCheck::new();
check.warning_threshold = 60;
check.error_threshold = 80;
```
