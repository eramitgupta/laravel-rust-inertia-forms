## What does this change?

<!-- Describe the change and why it's needed. Link the issue it fixes, e.g. "Fixes #123". -->

## How was it tested?

<!-- New or updated tests, and anything you checked by hand. -->

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --locked --all-targets --all-features -- -D warnings` passes
- [ ] `cargo test --locked --all-targets --all-features` and `cargo test --locked --doc --all-features` pass
- [ ] Tests cover the change
- [ ] README is updated if the configuration, routes, commands or public API changed
- [ ] `CHANGELOG.md` has an entry under "Unreleased"
- [ ] No new dependencies beyond `laravel-rust` and the standard library
