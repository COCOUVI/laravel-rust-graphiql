---
title: Installation
weight: 3
---

Requires Rust 1.99+ and `laravel-rust 0.3` from crates.io. Registry publication of this package
is disabled while it is under development.

For local development:

```toml
[dependencies]
laravel-graphiql = { path = "../laravel-rust-graphiql" }
laravel = { package = "laravel-rust", version = "0.3", default-features = false }
```

GraphiQL pages are rendered with MiniJinja, so the application enables `laravel-rust`'s
`minijinja` feature. The package keeps the framework's default features disabled so installing it
does not force Inertia or a view engine on an application that already chose one.

Register the provider explicitly as shown in [usage](usage.md). No database driver is required.
