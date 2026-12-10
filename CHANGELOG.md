# Changelog

All notable changes to `laravel-graphiql` are documented in this file.

## 0.1.0 - 2026-12-10

- Serve the GraphiQL 4 interface with the Explorer plugin from `GET /graphiql`.
- Configure the path, the GraphQL endpoint and the optional subscription endpoint from the
  environment.
- Disable the interface with `GRAPHIQL_ENABLED=false`.
- Replace the embedded page in `resources/views/vendor/graphiql/index.html`.
