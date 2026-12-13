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

## Settings

| Variable | Default | Purpose |
| --- | --- | --- |
| `GRAPHIQL_ENABLED` | `true` | Register the route. |
| `GRAPHIQL_PATH` | `/graphiql` | The URI the interface is served at. |
| `GRAPHIQL_ENDPOINT` | `/graphql` | The GraphQL endpoint the page calls. |
| `GRAPHIQL_SUBSCRIPTION_ENDPOINT` | unset | The WebSocket endpoint for subscriptions. |

Application configuration runs after the package defaults, so single fields can be changed in
code:

```rust
# use laravel::Application;
# use laravel_graphiql::GraphiQLConfig;
# Application::configure()
.with_config(|config, _| {
    config.section_mut::<GraphiQLConfig>().endpoint = "/api/graphql".to_owned();
})
# ;
```

The endpoint defaults to `/graphql`, which matches laravel-lighthouse. The routes are registered
outside the `web` and `api` groups, so they use no session and no CSRF token.

## Several interfaces

Add a route per interface in `with_config`; each has its own GraphQL endpoint:

```rust
# #[tokio::main]
# async fn main() {
use laravel::{Application, config::Env};
use laravel_graphiql::{GraphiQLConfig, GraphiQLRoute, GraphiQLServiceProvider};

let app = Application::configure()
    .replace_env(Env::default())
    .with_config(|config, _| {
        config.section_mut::<GraphiQLConfig>().routes.push(
            GraphiQLRoute::new("/admin/graphiql", "/admin/graphql"),
        );
    })
    .with_providers(|providers| {
        providers.add(GraphiQLServiceProvider);
    })
    .create();

# let _ = app;
# }
```

A route whose path matches the environment one replaces it. `GraphiQLRoute::new(..)
.subscription_endpoint(..)` sets the WebSocket endpoint of one interface.

## Replacing the view

The page is embedded under the `graphiql` view namespace. Place a replacement at
`resources/views/vendor/graphiql/index.html` in the application; Laravel checks it before the
package's copy.

The view receives `url` and `subscription_url` as complete JavaScript string literals, with
quotes and escaping included, so print them with the `safe` filter. The CDN URLs `react_js`,
`react_dom_js`, `graphiql_css`, `explorer_css`, `favicon`, `graphiql_js` and `explorer_js` are
available under the same names.
