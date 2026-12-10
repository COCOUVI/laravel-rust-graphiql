# Laravel GraphiQL

Serve the [GraphiQL](https://github.com/graphql/graphiql) in-browser IDE from a Laravel Rust
application.

This package is under development. Registry publication is disabled.

The package does not contain a GraphQL server. It points the interface at the endpoint the
application already serves, usually
[laravel-lighthouse](https://github.com/ozkanozcan/laravel-lighthouse-rust) on `/graphql`.

This is a community package, not an official Laravel package. It is a port of
[mll-lab/laravel-graphiql](https://github.com/mll-lab/laravel-graphiql).

## Installation

```toml
[dependencies]
laravel-graphiql = { path = "../laravel-rust-graphiql" }
laravel = { package = "laravel-rust", version = "0.3", default-features = false }
```

## Usage

Register `GraphiQLServiceProvider` in `src/app.rs`:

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

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
