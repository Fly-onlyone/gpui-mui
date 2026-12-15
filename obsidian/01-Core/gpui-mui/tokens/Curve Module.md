---
tags: [core, gpui-mui, module]
---

# Curve Module

> The control points of MUI's easing curves.

## What it does

The four easing curves of Material UI, as numbers. An easing curve says how an animation speeds up and slows down between its start and its end. Each curve here is four control points of a cubic Bezier, the same four numbers Material UI writes in CSS. Components pick one by purpose: `EASE_IN_OUT` is the default, `EASE_OUT` is for something that enters, `EASE_IN` for something that leaves, and `SHARP` for something that may come back at any moment.

## Source

- `src/tokens.rs` — module `gpui_mui::tokens::curve`

## How it works

A curve is only data, an array of four `f32`. To use it, pass it to `easing` in [[Tokens Module]], which returns a function from progress (0 to 1) to eased progress. Components combine it with a time from [[Duration Module]] in a transition, for example `Transition::new(scaled(duration::SHORTEST)).ease(easing(curve::EASE_IN_OUT))`.

## Items

- `pub const EASE_IN_OUT: [f32; 4]` — `easeInOut`: speeds up, then slows down. MUI's default curve.
- `pub const EASE_OUT: [f32; 4]` — `easeOut`: starts fast and slows down, for something that enters the screen.
- `pub const EASE_IN: [f32; 4]` — `easeIn`: starts slow and speeds up, for something that leaves the screen.
- `pub const SHARP: [f32; 4]` — `sharp`: for something that may return to the screen at any moment.

## Used by

- [[Motion Module]] — from `drawer`, `glide`
- [[Base Module]] — from `new`
- [[Button Module]] — from `ease`
- [[Checkbox Module]] — from `render`
- [[Ripple Module]] — from `frame`
- [[Switch Module]] — from `render`
- [[Tabs Module]] — from `render`
- [[Text Field Module]] — from `render`

## Tested by

7 tests inline in `src/tokens.rs`.

```sh
cargo test -p gpui-mui --lib tokens::
```

## What the tests protect

One test in `src/tokens.rs` runs all four curves through `easing`. For each, progress 0 gives about 0, progress 1 gives about 1, and a quarter of the way is behind three quarters, so none is flat or reversed. It also checks that `EASE_OUT` is ahead of `EASE_IN` at the halfway point, which guards against swapping the two.

Not protected: the control point numbers themselves. A small change to one of the four values would still start at 0, end at 1 and rise, so it would pass. The tests do not compare against Material UI's published curves or check the shape between the points.

## Gotchas

- Always call `easing` on a curve. The constants are not functions.
- `EASE_OUT` is ahead of `EASE_IN` at the halfway point, which a test checks. Mixing them up makes enter and leave motions feel wrong.
- The curves shape time only. Springs in [[Motion Module]] do not use them.

## See also

- [[_index]]
- [[gpui-mui]]
