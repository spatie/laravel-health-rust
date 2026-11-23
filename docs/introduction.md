---
title: Introduction
weight: 1
---

Using this package you can monitor the health of your application by registering one of [the available checks](available-checks/overview.md).

Here's an example where we'll monitor used disk space.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut check = UsedDiskSpaceCheck::new();
check.warning_threshold = 70;
check.error_threshold = 90;

let mut health = Health::new();
health.checks([check.registered()])?;
```

When the used disk space is over 70%, then a notification with a warning will be sent. If it's above 90%, you'll get an error notification. Out of the box, the package can notify you via mail, Slack and Microsoft Teams.

You'll find a [list of available checks](available-checks/overview.md) here. Need a custom check? No problem, you [can create your own check](basic-usage/creating-custom-checks.md) in no time.

The package can also display [a beautiful overview](viewing-results/on-a-webpage.md) of all health check results.
