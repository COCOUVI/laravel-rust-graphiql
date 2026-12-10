---
title: Testing
weight: 5
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked --list
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands.

README.md and all Markdown pages in `docs/` participate in rustdoc tests. Setup lines prefixed
with `# ` compile and execute but are hidden in rendered rustdoc.

Check the minimum supported Rust version and security advisories:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. Keep
`Cargo.lock` committed so those checks are reproducible.
