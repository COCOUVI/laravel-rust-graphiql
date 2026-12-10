---
title: Usage
weight: 4
---

Register the provider in the application's configuration:

```rust
# #[tokio::main]
# async fn main() {
use laravel::{Application, config::Env};
use laravel_graphiql::GraphiQLServiceProvider;

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(GraphiQLServiceProvider);
    })
    .create();

# let _ = app;
# }
```

`replace_env(Env::default())` isolates the example from local environment files. A real
application can use its normal environment loading.

The endpoint the page calls defaults to `/graphql`, which matches laravel-lighthouse. The route
is registered outside the `web` and `api` groups, so it uses no session and no CSRF token, as the
PHP package does by default.
