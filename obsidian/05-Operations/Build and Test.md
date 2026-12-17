---
tags: [operations]
---

# Build and Test

> Commands and automation that build, check and test the repository.

## Source

- `.github/workflows/ci.yml` — CI workflow
- `.github/workflows/upstream.yml` — CI workflow
- `Cargo.toml` — workspace manifest
- `rust-toolchain.toml` — pinned toolchain

## How it works

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
python .github/scripts/upstream_check.py
```

The toolchain is the stable Rust channel with `rustfmt` and `clippy`, chosen in `rust-toolchain.toml`. The package needs Rust 1.100 or newer and uses edition 2024.

CI runs on every push to `main` and on every pull request, on Windows, with a 45 minute limit. A cache of build output is restored first. Then three checks run in this order: formatting with `cargo fmt --all -- --check`, lints with `cargo clippy --locked --all-targets -- -D warnings` so any warning fails, and `cargo test --locked`. The `--locked` flag makes CI use the versions in `Cargo.lock` and fail if they are out of date.

A new push to a pull request cancels the older run for it. Runs on `main` are never cancelled, so each commit there keeps a result. The workflow has read-only permission on the repository.

A second workflow runs every Monday and on demand. Its `versions` job runs `.github/scripts/upstream_check.py`. The script compares the GPUI Kit and GPUI Kinetic versions in `Cargo.lock` with crates.io, and the `mui` and `motion` releases recorded in the manifest with npm. It writes a table to the run summary and keeps one open issue labelled `upstream` in step: opened or edited when something is newer, closed when nothing is. Its `latest-compatible` job runs `cargo update`, then clippy and tests, to show a compatible release that breaks the crate.

## Depends on

- [[gpui-mui (gpui-mui-python)]] — runs from `upstream_check.py`

## Gotchas

- The commands listed above use `--workspace`, but the repository holds one package, so the flag changes nothing.
- Format and lints are checked before tests. A format difference fails CI even when everything else is fine; run `cargo fmt --all` before pushing.
- In `Cargo.toml` the dev profile builds dependencies, including GPUI Kit, without debug information and turns off incremental builds, to keep disk use low. Debugging into the kit has no symbols.
- The crate has two dependencies, GPUI Kit and GPUI Kinetic, both from crates.io. `--locked` means that a new version of either one must be written into `Cargo.lock` and committed, or CI fails. The same holds for the crate's own version: a bump in `Cargo.toml`, such as 0.3.1, needs the matching `Cargo.lock` line committed with it.
- Tests are plain unit tests inside the source files. They need no window, so they run on the CI machine without a display.
- The weekly issue is about releases, not failures: a green `versions` job with an open `upstream` issue means something newer exists. `DRY_RUN=1` prints the issue body without calling `gh`.

## See also

- [[_index]]
- [[Package Dependency Flow]]
