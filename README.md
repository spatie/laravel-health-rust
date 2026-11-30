# Check the health of your Laravel app

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-health-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-health-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

Using this package you can monitor the health of your application by registering one of [the available checks](docs/available-checks/overview.md).

## Support us

[<img src="https://spatie.be/github-ad-image/spatie-health.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/spatie-health)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer, edition 2024, and a C compiler for SQLite. This private package is not published on crates.io. Use a local path dependency:

```toml
[dependencies]
spatie-laravel-health = { path = "../laravel-health-rust" }
```

The package uses the published `laravel-rust` 0.1.0 framework. There is no bundled substitute framework. Keep this repository and its documentation private.

Register `integration::service_provider(factory)` on `laravel::Application`, supplying a `HealthFactory` that builds your checks and stores. The [working application example](examples/framework.rs) runs a health command through Laravel. The sample `rust-health` binary uses Laravel's console and HTTP server.

Commands, heartbeat jobs and scheduling use Laravel's own services. `DatabaseStore` uses a real SQLite connection, `CacheStore` uses a Laravel cache repository, and `notifications::LaravelMailer` sends through Laravel's notification mail channel. Mount `web::simple`, `web::json`, `web::page` or `web::oh_dear` on your routes. Set endpoint options with `config.set(web::EndpointOptions { .. })`.

Health probes remain synchronous because several inspect filesystems or use blocking network clients. Framework commands and routes run them in `tokio::task::block_in_place` on a multithread runtime. If you call `Health::run` directly, use the same boundary inside an application scope. `integration::Cache` only bridges synchronous probes to a real async Laravel repository; it implements no storage or expiry logic.

## Usage

Here's an example where we'll monitor used disk space.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut check = UsedDiskSpaceCheck::new();
check.warning_threshold = 70;
check.error_threshold = 90;

let mut health = Health::new();
health.checks([check.registered()])?;
```

When used disk space is over 70%, a warning notification can be sent. Above 90%, you'll get an error notification. Configure notifications via mail, Slack or Microsoft Teams, or let Oh Dear monitor your results.

The package can also display [an overview](docs/viewing-results/on-a-webpage.md) of all health check results.

Start with [installation & setup](docs/installation-setup.md), [register your first check](docs/basic-usage/registering-your-first-check.md), or [create a custom check](docs/basic-usage/creating-custom-checks.md).

See [PARITY.md](PARITY.md) for behavior and integration differences from the PHP package.

## Testing

Run `./scripts/check` for rustfmt, strict Clippy, tests, executable documentation and rustdoc.

Run `cargo audit --file Cargo.lock` to check dependencies for known vulnerabilities.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for recent changes.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-health-rust/graphs/contributors)

## License

The MIT License. See [LICENSE.md](LICENSE.md) for more information.
