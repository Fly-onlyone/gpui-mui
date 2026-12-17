---
tags: [architecture, flow]
---

# Package Dependency Flow

> How the 2 packages of the repository depend on each other, from entry points down to shared foundations.

## Source

- `Cargo.toml` — declares dependencies

## How it works

```mermaid
flowchart LR
    n0[gpui-mui]
    n1[gpui-mui]
```

The repository has two packages, and neither depends on the other. [[gpui-mui]] is the Rust crate: the only package with a manifest, and the one that is published. [[gpui-mui (gpui-mui-python)]] is not a crate but the folder of one script, `.github/scripts/upstream_check.py`, that the weekly workflow runs. CodeWiki lists it as a package because it is a separate Python tree, so the two boxes in the diagram have no arrow between them.

The real dependencies are outside the diagram. The crate depends on GPUI Kit (any 1.x) and GPUI Kinetic (any 0.2.x), both from crates.io. The script reads the manifest and `Cargo.lock` as data and asks crates.io and npm over the network, so it links to the crate by files, not by an import.

## Depends on

- [[gpui-mui]] — used by 0 other packages
- [[gpui-mui (gpui-mui-python)]] — used by 0 other packages

## Gotchas

- The diagram shows no arrow, which is right: it means no package imports another, not that the Python script is unrelated. It reads `Cargo.toml` and `Cargo.lock` of the crate.
- Both Rust dependencies, GPUI Kit and GPUI Kinetic, are plain crates.io requirements. `Cargo.lock` takes them from the registry, so a checkout builds on its own, with no sibling folder needed.
- The version bump to 0.3.1 changed only the crate's own version in `Cargo.toml`. The dependency requirements did not move.

## See also

- [[_index]]
