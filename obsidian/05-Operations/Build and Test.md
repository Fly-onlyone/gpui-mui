---
tags: [operations]
---

# Build and Test

> Commands and automation that build, check and test the repository.

## Source

- `.github/workflows/ci.yml` — CI workflow
- `Cargo.toml` — workspace manifest
- `rust-toolchain.toml` — pinned toolchain

## How it works

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

The toolchain is the stable Rust channel with `rustfmt` and `clippy`, chosen in `rust-toolchain.toml`. The package needs Rust 1.95 or newer and uses edition 2024.

CI runs on every push to `main` and on every pull request, on Windows, with a 45 minute limit. A cache of build output is restored first. Then three checks run in this order: formatting with `cargo fmt --all -- --check`, lints with `cargo clippy --locked --all-targets -- -D warnings` so any warning fails, and `cargo test --locked`. The `--locked` flag makes CI use the versions in `Cargo.lock` and fail if they are out of date.

A new push to a pull request cancels the older run for it. Runs on `main` are never cancelled, so each commit there keeps a result. The workflow has read-only permission on the repository.

## Gotchas

- The commands listed above use `--workspace`, but the repository holds one package, so the flag changes nothing.
- Format and lints are checked before tests. A format difference fails CI even when everything else is fine; run `cargo fmt --all` before pushing.
- In `Cargo.toml` the dev profile builds dependencies, including GPUI Kit, without debug information and turns off incremental builds, to keep disk use low. Debugging into the kit has no symbols.
- The crate has two dependencies, GPUI Kit and GPUI Kinetic. `--locked` means that a new version of either one must be written into `Cargo.lock` and committed, or CI fails.
- Tests are plain unit tests inside the source files. They need no window, so they run on the CI machine without a display.

## See also

- [[_index]]
