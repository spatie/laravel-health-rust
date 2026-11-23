---
title: General
weight: 1
---

This package provides several ways of listing the latest check results.

- [on a webpage](on-a-webpage.md)
- [on the CLI](on-the-cli.md)
- [as JSON](as-json.md)

## Customizing the titles of the checks

You can use the `label` function to customize the title that is shown on the health dashboard, and on the Oh Dear application health screen.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut health = Health::new();
health.checks([
    UsedDiskSpaceCheck::new().registered().label("Disk space on main disk"),
])?;
```
