---
title: Via Slack
weight: 2
---

When a check starts returning warnings or failures, you can get notified via Slack.

Set the `HEALTH_SLACK_WEBHOOK_URL` environment variable with a valid Slack webhook URL. You can learn how to get a webhook URL [in the Slack API docs](https://api.slack.com/messaging/webhooks).

Next, add a Slack webhook channel to your notifications.

```rust
use spatie_health::{Health, notifications::{WebhookChannel, WebhookKind}};

let mut health = Health::new();
health.notifications.channels.push(Box::new(WebhookChannel {
    kind: WebhookKind::Slack,
    url: std::env::var("HEALTH_SLACK_WEBHOOK_URL").unwrap_or_default(),
    client: reqwest::blocking::Client::new(),
}));
```

Set `HEALTH_SLACK_WEBHOOK_URL` to the URL you copied. The notification uses the webhook's default channel and sender.
