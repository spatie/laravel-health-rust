---
title: General
weight: 1
---

Whenever a check fails, the package can send you a notification. Notifications select checks that send a message in [their result](../basic-usage/creating-custom-checks.md#creating-results).

Out of the box, notifications can be sent:

- via [mail](via-mail.md)
- via [Slack](via-slack.md)
- via [Microsoft Teams](via-teams.md)
- via [Oh Dear](via-oh-dear.md), which adds snoozing and channels such as Telegram, Discord and webhooks

## Throttling notifications

Notifications are throttled so you don't get overwhelmed when something goes wrong. By default, you'll only get one notification per channel per hour.

Set `throttle` to customize this period.

```rust
use spatie_health::Health;

let mut health = Health::new();
health.notifications.throttle = std::time::Duration::from_secs(15 * 60);
```

## Only notify on failures

By default, results with messages are included in notifications. Set `only_on_failure` to include only results with a `failed` status, ignoring warnings.

```rust
use spatie_health::Health;

let mut health = Health::new();
health.notifications.only_on_failure = true;
```
