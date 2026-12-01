---
title: Cached config, routes, and events
weight: 4
---

- Laravel 0.1.0 does not expose configuration, route or event cache state.
- Do not register `OptimizedAppCheck`: it returns an error, which the runner records as `crashed`.
- Use [custom checks](../basic-usage/creating-custom-checks.md) for deployment artifacts your application can actually inspect.
