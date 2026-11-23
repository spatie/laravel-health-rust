---
title: As JSON
weight: 2
---

When using `JsonFileStore`, the latest check results are written to a JSON file.

```rust
use spatie_health::{Health, stores::JsonFileStore};

let mut health = Health::new();
health.stores.push(Box::new(JsonFileStore("health.json".into())));
```

Use `DiskStore` to write to a configured filesystem disk instead.

```rust,no_run
use spatie_health::{contracts::Disk, stores::DiskStore};

fn store(disk: Box<dyn Disk>) -> DiskStore {
    DiskStore { disk, path: "health.json".into() }
}
```

An external disk lets you read the latest results even if your application goes down. External monitoring should also check whether `finishedAt` is still being updated.

You can parse this file to get detailed information about the checks. The JSON contains two top-level properties:

- `finishedAt`: the Unix timestamp when the checks finished running
- `checkResults`: the results of all checks

```json
{
    "finishedAt": 1735734312,
    "checkResults": [
        {
            "name": "UsedDiskSpace",
            "label": "UsedDiskSpace",
            "notificationMessage": "The disk is getting full (75% used)",
            "shortSummary": "75%",
            "status": "warning",
            "meta": {"disk_space_used_percentage": 75}
        }
    ]
}
```
