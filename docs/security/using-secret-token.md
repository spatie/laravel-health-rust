---
title: Using Secret Token
weight: 1
---

To protect an endpoint from unwanted access, require a secret token in each request.

## Usage

Define the secret token in your environment:

```env
HEALTH_SECRET_TOKEN=your-secret-token
```

Set `secret_token` in the options passed to `web::handle`:

```rust,no_run
use spatie_health::web::EndpointOptions;

let options = EndpointOptions {
    secret_token: Some(std::env::var("HEALTH_SECRET_TOKEN")?),
    ..EndpointOptions::default()
};
# Ok::<(), Box<dyn std::error::Error>>(())
```

Add `X-Secret-Token` to the request headers:

```text
X-Secret-Token: your-secret-token
```

## Warning

A secret token is a simple way to protect an endpoint. Use HTTPS and consider your application's authentication middleware if you need more control over who can read the results.
