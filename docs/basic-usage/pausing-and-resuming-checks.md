---
title: Pausing and resuming checks
weight: 5
---

You might want to temporarily pause checks to avoid unnecessary alerts during deployments or maintenance.

## Pause Checks

By default, checks will be paused for 300 seconds (5 minutes).

```bash
cargo run --features standalone --bin rust-health -- health:pause
```

You can also specify a custom duration in seconds.

```bash
cargo run --features standalone --bin rust-health -- health:pause 60
```

During the pause period, checks will not run and no alerts will be triggered.

## Resume Checks

You can resume checks before the pause duration ends:

```bash
cargo run --features standalone --bin rust-health -- health:resume
```
