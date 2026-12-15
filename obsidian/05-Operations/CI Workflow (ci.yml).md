---
tags: [operations, ci-workflow]
---

# CI Workflow (ci.yml)

> GitHub Actions workflow in `.github/workflows/ci.yml`, named `CI`: 1 job, started by `push` and `pull_request`.

## What it checks

When this workflow is green, the code on `main` and in every pull request is formatted as `rustfmt` wants, builds with no clippy warning on any target, passes its unit tests, and does so with exactly the dependency versions in `Cargo.lock`. The check runs on Windows, the platform the components are built for. It runs for each push to `main` and for each pull request, and a newer push to a pull request cancels the older run.

## Source

- `.github/workflows/ci.yml` — workflow file

## Triggers

- `push` — branches: `main`.
- `pull_request`

## Jobs

Environment variables for every job: `CARGO_TERM_COLOR`.

- `check`: Runs on `windows-latest`. Step labels: format, lint, and test.
  - `actions/checkout@v7`
  - `dtolnay/rust-toolchain@stable`
  - `Swatinem/rust-cache@v2`
  - `cargo fmt --all -- --check` — format
  - `cargo clippy --locked --all-targets -- -D warnings` — lint
  - `cargo test --locked` — test

## When it fails

- Format step: the code differs from `rustfmt` output. Run `cargo fmt --all` and commit.
- Lint step: clippy found a warning, and `-D warnings` makes it an error. Read the first warning in the step output and fix it; do not silence it without a reason.
- Lint or test step with a message about `Cargo.lock`: `--locked` refuses to change the lock file. A dependency in `Cargo.toml` changed or the lock is out of date, so run a build locally and commit the new `Cargo.lock`.
- Test step: a unit test failed. Run the test by name locally to see the assertion.
- Setup steps: a failure to fetch the toolchain or the cache is usually a runner or network problem; run the job again before changing code.

## Run it locally

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The runner's Windows image, the toolchain action and the build cache cannot be run locally. The commands need a Rust toolchain of 1.100 or newer, with `rustfmt` and `clippy`.

## See also

- [[_index]]
- [[From Push to Release]]
- [[Testing]]
- [[Build and Test]]
