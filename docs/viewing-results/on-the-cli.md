---
title: On the CLI
weight: 3
---

To view the results of all checks, you can run this command:

```bash
cargo run --features standalone --bin rust-health -- health:list
```

If you want to first execute all the checks, so you'll see fresh results, add the `fresh` option.

```bash
cargo run --features standalone --bin rust-health -- health:list --fresh
```

When using the `fresh` option, you can also use the `do-not-store-results` and `no-notification` options, to avoid storing results and avoid sending a notification. If results aren't stored, the list still shows the previous stored results.

```bash
cargo run --features standalone --bin rust-health -- health:list --fresh --do-not-store-results --no-notification
```

By default, if some check is failing, this command will return a zero exit status. If you want it to return a non-zero exit code, just use the `--fail-command-on-failing-check` option.

```bash
cargo run --features standalone --bin rust-health -- health:list --fail-command-on-failing-check
```
