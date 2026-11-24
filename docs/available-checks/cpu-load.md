---
title: CPU load
weight: 5
---

A CPU load check makes sure your system load isn't too high.

## Installation

There is no built-in CPU load check. Use your host's load metrics with [a custom check](../basic-usage/creating-custom-checks.md).

## Usage

Unix systems commonly report load averages for the last minute, 5 minutes and 15 minutes. Read the interval you want to monitor and return a warning or failure when it exceeds your threshold.

See [PARITY.md](https://github.com/spatie/laravel-health-rust/blob/main/PARITY.md) for companion-package coverage.
