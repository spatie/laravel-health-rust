---
title: General
weight: 1
---

This package provides several ways of listing the latest check results.

- [on a webpage](on-a-webpage.md)
- [on the CLI](on-the-cli.md)
- [as JSON](as-json.md)

## Customizing the titles of the checks

Use `label` to customize the title shown on the health dashboard and Oh Dear's application health screen.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut health = Health::new();
health.checks([
    UsedDiskSpaceCheck::new().registered().label("Disk space on main disk"),
])?;
# Ok::<(), spatie_health::Error>(())
```
