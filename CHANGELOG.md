# Changelog

All notable changes to `laravel-rust-inertia-forms` will be documented in this file.

## Unreleased

## 0.0.3 - 2026-12-29

### Changed

- **Breaking:** requires Laravel for Rust 0.7 (`laravel-rust` 0.7). Applications still on `laravel-rust` 0.4 keep using 0.0.2. The forms, fields, validation, configuration and frontend contract are unchanged: none of the breaking changes in 0.5, 0.6 and 0.7 touch the APIs the package uses.
- The per-minute limits on remote search and wizard step validation count guests on the same IPv6 `/64` network together, as Laravel for Rust does since 0.5. IPv4 limits still apply per address.

### Upgrading

1. Upgrade your application to `laravel-rust` 0.7 first, with the [Laravel for Rust upgrade guide](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md).
2. Change the package's version in `Cargo.toml` to `"0.0.3"`, or run `cargo add laravel-rust-inertia-forms@0.0.3`. Cargo never moves a `"0.0.2"` requirement to 0.0.3 by itself. Your forms need no changes.

## 0.0.2 - 2026-12-17

### Changed

- **Breaking:** requires Laravel for Rust 0.4 (`laravel-rust` 0.4). Applications still on `laravel-rust` 0.3 keep using 0.0.1. The rules read input through the framework's `InputValue` accessors (`as_str()`, `as_number()`, `as_bool()`, `as_array()`, `as_object()`), because 0.4 no longer exposes its variants. Validation works as before, and the forms, fields, configuration and frontend contract are unchanged.

### Upgrading

1. Upgrade your application to `laravel-rust` 0.4 first, with the [Laravel for Rust upgrade guide](https://github.com/laravel/rust-framework/blob/0.x/docs/upgrade.md).
2. Change the package's version in `Cargo.toml` to `"0.0.2"`, or run `cargo add laravel-rust-inertia-forms@0.0.2`. Cargo never moves a `"0.0.1"` requirement to 0.0.2 by itself. Your forms need no changes. A custom field rule that matches on `InputValue` variants must use the same accessors.

## 0.0.1 - 2026-12-13

### Added

- First release: server-driven forms for Laravel for Rust, rendered by the unchanged `@erag/inertia-forms-vue`, `-react` and `-svelte` packages.
