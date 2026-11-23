---
title: Via Microsoft Teams
weight: 4
---

When a check starts returning warnings or failures, you can get notified in a Microsoft Teams channel. No extra packages are needed.

First, create a webhook in Teams. In the channel you want notifications in, open **Workflows** and pick the template **"Send webhook alerts to a channel"**. When you save the workflow, Teams shows a webhook URL. Copy it.

Set the trigger's authentication type to **Anyone**. This channel sends requests without a Microsoft Entra token, so tenant-restricted triggers are not supported. Treat the webhook URL as a secret: anyone with the URL can trigger the workflow.

Next, add a Teams webhook channel to your notifications.

```rust,no_run
use spatie_health::{Health, notifications::{WebhookChannel, WebhookKind}};

let mut health = Health::new();
health.notifications.channels.push(Box::new(WebhookChannel {
    kind: WebhookKind::Teams,
    url: std::env::var("HEALTH_TEAMS_WEBHOOK_URL")?,
    client: reqwest::blocking::Client::new(),
}));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Set `HEALTH_TEAMS_WEBHOOK_URL` to the URL you copied.

The notification is posted as an [Adaptive Card](https://adaptivecards.io). It lists every selected check with its status and message.

Legacy Office 365 connector ("Incoming Webhook") URLs are deprecated by Microsoft and are not supported.
