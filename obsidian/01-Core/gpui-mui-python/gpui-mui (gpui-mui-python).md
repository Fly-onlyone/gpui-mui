---
tags: [core, gpui-mui-python]
---

# gpui-mui (gpui-mui-python)

> Weekly check: is a newer release out of what this repository follows?

## What it does

This script tells the maintainers when something the crate follows has a newer release. It checks three kinds of thing: the crates the workflow names (GPUI Kit and GPUI Kinetic) against crates.io, the Material UI and Motion releases recorded in the manifest's upstream metadata against npm, and, when asked, the `gpui` that the newest GPUI Kit pins against the `gpui` this crate resolves. It prints a table and keeps a single GitHub issue labelled `upstream` in step with the result, so nobody has to watch the registries by hand.

## Source

- `.github/scripts/upstream_check.py` — package root

## How it works

`main` reads the arguments and calls `collect`, which builds one row for each thing checked: what it is, the version this repository is at, the newest version, and whether the newest is newer. For crates, `locked_versions` reads `Cargo.lock` and keeps the highest version of each crates.io package, ignoring path and git copies, and `crates_io_latest` asks crates.io for the newest stable release. For the upstream metadata, `npm_latest` asks the npm registry for the `latest` tag of `@mui/material` or `motion`. `version_key` turns a version into numbers so that 0.10.0 sorts after 0.9.1. All network calls go through `get_json`.

`main` writes the table to the step summary file when `GITHUB_STEP_SUMMARY` is set, and always prints it. Then `sync_issue` runs the `gh` command: with something newer it writes the body to `upstream-issue.md` and edits the open `upstream` issue or creates one (and the label first); with nothing newer it closes the open issue with a comment. With `DRY_RUN=1` it prints what the issue would be and calls no `gh`.

On a bad input the script stops with a message: a crate missing from `Cargo.lock`, or a key in the upstream metadata that it does not know. A network or `gh` error raises and fails the run.

## Items

Defined at the package root:

- `def get_json(url)` — public function; called by `crates_io_latest`, `gpui_pinned_by`, `npm_latest`.
- `def version_key(version)` — the numeric release part, so 0.10.0 sorts after 0.9.1.
- `def override(name, version)` — public function; called by `collect`.
- `def locked_versions(lock_path)` — public function; called by `collect`.
- `def crates_io_latest(name)` — public function; called by `collect`.
- `def gpui_pinned_by(kit_version)` — public function; called by `collect`.
- `def npm_latest(package)` — public function; called by `collect`.
- `def collect(args)` — public function; called by `main`.
- `def table(rows)` — public function; called by `main`.
- `def gh(*args)` — public function; called by `sync_issue`.
- `def sync_issue(newer, body)` — public function; called by `main`.
- `def main()` — public function; called by `upstream_check`.

## Tested by

No test reaches this code.

## Gotchas

- The script has no tests, and nothing in CI runs it except the weekly job. A change to it shows up only on the next Monday run or a manual start.
- `PIN_OVERRIDE_<NAME>` replaces the version this repository is at. It exists to try the script, for example to force a row to read newer, and it must not be set in the workflow.
- The workflow does not pass `--paired-gpui`, so the gpui pairing check runs only when someone asks for it.
- Only versions from a crates.io registry source count in `Cargo.lock`. While a crate is replaced by a path entry, it is not found, and the script stops with an error unless an override is set. This matters until GPUI Kinetic 0.2.0 is published and the temporary path entry is removed.
- It compares only the numbers before any `-` or `+`, so a pre-release suffix is ignored.
- A new key under the upstream metadata needs an entry in the script's table of npm package names, or the run fails.

## See also

- [[_index]]
- [[Package Dependency Flow]]
