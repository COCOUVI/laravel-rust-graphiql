# Contributing

For Rust changes, run the commands in [docs/testing.md](docs/testing.md). Include a regression
test for a bug fix and update the Markdown examples when changing the public API. Follow the
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types should implement
`Debug`; fallible operations should return typed errors rather than panic on expected failures.

Keep `Cargo.lock` committed so CI and advisory checks are reproducible.

Registry publication is disabled. Only the maintainer publishes a release, following
[releasing](docs/releasing.md).
