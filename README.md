# Check the health of your Laravel app

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-health-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-health-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

Using this package you can monitor the health of your application by registering one of [the available checks](docs/available-checks/overview.md).

## Support us

[<img src="https://spatie.be/github-ad-image/spatie-health.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/spatie-health)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

1. Install Rust 1.99 or newer and a C compiler for SQLite.
2. Add a local path dependency. This package is not published on crates.io.

```toml
[dependencies]
spatie-laravel-health = { path = "../laravel-health-rust" }
```

3. Register `integration::service_provider(factory)` on your `laravel::Application`. The package uses `laravel-rust` 0.1.0 and package-tools for provider setup.
4. Supply a `HealthFactory` that builds checks with `Health::configured()` to load typed settings, stores and notification channels. Use `Health::new()` when configuring everything explicitly.
5. Register routes and scheduled commands in your application. The [working application example](examples/framework.rs) runs a health command through Laravel. The sample `rust-health` binary uses Laravel's console and HTTP server.

The package includes:

- Application, database, Redis, filesystem, HTTP and queue checks, with custom checks, cron schedules, conditions and failure grace periods.
- Six native console commands, scheduler registration and configurable native heartbeat jobs.
- Native model history with retention and custom model support, named cache stores and storage disks.
- Native check lifecycle events, mail notifications, Slack and Microsoft Teams webhooks.
- Protected JSON, simple, dashboard and Oh Dear routes.

Health probes are synchronous. Commands and routes use `laravel::task::spawn_blocking`, which carries the application scope and works with the native test runtime. Direct async callers can use `integration::run` or `integration::blocking`. Framework services still own caching, persistence, queue execution and event delivery.

## Usage

Here's an example where we'll monitor used disk space.

```rust
use spatie_health::{Check, Health, checks::UsedDiskSpaceCheck};

let mut health = Health::new();
health.checks([
    UsedDiskSpaceCheck::new()
        .warn_when_used_space_is_above_percentage(70)
        .fail_when_used_space_is_above_percentage(90)
        .registered(),
])?;
```

When used disk space is over 70%, a warning notification can be sent. Above 90%, you'll get an error notification. Configure notifications via mail, Slack or Microsoft Teams, or let Oh Dear monitor your results.

The package can also display [an overview](docs/viewing-results/on-a-webpage.md) of all health check results.

- [Install and configure the provider](docs/installation-setup.md).
- [Register checks, conditions and schedules](docs/basic-usage/registering-your-first-check.md).
- [Create custom checks and handle errors](docs/basic-usage/creating-custom-checks.md).
- [Store results with a custom model](docs/storing-results/in-the-database.md).
- [Configure heartbeat jobs](docs/available-checks/queue.md).
- [Test with Laravel's native fakes](docs/testing.md).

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
