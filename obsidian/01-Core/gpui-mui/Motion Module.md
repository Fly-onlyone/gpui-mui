---
tags: [core, gpui-mui, module]
---

# Motion Module

> How things move: the springs, entrances and stagger of gpui-kinetic, and the durations and entrances Material UI gives its components.

## What it does

This module is how things move in GPUI MUI, and it has two parts. The engine, the springs, entrances, stagger, counting figures and glides, comes from the GPUI Kinetic crate. Everything it exports is re-exported here, so `gpui_mui::motion::SNAPPY` and `gpui_kinetic::SNAPPY` are the same item, and a host needs no second import.

The second part is what Material UI adds on top: the press and exit durations, how long a toast stays, the entrances of a dialog, a menu and a toast, the sliding drawer, and a glide over Material UI's standard duration. Controls and popups use all of it to ease into their state instead of snapping.

## Source

- `src/motion.rs` — module `gpui_mui::motion`

## How it works

The line `pub use gpui_kinetic::*;` brings the whole engine in, including its `speed` module and the `Spring`, `Enter` and `EnterExt` types. The extras are written here.

`EnterPresets` is a trait implemented for `Enter`. It adds `dialog` (a short drop on the bouncy spring), `menu` (a drop on the snappy spring) and `toast` (a short rise on the snappy spring). A trait is used because `Enter` belongs to GPUI Kinetic, which knows nothing about Material UI. The distances pass through `scale::px` each time an entrance is built, so they follow the host's zoom.

`SpringPolicy` is a trait for `Spring`. Its `policy` method turns a spring into the response time and damping ratio that GPUI Kit springs use for values that follow a moving target, stretched by the motion factor.

`drawer` moves a side pane from 0 to 1 with Material UI's entering and leaving durations and curves. `glide` calls the engine's `glide` with Material UI's standard duration and its ease-in-out curve. The timing constants cover exit, press in and out, and how long a toast stays.

## Items

- `pub const EXIT: Duration` — `scaleIn` exit, and the exit of `tabSwitch` and `pageEntrance`.
- `pub const PRESS_IN: Duration` — how fast a control takes its pressed look, and lets it go. Not a motion of MUI, whose press is the ripple alone: quick enough to answer the press at once, and slow enough on the way back that a short click shows.
- `pub const PRESS_OUT: Duration` — public constant; used by `Base::new`.
- `pub const TOAST_HOLD: Duration` — how long a toast stays on screen. Not a motion: the `autoHideDuration` of MUI's Snackbar docs example (`autoHideDuration={6000}`), long enough to read a title and a line under it.
- `pub trait EnterPresets` — the entrances of Material UI's components. Their travel is in design units, turned into pixels at the host's zoom each time one is built.
- `pub trait SpringPolicy` — A spring as the policy of `gpui_kit::base::motion::spring`.
- `drawer` — how much of a side pane shows, from 0 (hidden) to 1 (shown), on the way to `open`: MUI's persistent `Drawer`. It enters over `enteringScreen` on `easeOut` and leaves over `leavingScreen` on `sharp` (`Drawer/Drawer.js`, `Slide/Slide.js`). A pane that starts hidden starts at 0, with no motion.
- `pub fn glide(elapsed: Duration) -> f32` — how far a glide, such as a scroll to a heading, has gone after `elapsed`: from 0 to exactly 1 over MUI's `standard` duration, eased in and out.

## Depends on

- [[Curve Module]] — uses `EASE_IN_OUT`, `EASE_OUT`, `SHARP`
- [[Duration Module]] — uses `ENTERING_SCREEN`, `LEAVING_SCREEN`, `STANDARD`
- [[Tokens Module]] — uses `easing`

## Used by

- [[Base Module]] — from `new`

## Tested by

4 tests inline in `src/motion.rs`.

```sh
cargo test -p gpui-mui --lib motion::
```

## What the tests protect

The tests hold the numbers a host can see. A glide starts at 0, ends at exactly 1 at Material UI's standard time and stays there, never goes backwards, and leaves rest slowly. The dialog, menu and toast entrances start at the offsets and springs listed in the code, start invisible at their offset and end in place and fully visible, and the toast hold is six seconds. Entrance offsets follow the host's zoom.

Nothing tests `drawer`, which needs a window, nor `SpringPolicy::policy`, nor the timing constants for exit and press. The re-export of the engine is not tested either, so a change in GPUI Kinetic's springs would show here only through the glide and entrance checks.

## Gotchas

- A call such as `Enter::menu()` needs the trait in scope: write `use gpui_mui::motion::EnterPresets as _`. Without it the method is not found. The same holds for `SpringPolicy` and its `policy` method.
- The presets that were constants on `Enter` are functions now, because their distances depend on the zoom.
- `glide` here takes only the elapsed time. The engine's own `glide`, with a total and an easing, is still reachable as `gpui_kinetic::glide`.
- Every duration and spring goes through `scaled` or `Spring::config`. A host that sets the motion factor above 1 with `speed::set` stretches all motion, so a window capture can catch an animation half way.
- `PRESS_IN`, `PRESS_OUT` and `TOAST_HOLD` are not Material UI motions; the crate chose them.
- The engine comes from `gpui-kinetic` 0.2, the line that runs on gpui 0.3.0, as published on crates.io. The 0.3.1 release of this crate did not change that requirement.

## See also

- [[_index]]
- [[gpui-mui]]
