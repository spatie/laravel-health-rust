---
title: Via mail
weight: 2
---

When a check starts returning warnings or failures, you can get notified via mail.

To do this you must add a `MailChannel` to your notification channels and supply your application's mailer.

You can configure the to/from of the sent mails like this:

```rust
use spatie_health::{Health, notifications::MailChannel};

let mut health = Health::new();
health.notifications.channels.push(Box::new(MailChannel {
    mailer,
    to: vec!["your@example.com".into()],
    from: "Example <hello@example.com>".into(),
}));
```

Enable `service-clients` to use `adapters::SmtpMailer` with a configured `lettre::SmtpTransport`. Each email lists the selected checks with their status and message.
