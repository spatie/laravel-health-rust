---
title: Via Oh Dear
weight: 5
---

Your application can be in such a bad state that it can't send notifications anymore. A possible solution is to let Oh Dear monitor your checks and send notifications for you.

Using Oh Dear unlocks more options: you can snooze notifications and use channels such as Telegram, Discord, Microsoft Teams and webhooks.

You can register a protected endpoint where Oh Dear's application health check can read the latest results.

## Adding a health check endpoint to your app

Oh Dear sends an HTTP request to your application. Your application should respond with JSON containing the health check results.

Use `Endpoint::OhDear` in your router and configure the secret from Oh Dear's application health settings.

```rust,no_run
use spatie_health::web::EndpointOptions;

let options = EndpointOptions {
    oh_dear_secret: Some(std::env::var("OH_DEAR_HEALTH_CHECK_SECRET")?),
    always_send_fresh_results: true,
    ..EndpointOptions::default()
};
# Ok::<(), Box<dyn std::error::Error>>(())
```

Requests must include the `oh-dear-health-check-secret` header. The standalone HTTP host serves this endpoint at `/oh-dear-health-check-results`.

## Adding health checks

Now that you have registered an endpoint, [add some checks to your app](../basic-usage/registering-your-first-check.md).

## Configuring the health check at Oh Dear

In the application health check settings for your site at Oh Dear, fill in the URL and secret you configured in your application.

## Avoid stored results and sending notifications locally

Oh Dear notifies you when something goes wrong, so you can disable the notifications sent by the package itself.

```rust
use spatie_health::{Health, stores::InMemoryStore};

let mut health = Health::new();
health.notifications.enabled = false;
health.stores.push(Box::<InMemoryStore>::default());
```

Use `InMemoryStore` if you don't want results to persist beyond the current instance. Keep `always_send_fresh_results` enabled so Oh Dear gets current results.
