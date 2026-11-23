---
title: Manually running checks
weight: 4
---

All due checks run when `health:check` executes. If you followed [the installation instructions](../installation-setup.md), you have already scheduled that command to execute every minute.

You can also run the command manually:

```bash
cargo run --features standalone --bin rust-health -- health:check
```

This also stores results and sends notifications. Use one or more of the options below to avoid that.

## Fail the command when a check fails

By default, the command returns a successful exit code (0). Pass `--fail-command-on-failing-check` to return 1 when a check produces a warning, failure or crash.

```bash
cargo run --features standalone --bin rust-health -- health:check --fail-command-on-failing-check
```

## Avoid sending notifications

Pass `--no-notification` to avoid sending notifications for a manual run.

```bash
cargo run --features standalone --bin rust-health -- health:check --no-notification
```

## Avoid storing results

If you've configured [a result store](../storing-results/general.md), the command stores the results. Pass `--do-not-store-results` to avoid this.

```bash
cargo run --features standalone --bin rust-health -- health:check --do-not-store-results
```
