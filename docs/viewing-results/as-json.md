---
title: As JSON
weight: 4
---

Use `Endpoint::Json` to render the latest results of all checks as JSON. Call `web::handle` from your router on any URL you choose.

```rust,no_run
use spatie_health::{Context, Health, web::{self, Endpoint, EndpointOptions, Request, Response}};

fn results(health: &mut Health, context: &Context<'_>, request: &Request) -> spatie_health::Result<Response> {
    web::handle(Endpoint::Json, request, &EndpointOptions::default(), health, context)
}
```

If you don't want these results to be public, take care of authorization yourself.

## Running the checks

To run the checks in the same request, pass the `fresh` query parameter.

```text
https://example.com/health?fresh
```

Set `Request::fresh` from that query parameter in your router. This way you'll see the latest results in the JSON.

## Status codes

By default, a 200 response is returned regardless of the results. Set `EndpointOptions::failure_status` to change the status code returned when a check is unhealthy.
