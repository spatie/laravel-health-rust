---
title: Not storing results
weight: 4
---

If you only want to trigger the checks [by visiting the HTTP or JSON endpoints](../viewing-results/on-a-webpage.md#running-the-checks-before-rendering-the-page), you may opt not to store any results permanently.

You can configure the store like this:

```rust
use spatie_health::{Health, stores::InMemoryStore};

let mut health = Health::new();
health.stores.push(Box::<InMemoryStore>::default());
```

Results are kept only for the lifetime of this store. Use fresh endpoint requests to run checks before displaying them.
