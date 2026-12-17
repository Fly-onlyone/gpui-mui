---
tags: [core, gpui-mui]
---

# gpui-mui

> Unofficial port of Material UI components to GPUI, with motion from GPUI Kinetic.

## What it does

A Rust library that gives GPUI applications the look and the motion of Material UI. Material UI cannot run in a native window, so each component here copies the anatomy, sizes and behaviour of its Material UI 9.6.0 namesake, with a few changes of the crate's own. Colors come from the active GPUI Kit theme. The motion engine, the springs after Motion 15.0.2 and the entrances, comes from GPUI Kinetic and is re-exported as `gpui_mui::motion`; this crate adds the Material UI values on top. It is an unofficial port, not affiliated with Material UI or Motion.

Three things GPUI cannot do shape the result: it cannot scale an element, blur what is behind one, or space letters apart. So entrances fade and travel without scaling, and cards are kept dense instead of blurred.

## Source

- `Cargo.toml` — package manifest
- `src/lib.rs` — crate root

## How it works

The crate root only declares the modules and re-exports `Host`, `Assets` and `Glyph`. Components build on shared parts. [[Base Module]] gives every pressable control its hover, focus, press and ripple, using [[Ripple Module]]. [[Tokens Module]] holds the numbers, and [[Interaction Module]] how strongly controls answer the pointer. [[Motion Module]] holds the springs, entrances and the global slowdown; they come from GPUI Kinetic, with the Material UI presets added. [[Scale Module]] turns design units into pixels at the host's zoom.

A host sets itself up once: serve icons with `Assets`, set zoom with `scale::set_scale`, and lend its look with `Host::set`. Without a `Host`, defaults are plain: opaque surfaces and theme colors. The host must also call GPUI Kit's own init first. The crate depends on GPUI Kit and GPUI Kinetic; `unsafe` code is forbidden.

The manifest also records which upstream releases the ported values were last checked against, as `mui` and `motion` under the upstream metadata. A weekly workflow compares them with npm, so a newer Material UI or Motion shows up as an issue.

## Items

Modules:

- [[Autocomplete Module]] — `Autocomplete`'s list: the choices that hang under a text field while it is typed in.
- [[Base Module]] — what every pressable control shares: MUI's `ButtonBase`.
- [[Button Module]] — `Button` and `IconButton`.
- [[Checkbox Module]] — `Checkbox`, at MUI's small size.
- [[Contrast Module]] — WCAG contrast arithmetic for translucent surfaces.
- [[Feedback Module]] — `Alert`, `Chip`, `LinearProgress` and the tooltip: how the host tells the user something.
- [[Host Module]] — what the host application lends the components.
- [[Icons Module]] — the icons the components draw, and the asset source that serves them.
- [[Interaction Module]] — how strongly a control answers the pointer: one set of numbers for hover, press and selection, read by every control in `mui`.
- [[List Module]] — `List`: rows that can be pressed, a heading over a group of them, and a folder that opens and closes.
- [[Menu Module]] — `Menu`: a short list of choices that opens beside the control that asked for it.
- [[Motion Module]] — how things move: the springs, entrances and stagger of gpui-kinetic, and the durations and entrances Material UI gives its components.
- [[Ripple Module]] — the ripple a control answers a press with.
- [[Scale Module]] — the size factor every component is drawn at: the host's zoom.
- [[Select Module]] — `Select`, in MUI's outlined variant and small size.
- [[Snackbar Module]] — `Snackbar`: a short message in the window's corner.
- [[Surfaces Module]] — `Paper`, `Card` and `Divider`: what content sits on, and `Typography`, how it is set.
- [[Switch Module]] — `Switch`.
- [[Tabs Module]] — `Tabs` and `Tab`.
- [[Text Field Module]] — `TextField`, in MUI's outlined variant and small size.
- [[Tokens Module]] — the numbers behind the components.

## Depends on

- [[Scale Module]] — uses `px`

## Used by

- [[Listbox]] — from `render`
- [[Menu]] — from `render`

## Tested by

93 tests inline in the crate's source files.

```sh
cargo test -p gpui-mui
```

## What the tests protect

The tests are unit tests inside the module files, reached from the crate root through the whole crate. They hold the numbers and rules the modules promise: motion timings and entrances, icon files, contrast arithmetic, interaction strengths, and the behaviour of the pure parts of the components. The crate root itself holds no test, so its list of modules and its re-exports are protected only by the build.

None of them opens a window, so how a component looks or answers a real click is not tested. A host's setup order, the kit's init and the zoom, is not tested either.

## Gotchas

- GPUI Kit is declared as any 1.x version, on purpose, since a library does not pin exactly. It is built and tested with 1.0.0, which runs on Zed's published gpui 0.3.0. GPUI Kinetic is any 0.2.x, the line on the same gpui. Both come from crates.io.
- The package needs Rust 1.100 or newer, because gpui 0.3.0 calls a standard library function that was unstable before that.
- Version 0.2.0 moved the motion engine out to GPUI Kinetic. The motion factor is now `gpui_mui::motion::speed`, and the presets that only an application used were removed from `motion`.
- Version 0.3.1 gave the long lists of [[Menu Module]] and [[Autocomplete Module]] a vertical scrollbar, so a list that ends on a whole row shows that more rows follow.
- Size values in this crate are design units, not pixels. Always go through `px` from [[Scale Module]].
- The zoom factor is per thread, while the motion factor is process-wide.
- The package includes only `src`, `icons`, the README, the notice and the license.
- The `tokens` module is allowed to hold unused entries, because it copies whole tables from Material UI.

## See also

- [[_index]]
- [[Package Dependency Flow]]
