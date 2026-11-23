---
title: Overview
weight: 1
---

Using this package you can register one or more checks to verify the health of your application.

These checks are available:

- [Application Cache](cache.md)
- [Backups](backups.md)
- [Cached config, routes, and events](cached-config-routes-and-events.md)
- [CPU load](cpu-load.md) (custom check)
- [Database Connection](db-connection.md)
- [Database Connection Count](db-connection-count.md)
- [Database Size](db-size-check.md)
- [Database Table Size](db-table-size-check.md)
- [Debug Mode](debug-mode.md)
- [Environment](environment.md)
- [Flare Error Count](flare-error-count.md)
- [Horizon](horizon.md)
- [Meilisearch](meilisearch.md)
- [Ping](ping.md)
- [Queue](queue.md)
- [Redis](redis.md)
- [Redis Memory Usage](redis-memory-usage.md)
- [Reverb](reverb.md)
- [Schedule](schedule.md)
- [Security advisories](security-advisories.md) (Cargo audit)
- [Used Disk Space](used-disk-space.md)

## Third party checks

If you have created [a custom check](../basic-usage/creating-custom-checks.md), consider packaging it up so others can make use of it too. Implement the `Check` trait and let applications register it alongside the built-in checks.
