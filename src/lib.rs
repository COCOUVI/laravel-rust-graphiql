//! Serve the [GraphiQL](https://github.com/graphql/graphiql) interface from a Laravel Rust
//! application.
//!
//! The package does not contain a GraphQL server. It points the interface at the endpoint the
//! application already serves, usually [laravel-lighthouse](https://github.com/ozkanozcan/laravel-lighthouse-rust)
//! on `/graphql`.
#![doc = include_str!("../README.md")]

use laravel::config::{Config, Env, Section};
use laravel::foundation::ServiceProvider;

/// GraphiQL settings, read from the environment.
#[derive(Clone, Debug, Section)]
pub struct GraphiQLConfig {
    /// Register the route. Set `GRAPHIQL_ENABLED=false` to disable the interface.
    #[env("GRAPHIQL_ENABLED", default = true)]
    pub enabled: bool,
    /// The URI the interface is served at, `/graphiql` by default.
    #[env("GRAPHIQL_PATH", default = "/graphiql")]
    pub path: String,
    /// The GraphQL endpoint the page calls, `/graphql` by default.
    #[env("GRAPHIQL_ENDPOINT", default = "/graphql")]
    pub endpoint: String,
    /// The WebSocket endpoint the page calls for subscriptions, unset by default.
    #[env("GRAPHIQL_SUBSCRIPTION_ENDPOINT")]
    pub subscription_endpoint: Option<String>,
}

/// Registers the GraphiQL configuration, route and view with the application.
#[derive(Clone, Debug, Default)]
pub struct GraphiQLServiceProvider;

impl ServiceProvider for GraphiQLServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}

#[cfg(test)]
mod tests {
    use laravel::config::Env;

    use super::GraphiQLConfig;

    #[test]
    fn defaults_match_the_php_package() {
        let config = GraphiQLConfig::default();

        assert!(config.enabled);
        assert_eq!(config.path, "/graphiql");
        assert_eq!(config.endpoint, "/graphql");
        assert_eq!(config.subscription_endpoint, None);
    }

    #[test]
    fn environment_overrides_every_default() {
        let env = Env::from_iter([
            ("GRAPHIQL_ENABLED", "false"),
            ("GRAPHIQL_PATH", "/explorer"),
            ("GRAPHIQL_ENDPOINT", "/api/graphql"),
            (
                "GRAPHIQL_SUBSCRIPTION_ENDPOINT",
                "wss://example.test/graphql",
            ),
        ]);

        let config = GraphiQLConfig::from_env(&env);

        assert!(!config.enabled);
        assert_eq!(config.path, "/explorer");
        assert_eq!(config.endpoint, "/api/graphql");
        assert_eq!(
            config.subscription_endpoint.as_deref(),
            Some("wss://example.test/graphql")
        );
    }

    #[test]
    fn malformed_environment_values_stop_startup() {
        let env = Env::from_iter([("GRAPHIQL_ENABLED", "not-a-boolean")]);

        let _ = GraphiQLConfig::from_env(&env);
        let error = env.validate().unwrap_err();

        assert!(error.to_string().contains("GRAPHIQL_ENABLED"), "{error}");
    }
}
