---
title: Security advisories
weight: 20
---

You can check whether the Rust packages installed in your project have known security vulnerabilities using Cargo audit.

## Installation

Install the audit command:

```bash
cargo install cargo-audit --locked
```

## Usage

Run the command from your application directory:

```bash
cargo audit --file Cargo.lock
```

The command fails when it finds a vulnerability. This is a build-time check, not a registered application health check.

### Ignoring packages

Review each advisory before configuring any exceptions in Cargo audit. See [PARITY.md](https://github.com/spatie/laravel-health-rust/blob/main/PARITY.md) for companion-package coverage.
