---
title: Backups
weight: 2
---

`BackupsCheck` verifies that your backups are up to date. It can check:
- the age of the youngest backup
- the age of the oldest backup
- the number of backups
- the size of the backups

## Usage

Use `GlobBackups` to specify where the backups are stored. It accepts a glob pattern.

```rust
use std::sync::Arc;
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let mut health = Health::new();
health.checks([
    BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip"))).registered(),
])?;
# Ok::<(), spatie_health::Error>(())
```

### Check the number of the backups

Set `minimum_number` and `maximum_number` to check that the number of backups is within a range.

```rust
# use std::sync::Arc;
# use spatie_health::checks::{BackupsCheck, GlobBackups};
let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.minimum_number = Some(5);
check.maximum_number = Some(10);
```

### Check the age of the backups

Set `youngest_newer_than` to require a backup newer than a given Unix timestamp. Set `oldest_older_than` to require a backup older than a given timestamp.

Here's how to require a backup from the past day and one older than a week.

```rust
# use std::sync::Arc;
# use spatie_health::checks::{BackupsCheck, GlobBackups};
use std::time::{SystemTime, UNIX_EPOCH};

let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.youngest_newer_than = Some(now - 86400);
check.oldest_older_than = Some(now - 7 * 86400);
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Specify a minimum size

Set `minimum_size_mb` to require at least one eligible backup of that size or larger.

```rust
# use std::sync::Arc;
# use spatie_health::checks::{BackupsCheck, GlobBackups};
let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.minimum_size_mb = 20;
```

### Check backups on external filesystems

Supply a `BackupSource` implementation to read backups from an external filesystem.

You can limit size validation to the first and last backup with `only_check_size_on_first_and_last`. For local filenames containing dates, set `GlobBackups::modified_format` using strftime tokens.

```rust
use spatie_health::checks::GlobBackups;

let mut source = GlobBackups::new("/path/to/backups/*.zip");
source.modified_format = Some("%Y-%m-%d_%H-%M-%S".into());
source.timezone = "Europe/Brussels".into();
```
