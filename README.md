# Laravel GraphiQL

Serve the [GraphiQL](https://github.com/graphql/graphiql) in-browser IDE from a Laravel Rust
application.

The package does not contain a GraphQL server. It points the interface at the endpoint the
application already serves, usually
[laravel-lighthouse](https://github.com/ozkanozcan/laravel-lighthouse-rust) on `/graphql`.

This is a community package, not an official Laravel package. It is a port of
[mll-lab/laravel-graphiql](https://github.com/mll-lab/laravel-graphiql), which is licensed under
the MIT License. See [NOTICE](https://github.com/COCOUVI/laravel-rust-graphiql/blob/main/NOTICE)
for details.

## Installation

```sh
cargo add laravel-graphiql
```

Laravel Rust 0.3 and Rust 1.99+ are required.

GraphiQL pages are rendered with MiniJinja. `laravel-rust` enables the `minijinja` feature by
default, so a standard application needs nothing extra. If your application disables default
features, enable it:

```toml
[dependencies]
laravel-graphiql = "0.2"
laravel = { package = "laravel-rust", version = "0.3", default-features = false, features = [
    "minijinja",
] }
```

Then register the provider in `src/app.rs`:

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

Open `/graphiql` and the page calls `/graphql`.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `GRAPHIQL_ENABLED` | `true` | Register the route. Set it to `false` to disable the interface. |
| `GRAPHIQL_PATH` | `/graphiql` | The URI the interface is served at. |
| `GRAPHIQL_ENDPOINT` | `/graphql` | The GraphQL endpoint the page calls. |
| `GRAPHIQL_SUBSCRIPTION_ENDPOINT` | unset | The WebSocket endpoint the page uses for subscriptions. |

Values can also be changed in code, before the application is created:

```rust
# use laravel::Application;
# use laravel_graphiql::GraphiQLConfig;
# Application::configure()
.with_config(|config, _| {
    config.section_mut::<GraphiQLConfig>().endpoint = "/api/graphql".to_owned();
})
# ;
```

The route is registered outside the `web` and `api` groups, so it uses no session and no CSRF
token.

## Several interfaces

Serve more than one GraphiQL page, each against its own GraphQL endpoint, with
`GraphiQLConfig::routes`:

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

A route whose path matches the environment one replaces it, so the same setting can repoint
`/graphiql` without adding a second page. Add a subscription endpoint with
`GraphiQLRoute::new(..).subscription_endpoint("wss://example.test/graphql")`.

## Replacing the view

The page is embedded under the `graphiql` view namespace. To replace it, create
`resources/views/vendor/graphiql/index.html` in the application. Laravel checks that file before
the package's copy.

The view receives `url` and `subscription_url` as complete JavaScript string literals, quotes and
escaping included, so print them with the `safe` filter. It also receives the CDN URLs
`react_js`, `react_dom_js`, `graphiql_css`, `explorer_css`, `favicon`, `graphiql_js` and
`explorer_js`.

## Security

GraphiQL exposes the schema and an interactive query editor. Disable it in production unless the
endpoint is protected:

```sh
GRAPHIQL_ENABLED=false
```

## What it does

- Serves GraphiQL 4 pages with the Explorer plugin, at `/graphiql` by default.
- Serves any number of interfaces, each with its own GraphQL and subscription endpoint.
- Registers the routes outside the `web` and `api` groups, so they use no session and no CSRF
  token.
- Loads GraphiQL 4 and the Explorer plugin from the jsDelivr CDN.
- Embeds the page under the `graphiql` view namespace so the application can replace it.
- Turns itself off with `GRAPHIQL_ENABLED=false`.

## Coming next

- `0.3.0`: embedded JS and CSS behind a `local-assets` feature, served under `/vendor/graphiql/`,
  for applications without CDN access.
- `0.4.0`: a configurable route group and middleware, including `web` for sessions and CSRF.

## Compatibility

| laravel-graphiql | laravel-rust | Rust |
| --- | --- | --- |
| 0.2.0 | 0.3 | 1.99+ |
| 0.1.0 | 0.3 | 1.99+ |

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](docs/testing.md).

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [COCOUVI](https://github.com/COCOUVI)
- [mll-lab/laravel-graphiql](https://github.com/mll-lab/laravel-graphiql)
- [GraphiQL](https://github.com/graphql/graphiql)

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
