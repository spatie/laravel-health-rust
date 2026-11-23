---
title: Endpoints
weight: 5
---

The package offers a couple of endpoints that can be used to check the health of your application. Pass the endpoint, request and options to `web::handle` from your application's router.

## A beautiful status page

The `Endpoint::Dashboard` handler will display a beautiful page with all health check results. You can find more detailed information on this page [here](../viewing-results/on-a-webpage.md).

## Simple health check

The `Endpoint::Simple` handler will return either a status of `200` for a healthy application or `503` for an unhealthy one without exposing any sensitive information about your application.

This is particularly helpful when you want to check the readiness of a container or a pod as they infer this by the response's status code. Before the first run, the endpoint returns 503.

```rust
use spatie_health::web::{self, Endpoint, EndpointOptions};

let response = web::handle(Endpoint::Simple, &request, &EndpointOptions::default(), &mut health, &context)?;
```

## Detailed health check

Alternatively you can also register the `Endpoint::Json` handler, this one will give you a detailed view of all the checks that have been run with their status and meta data. This endpoint will also always return a status of `200` unless something really goes wrong.

If you don't want to expose this info, you can add authorization in your router or [require a secret token](../security/using-secret-token.md).

```rust
use spatie_health::web::{self, Endpoint, EndpointOptions};

let options = EndpointOptions {
    secret_token: Some(std::env::var("HEALTH_SECRET_TOKEN").unwrap_or_default()),
    ..EndpointOptions::default()
};
let response = web::handle(Endpoint::Json, &request, &options, &mut health, &context)?;
```
