---
tags: [operations, ci-workflow]
---

# CI Workflow (upstream.yml)

> GitHub Actions workflow in `.github/workflows/upstream.yml`, named `Upstream`: 2 jobs, started by `schedule` and `workflow_dispatch`.

## What it checks

This workflow watches what the crate follows, not the crate's own code. Every Monday morning, and on a manual start, it asks whether a newer GPUI Kit, GPUI Kinetic, Material UI or Motion exists than the ones the crate is built and ported against. The `versions` job keeps one open issue labelled `upstream` in step with the answer: open when something is newer, closed when all is current. The `latest-compatible` job builds and tests against the newest dependency versions the manifest allows, so a compatible release that breaks the crate shows up before a user meets it.

## Source

- `.github/workflows/upstream.yml` — workflow file

## Triggers

- `schedule` — cron: `0 6 * * 1`.
- `workflow_dispatch`

## Jobs

Environment variables for every job: `CARGO_TERM_COLOR`.

- `versions`: Runs on `ubuntu-latest`. Points at [[gpui-mui (gpui-mui-python)]]. Environment variables: `GH_TOKEN`.
  - `actions/checkout@v7`
  - `python3 .github/scripts/upstream_check.py --crate gpui-kit --crate gpui-kinetic`
- `latest-compatible`: Runs on `windows-latest`. Step labels: lint and test.
  - `actions/checkout@v7`
  - `dtolnay/rust-toolchain@stable`
  - `Swatinem/rust-cache@v2`
  - `cargo update`
  - `cargo clippy --all-targets -- -D warnings` — lint
  - `cargo test` — test

## When it fails

- `versions` job: a red run means the script itself failed, not that something is newer (that is the issue). Read the step output. Typical causes shown by the script: a crate missing from `Cargo.lock` as a crates.io package, an unknown key in the upstream metadata, a registry that did not answer, or the `gh` command refused. The job needs the issues write permission that it declares.
- `latest-compatible` job: after `cargo update`, clippy or a test failed. A compatible release of a dependency broke the crate. Run the same three commands locally, find the dependency with `cargo tree`, then fix the code or tighten the requirement in `Cargo.toml`.
- A scheduled run does nothing on a branch: scheduled workflows run only from the default branch.

## Run it locally

```sh
python3 .github/scripts/upstream_check.py --crate gpui-kit --crate gpui-kinetic
cargo update
cargo clippy --all-targets -- -D warnings
cargo test
```

Set `DRY_RUN=1` for the script, so that it prints the issue it would write and does not call `gh`. Its real run needs `GH_TOKEN`, which only the runner supplies, and it needs the network. `cargo update` rewrites `Cargo.lock`, so run it on a scratch checkout, not on your working tree. The Windows and Ubuntu runners cannot be reproduced.

## See also

- [[_index]]
- [[From Push to Release]]
- [[Testing]]
- [[Build and Test]]
