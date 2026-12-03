---
title: On a webpage
weight: 2
---

## Laravel dashboard

Register the package provider and mount the public `web::page` handler on an application-owned route. Protect the route with your application's authorization middleware. The provider does not expose a dashboard route automatically.

Enable an HTML view engine on your application's Laravel dependency:

```toml
laravel = { package = "laravel-rust", version = ">=0.1.0, <1.0", default-features = false, features = ["minijinja", "database-sqlite"] }
```

Choose your own database backend instead of SQLite when appropriate. Health does not enable MiniJinja in its production dependencies; JSON endpoints, probes and commands do not require a template engine. To use the bundled dashboard server, run `cargo run --features database-sqlite,laravel/minijinja --bin rust-health -- serve`.

The embedded `health::dashboard` template uses the application's engine and renders without the package source tree in release builds. Replace it with `resources/views/vendor/health/dashboard.html` in your application. The view receives these values:

- `application`: the configured application label.
- `theme`: `light` or `dark`.
- `heading` and `description`: the current status and last completion time, or the empty-state instructions.
- `results`: results sorted by label, with `name`, `label`, `status`, `shortSummary`, `notificationMessage` and `meta` fields.

The template engine escapes these values. Do not mark check messages as safe HTML. Endpoint secrets are not passed to the template.

The default template links to `vendor_asset("health", "dashboard.css")`, which includes a content hash for cache busting. Replace the stylesheet in `public/vendor/health/dashboard.css` to customize it without replacing the template. The package embeds its fallback stylesheet and needs no Node or Vite build.

For example, an application override can show just the status:

```html
<!doctype html>
<html lang="en">
<title>{{ application }} health</title>
<h1>{{ heading }}</h1>
<p>{{ description }}</p>
</html>
```

## Standalone rendering

`Endpoint::Dashboard` and `dashboard()` keep their self-contained HTML renderer for callers that do not use Laravel views. This renderer includes its CSS inline and does not load application view or asset overrides. Your router supplies the request and application context:

```rust
use spatie_health::web::{self, Endpoint, EndpointOptions};

let response = web::handle(Endpoint::Dashboard, &request, &EndpointOptions::default(), &mut health, &context)?;
```

There is also a dark mode available. You can enable dark mode by changing `theme` from `Theme::Light` to `Theme::Dark`.

```rust
use spatie_health::web::{EndpointOptions, Theme};

let options = EndpointOptions { theme: Theme::Dark, ..EndpointOptions::default() };
```

Set `EndpointOptions` in `with_config` to apply the theme to `web::page`.

<a id="running-the-checks-before-rendering-the-page"></a>

## Running the checks before rendering the page

If you want to run the checks in the same request, you can pass the `fresh` query parameter.

```text
https://example.com/health?fresh
```

The native `web::page` handler reads this parameter. For standalone rendering, set `Request::fresh` from the query parameter in your router.
