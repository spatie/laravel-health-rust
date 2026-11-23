---
title: On a webpage
weight: 2
---

Use `Endpoint::Dashboard` to render the latest results of all checks. Call `web::handle` from your router on any URL you choose.

```rust,no_run
use spatie_health::{Context, Health, web::{self, Endpoint, EndpointOptions, Request, Response}};

fn dashboard(health: &mut Health, context: &Context<'_>, request: &Request) -> spatie_health::Result<Response> {
    web::handle(Endpoint::Dashboard, request, &EndpointOptions::default(), health, context)
}
```

There is also a dark mode available. Set `theme` to `Theme::Dark` to enable it.

```rust
use spatie_health::web::{EndpointOptions, Theme};

let options = EndpointOptions { theme: Theme::Dark, ..EndpointOptions::default() };
```

If you don't want these results to be public, take care of authorization in your application.

## Running the checks before rendering the page

To run the checks in the same request, pass the `fresh` query parameter.

```text
https://example.com/health?fresh
```

Set `Request::fresh` from that query parameter in your router. This way you'll see fresh results in the browser.
