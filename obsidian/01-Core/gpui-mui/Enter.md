---
tags: [core, gpui-mui]
---

# Enter

> An entrance: where the element comes from, on which spring, after what wait.

## What it does

`Enter` describes how an element arrives on screen: the offset it starts from, the spring it moves on and how long it waits first. Presets cover the places the crate needs: `PAGE`, `DIALOG`, `MENU` and `TOAST`, plus `card(index)` and `row(index)` for staggered lists. An entrance fades the element in and moves it into place. GPUI cannot scale an element, so the scale part of Framer Motion's entrances is left out.

## Source

- `src/motion.rs` — definition of `Enter`

## How it works

`Enter::rise` starts the element below its place and `Enter::slide` starts it to the left. `after` sets the wait. `card` and `row` use `stagger_delay` from [[Motion Module]], which multiplies a per-item step by the item's index, capped at 12 items.

`at(progress)` turns a progress value into an x offset, a y offset and an opacity. The offset is the start offset times `1 - progress`. The opacity is `progress` limited to 0..1.

An element plays an entrance through `EnterExt::enter`. It builds two animations: a hold for the delay, then the spring's run. During the hold, progress is 0, so the element waits invisible at its start. After that the element's left, top and opacity follow `at`.

## Items

Declared as `pub struct Enter`.

Members:

- `pub const PAGE: Self` — `pageEntrance`.
- `pub const DIALOG: Self` — `scaleIn`, without the scale: a short drop on the bouncy spring.
- `pub const MENU: Self` — A menu under its button. MUI grows a menu out of its anchor (`Grow/Grow.js`), which is a scale; this is the drop that is left.
- `pub const TOAST: Self` — A toast in the window's corner. MUI grows a Snackbar in (`Grow/Grow.js`), which is a scale; this is the short rise that is left.
- `pub const fn rise(distance: f32, spring: Spring) -> Self` — comes up from `distance` pixels below.
- `pub const fn slide(distance: f32, spring: Spring) -> Self` — comes in from `distance` pixels to the left.
- `pub fn card(index: usize) -> Self` — item `index` of a `staggerCascade`.
- `pub fn row(index: usize) -> Self` — item `index` of a `listStagger`.
- `pub const fn after(mut self, delay: Duration) -> Self` — public method, returns `Self`; called by `Enter::card`, `Enter::row`.
- `pub fn at(self, progress: f32) -> (f32, f32, f32)` — where the element is and how visible, `progress` of the way in. `progress` may pass 1 while the spring overshoots; the offset follows it and the opacity does not.

## Depends on

- [[Motion Module]] — uses `BOUNCY`, `CARD_RISE`, `CARD_STAGGER`, `PAGE`
- [[Spring]] — uses `Spring`

## Used by

- [[Autocomplete Module]] — from `render`
- [[Motion Module]] — from `enter`
- [[Menu]] — from `render`

## Gotchas

- A spring such as `DIALOG`'s bouncy one can overshoot past 1. The offset follows it, so the element passes its place and settles back, but the opacity stays capped at 1.
- `MENU` and `TOAST` are what is left of MUI's `Grow`, which scales. Only the short drop or rise is kept.
- The delay and the spring both go through the host's motion scale, so a scale above 1 slows the wait as well as the move.

## See also

- [[_index]]
- [[Motion Module]]
