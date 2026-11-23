# Monitor the health of your application

Using this package you can monitor the health of your application by registering one of [the available checks](docs/available-checks/overview.md).

Here's an example where we'll monitor used disk space.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut check = UsedDiskSpaceCheck::new();
check.warning_threshold = 70;
check.error_threshold = 90;

let mut health = Health::new();
health.checks([check.registered()])?;
# Ok::<(), spatie_health::Error>(())
```

When used disk space is over 70%, a warning notification can be sent. Above 90%, you'll get an error notification. Configure notifications via mail, Slack or Microsoft Teams, or let Oh Dear monitor your results.

The package can also display [an overview](docs/viewing-results/on-a-webpage.md) of all health check results.

## Documentation

Start with [installation & setup](docs/installation-setup.md), [register your first check](docs/basic-usage/registering-your-first-check.md), or [create a custom check](docs/basic-usage/creating-custom-checks.md).

See [PARITY.md](PARITY.md) for behavior and integration differences from the PHP package.

## Requirements

Rust 1.89 or newer, edition 2024. The bundled SQLite database needs a C compiler.

## Testing

Run `./scripts/check` for rustfmt, strict Clippy, tests, executable documentation and rustdoc.

Run `cargo audit --file Cargo.lock` to check dependencies for known vulnerabilities.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for recent changes.

## License

The MIT License. See [LICENSE.md](LICENSE.md) for more information.
