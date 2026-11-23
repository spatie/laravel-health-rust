---
title: On the CLI
weight: 3
---

To view the results of all checks, run:

```bash
cargo run --features standalone --bin rust-health -- health:list
```

To execute the checks first so you see fresh results, add `--fresh`.

```bash
cargo run --features standalone --bin rust-health -- health:list --fresh
```

With `--fresh`, you can also use `--do-not-store-results` and `--no-notification`. If results aren't stored, the list still shows the previous stored results.

```bash
cargo run --features standalone --bin rust-health -- health:list --fresh --do-not-store-results --no-notification
```

By default, the command returns a zero exit status even when a check is failing. Use `--fail-command-on-failing-check` to return a nonzero exit code instead.

```bash
cargo run --features standalone --bin rust-health -- health:list --fail-command-on-failing-check
```
