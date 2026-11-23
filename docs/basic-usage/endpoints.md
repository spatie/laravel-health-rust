---
title: Endpoints
weight: 5
---

The package offers a couple of endpoints to check the health of your application. Pass the endpoint, request and options to `web::handle` from your application's router.

## A beautiful status page

`Endpoint::Dashboard` displays a page with all health check results. Find more information [here](../viewing-results/on-a-webpage.md).

## Simple health check

`Endpoint::Simple` returns a status of 200 for a healthy application or 503 for an unhealthy one, without exposing detailed results.

This is helpful for checking the readiness of a container or pod. Before the first run, the endpoint returns 503.

## Detailed health check

`Endpoint::Json` gives you a detailed view of all checks with their status and meta data. By default, it returns 200 regardless of the check results.

If you don't want to expose this information, add authorization in your router or [require a secret token](../security/using-secret-token.md).

```rust
use spatie_health::web::EndpointOptions;

let options = EndpointOptions { failure_status: 503, ..EndpointOptions::default() };
```
