---
tags: [core, gpui-mui]
---

# Wave

> One ripple: when the press began and, once it has, when it ended.

## What it does

The state of one ripple: where the press happened, when it began, and when it was released. It holds no drawing code. A control keeps a list of waves, one for each press, and [[Ripple Module]] paints them. The press point is `None` for a keyboard press, which makes the ripple start in the middle.

## Source

- `src/ripple.rs` — definition of `Wave`

## How it works

`Wave::new` records the press point and the start time. `release` records the release time, only the first time it is called. `frame` takes the current time and the ripple's opacity pair and returns how much the disc has grown (0 to 1) and how opaque it is; the growth and the fade run side by side, both over the ripple duration stretched by [[Motion Scale Module]].

`moving` tells whether the ripple still changes from frame to frame: false only for a press held at full size. A control uses it to decide whether to keep asking for new frames. `finished` is true once the fade after release has run its time, and the control can drop the wave.

## Items

Declared as `pub struct Wave`.

Members:

- `pub fn new(press: Option<Point>) -> Self` — public method, returns `Self`; called by `Touch::press`.
- `pub fn release(&mut self)` — public method.
- `pub fn frame(&self, now: Instant, opacity: (f32, f32)) -> (f32, f32)` — how far the disc has grown (0 to 1) and how opaque it is, at `now`, for a ripple that goes from `opacity.0` to `opacity.1` as it grows.
- `pub fn moving(&self, now: Instant) -> bool` — whether the ripple still changes from frame to frame. One held down at full size does not.
- `pub fn finished(&self, now: Instant) -> bool` — whether the ripple has faded out and can be dropped.

## Depends on

- [[Ripple Module]] — uses `DURATION`, `Point`, `frame`
- [[Motion Scale Module]] — uses `scaled`

## Used by

- [[Base Module]] — from `Touch`, `new`, `press`
- [[Ripple Module]] — from `paint`

## Gotchas

- A second `release` does nothing, so the first release time counts.
- Time differences use saturating subtraction, so a `now` earlier than the start gives zero progress rather than a panic.
- A held press never finishes; it only stops moving once it has grown.
- `press` is in window coordinates. `paint` in [[Ripple Module]] converts it to the control's own coordinates.

## See also

- [[_index]]
- [[Ripple Module]]
