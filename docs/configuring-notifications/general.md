---
title: General
weight: 1
---

Whenever one of the checks fails, the package can send you a notification. A notification will be sent for all checks that send a message in [their result](../basic-usage/creating-custom-checks.md#creating-results).

Out of the box, the notification can be sent:

- via [mail](via-mail.md)
- via [Slack](via-slack.md)
- via [Microsoft Teams](via-teams.md)
- via [Oh Dear](via-oh-dear.md), which adds snoozing and channels such as Telegram, Discord and webhooks

## Throttling notifications

These notifications are throttled, so you don't get overwhelmed with notifications when something goes wrong. By default, you'll only get one notification per channel per hour.

You can customize the length of the throttling period using `notifications.throttle`.

```rust
use spatie_health::Health;

let mut health = Health::new();
health.notifications.throttle = std::time::Duration::from_secs(15 * 60);
```

## Only notify on failures

By default, notifications are sent for both `warning` and `failed` check results with messages. If you want to receive notifications only when checks have a `failed` status (ignoring warnings), you can enable `only_on_failure`:

```rust
use spatie_health::Health;

let mut health = Health::new();
health.notifications.enabled = true;
health.notifications.only_on_failure = true;
```
