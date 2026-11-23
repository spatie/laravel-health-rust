---
title: As JSON
weight: 4
---

The package contains an `Endpoint::Json` handler that can be used to render the latest results of all checks as JSON. Simply call that handler in your routes on any URL you desire. Your router supplies the `request` and application `context`.

```rust
use spatie_health::web::{self, Endpoint, EndpointOptions};

let response = web::handle(Endpoint::Json, &request, &EndpointOptions::default(), &mut health, &context)?;
```

If you don't want these results to be public, be sure to take care of authorization yourself.

## Running the checks

If you want to run the checks in the same request, you can pass the `fresh` query parameter.

```text
https://example.com/health?fresh
```

Set `Request::fresh` from that query parameter in your router. This way you'll see the latest results in the JSON.

## Status codes

By default, a 200 response will be returned regardless of the results. You can change the status code that will be returned if a check fails using `EndpointOptions::failure_status`.
