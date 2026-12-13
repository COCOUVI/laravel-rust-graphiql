---
title: Installation
weight: 3
---

Requires Rust 1.99+ and `laravel-rust 0.3`.

```sh
cargo add laravel-graphiql
```

GraphiQL pages are rendered with MiniJinja. `laravel-rust` enables the `minijinja` feature by
default, so a standard application needs nothing extra. If yours disables default features,
enable it:

```toml
[dependencies]
laravel-graphiql = "0.2"
laravel = { package = "laravel-rust", version = "0.3", default-features = false, features = [
    "minijinja",
] }
```

For local development, use a path dependency instead:

```toml
[dependencies]
laravel-graphiql = { path = "../laravel-rust-graphiql" }
```

The package keeps the framework's default features disabled so installing it does not force
Inertia on an application that already chose its own. Register the provider explicitly as shown
in [usage](usage.md). No database driver is required.
