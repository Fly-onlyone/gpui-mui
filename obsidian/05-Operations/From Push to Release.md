---
tags: [operations]
---

# From Push to Release

> How a push becomes a checked, built and released version: the workflows and what starts each.

## Source

- `.github/workflows/upstream.yml` — workflow file
- `.github/workflows/ci.yml` — workflow file

## How it works

```mermaid
flowchart LR
    e0["push, pull_request"]
    e1["schedule, workflow_dispatch"]
    w0["ci.yml"]
    w1["upstream.yml"]
    e0 --> w0
    e1 --> w1
```

The repository has two workflows and neither builds or publishes a release. On a push to `main` and on every pull request, [[CI Workflow (ci.yml)]] checks format, lints and tests on Windows. A new push to a pull request cancels the older run; runs on `main` always finish.

On a schedule, every Monday at 06:00 UTC, and on a manual start, [[CI Workflow (upstream.yml)]] runs. Its `versions` job compares the crate's dependencies and the Material UI and Motion releases it follows with crates.io and npm, and keeps one `upstream` issue up to date. Its `latest-compatible` job builds with the newest allowed dependencies. Nothing here gates anything: a red run is a signal to a maintainer.

There is no tag workflow and no deploy step in the repository, so a release is made by hand: raise the version, run the checks locally, and publish the crate. The `upstream` issue says what to carry over before that.

## Depends on

- [[CI Workflow (ci.yml)]] — started by `push` and `pull_request`
- [[CI Workflow (upstream.yml)]] — started by `schedule` and `workflow_dispatch`

## Gotchas

- A tag or a version bump runs no workflow of its own. Make sure the CI run on `main` is green before publishing.
- The scheduled run works only from the default branch, and GitHub may switch off scheduled workflows in a repository with no activity for a long time. Start it by hand if the issue looks stale.
- The `upstream` issue is edited by the workflow. Text a person adds to the body is overwritten by the next run; comment instead.
- While the temporary path entry for GPUI Kinetic stands in the manifest, a checkout in CI cannot resolve it from crates.io, so a CI build needs 0.2.0 published or the entry changed first.

## See also

- [[_index]]
- [[Build and Test]]
- [[Testing]]
