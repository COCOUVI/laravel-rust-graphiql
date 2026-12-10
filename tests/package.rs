//! The GraphiQL route, configuration and page, through the native application lifecycle.

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_graphiql::GraphiQLServiceProvider;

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
