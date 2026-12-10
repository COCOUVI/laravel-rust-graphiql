//! Serve the [GraphiQL](https://github.com/graphql/graphiql) interface from a Laravel Rust
//! application.
//!
//! The package does not contain a GraphQL server. It points the interface at the endpoint the
//! application already serves, usually [laravel-lighthouse](https://github.com/ozkanozcan/laravel-lighthouse-rust)
//! on `/graphql`.
#![doc = include_str!("../README.md")]

use laravel::foundation::ServiceProvider;

/// Registers the GraphiQL configuration, route and view with the application.
#[derive(Clone, Debug, Default)]
pub struct GraphiQLServiceProvider;

impl ServiceProvider for GraphiQLServiceProvider {}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
