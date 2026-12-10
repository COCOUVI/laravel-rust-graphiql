---
title: Releasing
weight: 6
---

The maintainer publishes; the package does not publish itself, and CI never publishes.

To publish a release:

1. Update the version in `Cargo.toml` and `Cargo.lock`, and add the entry to `CHANGELOG.md`.
2. Run the checks in [testing](testing.md) and `cargo publish --dry-run`.
3. Publish with `cargo publish` using a local crates.io API token.
4. Tag the reviewed commit with `v` followed by the manifest version and push the tag.
5. Create the GitHub release from that tag.
