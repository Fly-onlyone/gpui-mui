---
tags: [core, gpui-mui, module]
---

# Duration Module

> How long a transition takes.

## What it does

The standard transition times of Material UI as `Duration` constants, from 150 ms for small changes such as a hover tint or a switch up to 375 ms for the longest. Two more are for screens: 225 ms for something entering and 195 ms for something leaving. Components use these names instead of writing milliseconds, so all motion in the crate shares one set of times.

## Source

- `src/tokens.rs` — module `gpui_mui::tokens::duration`

## How it works

A component passes a duration to `scaled` from [[Motion Module]], which is the function of GPUI Kinetic that stretches a time by the host's motion factor, so a host that stretches motion for a capture stretches this too. The component then hands it to a transition with a curve from [[Curve Module]]. For example a switch uses `SHORTEST`, a text field outline uses `SHORTER`, and a drawer uses `ENTERING_SCREEN` or `LEAVING_SCREEN` depending on its direction.

## Items

- `pub const SHORTEST: Duration` — 150 ms, for small changes such as a switch or a hover tint.
- `pub const SHORTER: Duration` — 200 ms.
- `pub const SHORT: Duration` — 250 ms.
- `pub const STANDARD: Duration` — 300 ms.
- `pub const COMPLEX: Duration` — 375 ms, the longest.
- `pub const ENTERING_SCREEN: Duration` — 225 ms, for something that enters the screen.
- `pub const LEAVING_SCREEN: Duration` — 195 ms, for something that leaves the screen.

## Used by

- [[Motion Module]] — from `drawer`, `glide`
- [[Checkbox Module]] — from `render`
- [[Switch Module]] — from `render`
- [[Tabs Module]] — from `render`
- [[Text Field Module]] — from `render`
- [[IconButton]] — from `render`
- [[ListFolder]] — from `render`
- [[ListItemButton]] — from `render`

## Tested by

7 tests inline in `src/tokens.rs`.

```sh
cargo test -p gpui-mui --lib tokens::
```

## What the tests protect

One test in `src/tokens.rs` lists all seven constants and checks their milliseconds against Material UI's: 150, 200, 250, 300, 375, then 225 for entering and 195 for leaving. That keeps the shared times from drifting, since every component's motion depends on them.

Not protected: which duration a component chooses. Nothing checks that a switch uses `SHORTEST` or that a drawer uses the screen pair, and nothing checks that components wrap a duration in `scaled` to follow the motion factor.

## Gotchas

- The constants are not in order by size. `ENTERING_SCREEN` (225) and `LEAVING_SCREEN` (195) sit after `COMPLEX` (375) in the file but are between the others in length.
- Use the screen pair only for things that enter or leave the window. A small state change should use `SHORTEST` or `SHORTER`.
- A raw constant ignores the host's motion factor. Always wrap it in `scaled`.

## See also

- [[_index]]
- [[gpui-mui]]
