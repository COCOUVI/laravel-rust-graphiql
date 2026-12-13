//! The GraphiQL route, configuration and page, through the native application lifecycle.

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_graphiql::{GraphiQLConfig, GraphiQLRoute, GraphiQLServiceProvider};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(GraphiQLServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_page_is_served_as_html(app: Application) {
    app.get("/graphiql")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see("/graphql");
}

#[laravel::test]
async fn the_interface_can_be_disabled() {
    let app = configure().with_env("GRAPHIQL_ENABLED", "false").create();

    app.get("/graphiql").await.assert_not_found();
}

#[laravel::test]
async fn the_path_setting_moves_the_route() {
    let app = configure().with_env("GRAPHIQL_PATH", "/explorer").create();

    app.get("/explorer").await.assert_ok();
    app.get("/graphiql").await.assert_not_found();
}

#[laravel::test]
async fn the_endpoint_setting_reaches_the_page() {
    let app = configure()
        .with_env("GRAPHIQL_ENDPOINT", "/api/graphql")
        .create();

    app.get("/graphiql")
        .await
        .assert_ok()
        .assert_see("/api/graphql");
}

#[laravel::test]
async fn the_subscription_endpoint_setting_reaches_the_page() {
    let app = configure()
        .with_env(
            "GRAPHIQL_SUBSCRIPTION_ENDPOINT",
            "wss://example.test/graphql",
        )
        .create();

    app.get("/graphiql")
        .await
        .assert_ok()
        .assert_see("wss://example.test/graphql");
}

#[laravel::test]
async fn extra_routes_serve_their_own_endpoint() {
    let app = configure()
        .with_config(|config, _| {
            config
                .section_mut::<GraphiQLConfig>()
                .routes
                .push(GraphiQLRoute::new("/admin/graphiql", "/admin/graphql"));
        })
        .create();

    app.get("/admin/graphiql")
        .await
        .assert_ok()
        .assert_see(r#"url: "/admin/graphql""#);
    app.get("/graphiql")
        .await
        .assert_ok()
        .assert_see(r#"url: "/graphql""#);
}

#[laravel::test]
async fn a_route_with_the_same_path_repoints_the_environment_one() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<GraphiQLConfig>().routes =
                vec![GraphiQLRoute::new("/graphiql", "https://api.test/graphql")];
        })
        .create();

    let body = app.get("/graphiql").await.assert_ok().text();

    assert!(
        body.contains(r#"url: "https://api.test/graphql""#),
        "{body}"
    );
    assert!(!body.contains(r#"url: "/graphql""#), "{body}");
}

#[laravel::test]
async fn endpoints_cannot_break_out_of_the_script_element() {
    let app = configure()
        .with_env(
            "GRAPHIQL_ENDPOINT",
            "/graphql'; alert('pwned'); //</script>",
        )
        .create();

    let body = app.get("/graphiql").await.assert_ok().text();

    assert!(
        body.contains(r"/graphql\u0027; alert(\u0027pwned\u0027); //\u003c/script\u003e"),
        "{body}"
    );
    assert!(!body.contains("alert('pwned')"), "{body}");
    assert!(!body.contains("'//</script>"), "{body}");
}

#[laravel::test(app = create)]
async fn the_page_sets_no_session_cookie(app: Application) {
    app.get("/graphiql")
        .await
        .assert_ok()
        .assert_header_missing("set-cookie");
}
