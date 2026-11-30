---
title: Backups
weight: 2
---

Using a backup tool you can create backups of your application. The backups are stored as zip files in a directory.

The `BackupsCheck` will verify if your backups are up to date. It can check:
- if the youngest backup has been made before a certain date
- if the oldest backup was made after a certain date
- the number of backups
- the size of the backups

## Usage

Here's how you can register the check.

You can use `GlobBackups` to specify the directory where the backups are stored. It accepts a glob pattern.

```rust
use std::sync::Arc;
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let mut health = Health::new();
health.checks([
    BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip"))).registered(),
])?;
```

### Check the number of the backups

You can use `minimum_number` and `maximum_number` to check if the number of backups is within a certain range. You can specify a minimum and/or a maximum.

```rust
use std::sync::Arc;
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.minimum_number = Some(5);
check.maximum_number = Some(10);

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Check the age of the backups

You can use `youngest_newer_than` to check if the youngest backup is newer than a certain Unix timestamp.

Here's an example where we make sure the most recent backup is not older than 1 day.

```rust
use std::{sync::Arc, time::{SystemTime, UNIX_EPOCH}};
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.youngest_newer_than = Some(now - 86400);

let mut health = Health::new();
health.checks([check.registered()])?;
```

You can use `oldest_older_than` to check if the oldest backup is older than a certain Unix timestamp.

Here's an example where we make sure the oldest backup is older than 1 week.

```rust
use std::{sync::Arc, time::{SystemTime, UNIX_EPOCH}};
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.oldest_older_than = Some(now - 7 * 86400);

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Specify a minimum size

You can use `minimum_size_mb` to specify a minimum size for the backups. Only backups that are at least the specified size will be considered valid.

```rust
use std::sync::Arc;
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let mut check = BackupsCheck::new(Arc::new(GlobBackups::new("/path/to/backups/*.zip")));
check.minimum_size_mb = 20;

let mut health = Health::new();
health.checks([check.registered()])?;
```

### Check backups on external filesystems

Use `DiskBackups` for any named Laravel storage disk. It lists files directly in the selected directory, ignoring nested directories:

```rust
use std::sync::Arc;
use spatie_health::{Check, Health, checks::{BackupsCheck, DiskBackups}};

let mut health = Health::new();
health.checks([BackupsCheck::new(Arc::new(DiskBackups::new("local", "backups")?)).registered()])?;
```

`DiskBackups` and `GlobBackups` can parse modification times from filenames using `modified_format` and `timezone`. Otherwise they read filesystem metadata. Listing many remote files can be slow. You can limit the backup size rule to the first and last files with `only_check_size_on_first_and_last`. Applications can implement `BackupSource` for other diagnostic services.

For local filenames containing dates, set `GlobBackups::modified_format` using strftime tokens:

```rust
use std::sync::Arc;
use spatie_health::{Check, Health, checks::{BackupsCheck, GlobBackups}};

let mut source = GlobBackups::new("/path/to/backups/*.zip");
source.modified_format = Some("%Y-%m-%d_%H-%M-%S".into());
source.timezone = "Europe/Brussels".into();

let mut check = BackupsCheck::new(Arc::new(source));
check.minimum_size_mb = 20;
check.only_check_size_on_first_and_last = true;

let mut health = Health::new();
health.checks([check.registered()])?;
```

For files that contain more than just the date you can use a format like `backup_%Y%m%d_%H%M%S`, which would parse a file with the name `backup_20240101_120000.sql.zip`.
