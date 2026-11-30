---
title: On the CLI
weight: 3
---

To view the results of all checks, you can run this command:

```bash
cargo run --bin rust-health -- health:list
```

If you want to first execute all the checks, so you'll see fresh results, add the `fresh` option.

```bash
cargo run --bin rust-health -- health:list --fresh
```

When using the `fresh` option, you can also use `do-not-store-results` and `no-notification`. The list shows the fresh results even when they are not stored; a later non-fresh list still shows the previous stored snapshot.

```bash
cargo run --bin rust-health -- health:list --fresh --do-not-store-results --no-notification
```

By default, if some check is failing, this command will return a zero exit status. If you want it to return a non-zero exit code, just use the `--fail-command-on-failing-check` option.

```bash
cargo run --bin rust-health -- health:list --fail-command-on-failing-check
```
