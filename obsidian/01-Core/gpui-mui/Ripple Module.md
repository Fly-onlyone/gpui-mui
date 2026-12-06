---
tags: [core, gpui-mui, module]
---

# Ripple Module

> The ripple a control answers a press with.

## What it does

Draws the ripple that Material UI shows when you press a button: a translucent disc grows from the press point until it covers the control, then fades after release. This module holds the geometry and the painting. The state of one ripple is kept in [[Wave]]; controls such as [[Base Module]] keep a list of waves and call `paint` each frame.

GPUI can clip only to plain rectangles, so a disc would spill over rounded corners. The module therefore builds the exact shape itself, as one polygon.

## Source

- `src/ripple.rs` — module `gpui_mui::ripple`

## How it works

For each wave, `paint` asks `Wave::frame` how far the disc has grown (0 to 1) and how opaque it is. Growth and fade both use the ease-in-out curve over `DURATION`, stretched by [[Motion Scale Module]]. A released wave fades while it may still be growing, as in Material UI.

`origin` picks the start: the pressed point, or the middle for a keyboard press or a centered ripple (icon buttons). `size` gives the final diameter, enough to reach the farthest corner.

Then `paint` has two paths. If `covers` says the disc has passed all four corners, it paints a plain rounded quad. Otherwise it makes a 64-sided `disc`, cuts it against the `rounded_rect` outline with `clip` (Sutherland and Hodgman, valid because both shapes are convex), and paints the result as a filled path. A result with fewer than 3 points is skipped.

When motion is reduced, the control calls `paint_pressed` instead: a flat tint of the resting opacity.

## Items

- `pub const DURATION: Duration` — `TouchRipple.js`, `DURATION`: the time a ripple takes to grow, and to fade.
- `const ENTER_OPACITY: (f32, f32)` — `enterKeyframe`: the opacity a ripple starts and ends its growth at. The host's controls take theirs from `interaction`; this is MUI's.
- `const DISC_SIDES: usize` — sides of the polygon that stands in for the disc.
- `pub type Point = (f32, f32)` — public type alias; used by `Touch::press`, `Wave`, `Wave::new`, `clip` and 5 more.
- `pub fn origin(width: f32, height: f32, press: Option<Point>, centered: bool) -> Point` — where a ripple starts. `TouchRipple.js`, `start`: the middle of the control for a centered ripple or a press without a position, else the point pressed.
- `pub fn size(width: f32, height: f32, origin: Point, centered: bool) -> f32` — the diameter a ripple grows to. `TouchRipple.js`, `rippleSize`: wide enough to reach the corner farthest from `origin`; a centered ripple is smaller, and leaves the corners of a square control clear.
- [[Wave]] — one ripple: when the press began and, once it has, when it ended.
- `fn frame(growing: Duration, fading: Option<Duration>, opacity: (f32, f32)) -> (f32, f32)` — growth and opacity of a ripple that began `growing` ago and whose press ended `fading` ago. Growth and fade run side by side, as in MUI, where a quick click starts the fade while the disc is still growing.
- `pub fn rounded_rect(width: f32, height: f32, radius: f32) -> Vec<Point>` — the outline of a `width` by `height` rectangle with corners of `radius`, as a convex polygon.
- `pub fn disc(centre: Point, radius: f32) -> Vec<Point>` — A disc as a polygon, wound the same way as `rounded_rect`.
- `pub fn clip(subject: &[Point], bounds: &[Point]) -> Vec<Point>` — the part of `subject` inside the convex polygon `bounds` (Sutherland and Hodgman). Both must be wound as `rounded_rect` is.
- `pub fn covers(centre: Point, radius: f32, width: f32, height: f32) -> bool` — whether a disc covers the whole `width` by `height` rectangle.
- `paint` — paint `waves` over a control at `bounds` whose corners have `radius`. Call while painting. `centered` ripples start from the middle, as on an icon button; `opacity` is the ripple's at its start and once grown.
- `paint_pressed` — the tint a pressed control shows in place of a ripple when motion is reduced: the ripple's resting opacity, `opacity`, over the whole control.

## Depends on

- [[Wave]] — uses `Wave`, `frame`
- [[Motion Scale Module]] — uses `scaled`
- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`
- [[Curve Module]] — uses `EASE_IN_OUT`

## Used by

- [[Wave]] — from `Wave`, `finished`, `frame`, `moving`
- [[Base Module]] — from `attach`, `press`

## Gotchas

- `clip` needs both polygons wound the same way as `rounded_rect`. `disc` is built to match; a hand-made polygon wound the other way gives an empty or wrong result.
- Points are relative to the control's top-left corner and in design units. `paint` converts the window-space press point and the bounds using `px` from [[Scale Module]].
- A zero-size control paints nothing.
- `ENTER_OPACITY` exists only in tests. The real controls pass their own opacities from the host's interaction settings.
- A held press stays at full size and does not count as `moving`, so no redraw is needed for it.

## See also

- [[_index]]
- [[gpui-mui]]
