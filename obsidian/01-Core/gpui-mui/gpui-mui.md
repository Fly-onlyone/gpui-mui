---
tags: [core, gpui-mui]
---

# gpui-mui

> Unofficial port of Material UI components and Motion springs to GPUI.

## What it does

A Rust library that gives GPUI applications the look and the motion of Material UI. Material UI cannot run in a native window, so each component here copies the anatomy, sizes and behaviour of its Material UI 9.6.0 namesake, with a few changes of the crate's own. Springs follow Motion 15.0.1. Colors come from the active gpui-kit theme. It is an unofficial port, not affiliated with Material UI or Motion.

Three things GPUI cannot do shape the result: it cannot scale an element, blur what is behind one, or space letters apart. So entrances fade and travel without scaling, and cards are kept dense instead of blurred.

## Source

- `Cargo.toml` — package manifest
- `src/lib.rs` — crate root

## How it works

The crate root only declares the modules and re-exports `Host`, `Assets` and `Glyph`. Components build on shared parts. [[Base Module]] gives every pressable control its hover, focus, press and ripple, using [[Ripple Module]]. [[Tokens Module]] holds the numbers, and [[Interaction Module]] how strongly controls answer the pointer. [[Motion Module]] and [[Motion Scale Module]] hold springs, entrances and the global slowdown. [[Scale Module]] turns design units into pixels at the host's zoom.

A host sets itself up once: serve icons with `Assets`, set zoom with `scale::set_scale`, and lend its look with `Host::set`. Without a `Host`, defaults are plain: opaque surfaces and theme colors. The host must also call gpui-kit's own init first. The only dependency is gpui-kit; `unsafe` code is forbidden.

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
- [[Motion Module]] — how things move: springs, entrances and stagger.
- [[Motion Scale Module]] — the factor every motion is stretched by.
- [[Ripple Module]] — the ripple a control answers a press with.
- [[Scale Module]] — the size factor every component is drawn at: the host's zoom.
- [[Select Module]] — `Select`, in MUI's outlined variant and small size.
- [[Snackbar Module]] — `Snackbar`: a short message in the window's corner.
- [[Surfaces Module]] — `Paper`, `Card` and `Divider`: what content sits on, and `Typography`, how it is set.
- [[Switch Module]] — `Switch`.
- [[Tabs Module]] — `Tabs` and `Tab`.
- [[Text Field Module]] — `TextField`, in MUI's outlined variant and small size.
- [[Tokens Module]] — the numbers behind the components.

## Gotchas

- gpui-kit is declared as any 0.9.x version, on purpose, since a library does not pin exactly. It is built and tested with 0.9.1.
- Size values in this crate are design units, not pixels. Always go through `px` from [[Scale Module]].
- The zoom factor is per thread, while the motion factor is process-wide.
- The package includes only `src`, `icons`, the README, the notice and the license.
- The `tokens` module is allowed to hold unused entries, because it copies whole tables from Material UI.

## See also

- [[_index]]
