---
title: Releasing
weight: 6
---

Registry publication is disabled with `publish = false` until the maintainer explicitly
authorizes a release.

To publish a release:

1. Update the version in `Cargo.toml` and `Cargo.lock`, and add the entry to `CHANGELOG.md`.
2. Run the checks in [testing](testing.md) and `cargo publish --dry-run`.
3. Remove `publish = false` only for the authorized publication.
4. Publish with `cargo publish` using a local crates.io API token.
5. Tag the reviewed commit with `v` followed by the manifest version and push the tag.

The maintainer publishes; the package does not publish itself.
