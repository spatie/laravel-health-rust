---
title: Via mail
weight: 2
---

When a check starts returning warnings or failures, you can get notified via mail.

Set `HEALTH_TO_ADDRESS` to comma-separated recipients and build the runner with `Health::configured()`. The provider reads `MAIL_FROM_ADDRESS` and `MAIL_FROM_NAME` for the sender. To configure a channel manually, add a `MailChannel` and supply your application's mailer.

You can configure the to/from of the sent mails like this:

```rust
use spatie_health::{Health, notifications::{MailChannel, LaravelMailer}};

let mut health = Health::new();
health.notifications.channels.push(Box::new(MailChannel {
    mailer: std::sync::Arc::new(LaravelMailer),
    to: vec!["your@example.com".into()],
    from: "hello@example.com".into(),
}));
```

Laravel's notification system sends these plain-text messages through its configured mailer. Version 0.1.0 supports log, Resend and SES, but no SMTP transport. The default log mailer sends no external mail. For an existing SMTP service, the optional `service-clients` feature retains an explicit `adapters::SmtpMailer` using `lettre`; it is not presented as a Laravel mail transport. Each email lists the selected checks with their status and message.
