---
title: Via Oh Dear
weight: 5
---

In certain scenarios, your application can be in such a bad state that it can't send any notifications anymore. A possible solution is to let Oh Dear monitor your checks, and let that service send notifications for you.

Using Oh Dear unlocks some more options: you'll be able to snooze notifications, and there are more delivery channels such as Telegram, Discord, MS Teams, Webhooks and more.

Using this package, you can register a protected endpoint where the application health check of Oh Dear can read the latest results of the health checks.

## Adding a health check endpoint to your app

Oh Dear will send an HTTP request to your application to a specific endpoint to get health checks. Your application should respond with JSON containing the result of health checks.

Mount `spatie_health::web::oh_dear` on a Laravel route and set `EndpointOptions` in `.with_config(...)` using `config.set(options)`. Configure the secret from Oh Dear's application health settings.

```rust
use spatie_health::web::EndpointOptions;

let options = EndpointOptions {
    oh_dear_secret: Some(std::env::var("OH_DEAR_HEALTH_CHECK_SECRET").unwrap_or_default()),
    always_send_fresh_results: true,
    ..EndpointOptions::default()
};
```

Requests must include the `oh-dear-health-check-secret` header. The sample Laravel application serves this endpoint at `/oh-dear-health-check-results`.

## Adding health checks

Now that you have registered an endpoint, let's add some checks to your app. To learn how to do this, head over to the [Registering your first check page](../basic-usage/registering-your-first-check.md).

## Configuring the health check at Oh Dear

In the application health check settings screen of a site at Oh Dear, you should fill in the URL and secret that you specified in your application.

## Avoid stored results and sending notifications locally

Oh Dear will notify you when something goes wrong with one of your health checks, so you can safely disable the notifications sent by the package itself.

You can set `notifications.enabled` to `false`.

```rust
use spatie_health::Health;

let mut health = Health::new();
health.notifications.enabled = false;
```

If you don't want to keep health results in your local application, use the `InMemoryStore`.

```rust
use spatie_health::{Health, stores::InMemoryStore};

let mut health = Health::new();
health.stores.push(Box::<InMemoryStore>::default());
```

Keep `always_send_fresh_results` enabled so Oh Dear gets current results.
