---
title: On a webpage
weight: 2
---

The package contains an `Endpoint::Dashboard` handler that can be used to render the latest results of all checks. Simply call that handler in your routes on any URL you desire. Your router supplies the `request` and application `context`.

```rust
use spatie_health::web::{self, Endpoint, EndpointOptions};

let response = web::handle(Endpoint::Dashboard, &request, &EndpointOptions::default(), &mut health, &context)?;
```

There is also a dark mode available. You can enable dark mode by changing `theme` from `Theme::Light` to `Theme::Dark`.

```rust
use spatie_health::web::{EndpointOptions, Theme};

let options = EndpointOptions { theme: Theme::Dark, ..EndpointOptions::default() };
```

If you don't want these results to be public, be sure to take care of authorization yourself.

<a id="running-the-checks-before-rendering-the-page"></a>

## Running the checks before rendering the page

If you want to run the checks in the same request, you can pass the `fresh` query parameter.

```text
https://example.com/health?fresh
```

Set `Request::fresh` from that query parameter in your router. This way you'll see the fresh results in the browser.
