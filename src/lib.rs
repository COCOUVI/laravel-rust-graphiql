//! Serve the [GraphiQL](https://github.com/graphql/graphiql) interface from a Laravel Rust
//! application.
//!
//! The package does not contain a GraphQL server. It points the interface at the endpoint the
//! application already serves, usually [laravel-lighthouse](https://github.com/ozkanozcan/laravel-lighthouse-rust)
//! on `/graphql`.
#![doc = include_str!("../README.md")]

use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::view::{View, data, view};

/// The files the GraphiQL page loads from the jsDelivr CDN, as the PHP package does.
pub mod assets {
    /// The React 18 UMD build.
    pub const REACT_JS: &str = "https://cdn.jsdelivr.net/npm/react@18/umd/react.production.min.js";
    /// The ReactDOM 18 UMD build.
    pub const REACT_DOM_JS: &str =
        "https://cdn.jsdelivr.net/npm/react-dom@18/umd/react-dom.production.min.js";
    /// The GraphiQL 4 stylesheet.
    pub const GRAPHIQL_CSS: &str = "https://cdn.jsdelivr.net/npm/graphiql@4/dist/style.css";
    /// The GraphiQL Explorer 4 stylesheet.
    pub const EXPLORER_CSS: &str =
        "https://cdn.jsdelivr.net/npm/@graphiql/plugin-explorer@4/dist/style.css";
    /// The favicon.
    pub const FAVICON: &str =
        "https://raw.githubusercontent.com/graphql/graphql.github.io/source/public/favicon.ico";
    /// The GraphiQL 4 UMD build.
    pub const GRAPHIQL_JS: &str = "https://cdn.jsdelivr.net/npm/graphiql@4/dist/index.umd.js";
    /// The GraphiQL Explorer 4 UMD build.
    pub const EXPLORER_JS: &str =
        "https://cdn.jsdelivr.net/npm/@graphiql/plugin-explorer@4/dist/index.umd.js";
}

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

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<GraphiQLConfig>().clone();
        if !config.enabled {
            return;
        }

        app.views()
            .namespace("graphiql", laravel::embed!("resources/views"));

        let path = config.path;
        app.routing().routes(move |route| {
            route.get(&path, graphiql);
        });
    }
}

/// Renders the GraphiQL page for the configured GraphQL and subscription endpoints.
pub async fn graphiql(config: Section<GraphiQLConfig>) -> View {
    let subscription_url = config.subscription_endpoint.as_deref().unwrap_or("");

    view(
        "graphiql::index",
        data! {
            react_js => assets::REACT_JS,
            react_dom_js => assets::REACT_DOM_JS,
            graphiql_css => assets::GRAPHIQL_CSS,
            explorer_css => assets::EXPLORER_CSS,
            favicon => assets::FAVICON,
            graphiql_js => assets::GRAPHIQL_JS,
            explorer_js => assets::EXPLORER_JS,
            url => js_string(&config.endpoint),
            subscription_url => js_string(subscription_url),
        },
    )
}

/// Encodes `value` as a JavaScript string literal. HTML escaping alone lets `</script>` close
/// the surrounding element, so the characters that JavaScript could read differently are escaped
/// too.
fn js_string(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len() + 2);
    encoded.push('"');

    for character in value.chars() {
        match character {
            '"' => encoded.push_str("\\\""),
            '\\' => encoded.push_str("\\\\"),
            '<' => encoded.push_str("\\u003c"),
            '>' => encoded.push_str("\\u003e"),
            '&' => encoded.push_str("\\u0026"),
            '\'' => encoded.push_str("\\u0027"),
            '\n' => encoded.push_str("\\n"),
            '\r' => encoded.push_str("\\r"),
            '\u{2028}' => encoded.push_str("\\u2028"),
            '\u{2029}' => encoded.push_str("\\u2029"),
            control if control < ' ' => encoded.push_str(&format!("\\u{:04x}", u32::from(control))),
            other => encoded.push(other),
        }
    }

    encoded.push('"');
    encoded
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}

#[cfg(test)]
mod tests {
    use laravel::config::Env;

    use super::{GraphiQLConfig, js_string};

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

    #[test]
    fn javascript_strings_cannot_break_out_of_the_script_element() {
        assert_eq!(
            js_string("it's \"quoted\" </script>\n"),
            r#""it\u0027s \"quoted\" \u003c/script\u003e\n""#
        );
    }
}
