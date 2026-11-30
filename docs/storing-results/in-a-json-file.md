---
title: As JSON
weight: 2
---

When using the `JsonFileStore` result store the latest check results will be written to a JSON file.

```rust
use spatie_health::{Health, stores::JsonFileStore};

let mut health = Health::new();
health.stores.push(Box::new(JsonFileStore("health.json".into())));
```

Use `DiskStore` to write to a configured filesystem disk instead.

```rust
use spatie_health::{Health, stores::DiskStore};

let mut health = Health::new();
health.stores.push(Box::new(DiskStore {
    disk: laravel::storage::default_disk()?,
    path: "health.json".into(),
    runtime: tokio::runtime::Handle::current(),
}));
```

You can use any of the disks you configured in your application. Using an external disk, like S3, has the benefit that, should your application go down, you can still see the latest results via an S3 URL. In case your app is fully down, external services monitoring your health file should notice that the `finishedAt` key in the contents will not be updated anymore.

You can parse this file to get detailed information of how the checks have run. This can be used as the basis for a dashboard, or you could let an external service monitor the contents of this file. The JSON contains two top level properties:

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
