---
title: Used disk space
weight: 21
---

This check will monitor the percentage of used disk space.

By default, this check will send:
- a warning when the used disk space is above 70%
- a failure when the used disk space is above 90%

## Usage

Here's how you can register the check.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut health = Health::new();
health.checks([UsedDiskSpaceCheck::new().registered()])?;
```

### Customizing the thresholds

Chain threshold setters and select a path on the filesystem to monitor:

```rust
use spatie_health::checks::UsedDiskSpaceCheck;

let check = UsedDiskSpaceCheck::new()
    .filesystem_name(".")
    .warn_when_used_space_is_above_percentage(60)
    .fail_when_used_space_is_above_percentage(80);
```
