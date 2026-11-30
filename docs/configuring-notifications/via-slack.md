---
title: Via Slack
weight: 2
---

When a check starts returning warnings or failures, you can get notified via Slack.

Set the `HEALTH_SLACK_WEBHOOK_URL` environment variable with a valid Slack webhook URL. You can learn how to get a webhook URL [in the Slack API docs](https://api.slack.com/messaging/webhooks).

`Health::configured()` adds the channel when the provider reads that variable. For manual configuration:

```rust
use spatie_health::{Health, notifications::{WebhookChannel, WebhookKind}};

let mut health = Health::new();
let mut channel = WebhookChannel::new(WebhookKind::Slack, "https://hooks.slack.com/services/example");
channel.slack.channel = Some("#operations".into());
channel.slack.username = Some("Health monitor".into());
channel.slack.icon = Some(":heart:".into());
health.notifications.channels.push(Box::new(channel));
```

Omit the overrides to use the webhook's channel and sender. `HealthConfig::slack` accepts the same settings. An icon beginning with `:` becomes an emoji; other icons are sent as URLs. Slack apps may restrict channel or sender overrides.
