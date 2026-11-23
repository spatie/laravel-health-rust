---
title: Via mail
weight: 2
---

When a check starts returning warnings or failures, you can get notified via mail.

Add a `MailChannel` to your notification channels. Configure its sender and recipients, and supply your mailer.

```rust,no_run
use spatie_health::{Health, notifications::{MailChannel, Mailer}};

fn configure(health: &mut Health, mailer: std::sync::Arc<dyn Mailer>) {
    health.notifications.channels.push(Box::new(MailChannel {
        mailer,
        from: "Example <hello@example.com>".into(),
        to: vec!["your@example.com".into()],
    }));
}
```

Enable `service-clients` to use `adapters::SmtpMailer` with a configured `lettre::SmtpTransport`. Each email lists the selected checks with their status and message.
