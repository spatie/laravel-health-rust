---
title: Manually running checks
weight: 4
---

All due checks will run automatically when `health:check` executes. If you followed [the installation instructions](../installation-setup.md), you have already scheduled that command to execute every minute.

You can also decide to manually run the command with:

```bash
cargo run --features standalone --bin rust-health -- health:check
```

Using the command like that will also store results and send notifications. Use one or more of the options below to avoid that.

## Fail the command when a check fails

By default, `health:check` will always return a successful exit code (`0`). When you pass `--fail-command-on-failing-check`, the exit code of the command will be non-successful (`1`) when one of the checks produces a warning, failure or crash.

```bash
cargo run --features standalone --bin rust-health -- health:check --fail-command-on-failing-check
```

## Avoid sending notifications

The `health:check` command will send a notification when one of the checks fails. If you want to avoid sending a notification, you can pass the `--no-notification` option.

```bash
cargo run --features standalone --bin rust-health -- health:check --no-notification
```

## Avoid storing results

If you've configured [a result store](../storing-results/general.md), then `health:check` will store the results. If you want to avoid storing results for a manual run, you can use the `--do-not-store-results` option.

```bash
cargo run --features standalone --bin rust-health -- health:check --do-not-store-results
```
