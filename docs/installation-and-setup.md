---
title: Installation
weight: 3
---

Requires Rust 1.99+ and `laravel-rust 0.3`. The package is not published on crates.io yet;
depend on the repository until the first release:

```toml
[dependencies]
laravel-graphiql = { git = "https://github.com/COCOUVI/laravel-rust-graphiql", rev = "<reviewed-commit>" }
```

After publication, install it with `cargo add laravel-graphiql`.

GraphiQL pages are rendered with MiniJinja, so enable `laravel-rust`'s `minijinja` feature in the
application:

```toml
[dependencies]
laravel-graphiql = "0.1"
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
