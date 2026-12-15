---
tags: [operations]
---

# Testing

> How the tests of the repository run, and the code they leave out.

## How it works

```sh
cargo test --workspace
```

```text
Files with tests: 17
Tests: 93
Source files no test reaches: 1
.github/scripts/upstream_check.py
```

All tests are unit tests written inside the source files of the crate, in `#[cfg(test)]` modules. There is no test folder, no end to end run and no manual test script. They need no window, so they run anywhere `cargo test` runs. They check values and pure logic: motion timings, icon files, contrast arithmetic, interaction numbers and the state rules of components.

[[CI Workflow (ci.yml)]] runs them with `cargo test --locked` on every push to `main` and every pull request, after the format and lint checks. [[CI Workflow (upstream.yml)]] runs them again each week, after `cargo update`, to catch a dependency release that breaks the crate. A developer runs them by hand with `cargo test`; `cargo test -p gpui-mui --lib icons::` runs one module.

## Gotchas

- The list of files no test reaches is not a coverage figure. The one file in it, `.github/scripts/upstream_check.py`, is the weekly checking script. It runs for real every Monday, but no test starts it, so the graph cannot see it.
- A file that is not in the list has a test that reaches it. That says nothing about how well the test checks it; many tests only pin numbers and never draw anything.
- Nothing tests how a component looks in a real window, or a click on it. Those are checked by eye in a host application.
- The zoom factor is per thread, and a test that sets it must put it back, or the next test on that thread reads a wrong value.

## See also

- [[_index]]
- [[Build and Test]]
