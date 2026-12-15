---
tags: [core, gpui-mui, module]
---

# Tokens Module

> The numbers behind the components.

## What it does

The one place for the fixed numbers that components share: transition times, easing curves, state opacities (hover, selected, focus, disabled), elevation shadows, the spacing step and the text styles. Most are copied from Material UI 9.6.0 and the comment on each names the source file. Where this crate chose differently, its own value is used. Components read from here instead of writing numbers, so they stay consistent. The times live in [[Duration Module]] and the curves in [[Curve Module]].

## Source

- `src/tokens.rs` — module `gpui_mui::tokens`

## How it works

These are mostly constants and small pure functions.

`easing` turns four Bezier control points from `curve` into a function from 0..1 progress to eased progress. `states` returns the light or dark `StateOpacity`; dark themes tint more strongly. 

`elevation` returns the three shadow layers (umbra, penumbra, ambient) for a level from 0 to 24, read from a table copied from Material UI. `elevation_between` mixes two levels by `progress`, for a surface that rises or settles. Levels above 24 count as 24.

`Variant` names the 13 text styles, and `Variant::spec` gives a `TextSpec` with size, weight, line height and capitals. `text` in [[Surfaces Module]] uses it.

## Items

- `pub const SPACING: f32` — one step of MUI's spacing scale (`theme.spacing(1)`).
- `pub fn easing(points: [f32; 4]) -> impl Fn(f32) -> f32` — an easing function for one of the `curve` constants.
- `pub struct StateOpacity` — how strongly a state tints a control. `styles/createPalette.js`, the `action` object of the light and the dark palette.
- `pub const LIGHT_STATES: StateOpacity` — the state opacities of a light theme.
- `pub const DARK_STATES: StateOpacity` — the state opacities of a dark theme.
- `pub fn states(dark: bool) -> StateOpacity` — the state opacities for a dark or a light theme.
- `const UMBRA: f32` — opacity of the three layers of an elevation shadow. `styles/shadows.js`.
- `pub const MAX_ELEVATION: usize` — the highest elevation MUI defines.
- `const ELEVATION: [[i8; 12]; MAX_ELEVATION + 1]` — `styles/shadows.js`: for each elevation, three shadows of (x, y, blur, spread).
- `pub fn elevation(level: usize) -> Vec<BoxShadow>` — the shadow of a surface raised to `level` (0 to 24). Levels above the highest are drawn as the highest.
- `pub fn elevation_between(from: usize, to: usize, progress: f32) -> Vec<BoxShadow>` — A shadow part of the way from one elevation to another, for a surface that is rising or settling. `progress` runs from 0 (`from`) to 1 (`to`) and may overshoot.
- `fn black(opacity: f32) -> Hsla` — private function, returns `Hsla`; called by `elevation_between`.
- `pub enum Variant` — A text style, as in `styles/createTypography.js` with this crate's own changes.
- `pub struct TextSpec` — what a `Variant` comes to.

And 2 more private items with no comment.

Submodules: [[Curve Module]], [[Duration Module]].

## Depends on

- [[Scale Module]] — uses `px`

## Used by

- [[Button Module]] — from `ease`, `line`, `render`
- [[Surfaces Module]] — from `card_content`, `paper`, `text`
- [[Checkbox Module]] — from `of`, `render`
- [[Motion Module]] — from `drawer`, `glide`
- [[Base Module]] — from `new`
- [[Feedback Module]] — from `indeterminate`
- [[Interaction Module]] — from `LIGHT_RATIO`
- [[Ripple Module]] — from `frame`

## Tested by

7 tests inline in `src/tokens.rs`.

```sh
cargo test -p gpui-mui --lib tokens::
```

## What the tests protect

The tests inline in `src/tokens.rs` pin the shared numbers so that a stray edit shows. The seven durations are checked against Material UI's milliseconds. Every easing curve starts at 0, ends at 1 and rises in between, and ease-out is ahead of ease-in at the halfway point. `states` returns the dark set for a dark theme, with hover and selected stronger there than in the light set and the same focus. `elevation` returns three layers, none at level 0, matches one row of MUI's table in full, uses the three layer opacities, and casts a longer shadow at each higher level; levels above 24 equal 24. `elevation_between` equals its ends at 0 and 1, lies between them at half, and never asks for a negative blur when overshooting. The text styles test (`text_styles_keep_their_sizes_and_weights`) checks the button, body and caption sizes, the button's weight, capitals only on the overline, headings shrinking with depth, and a floor on size and line height for every variant.

Not protected: most of the 25-row elevation table is checked only through a few rows and the monotonic reach. The weight and line height of most variants are not asserted, and `SPACING` has no test. Zoom through `px` is not tested here.

## Gotchas

- Offsets and blurs go through `px` from [[Scale Module]], so shadows follow the host's zoom.
- `elevation_between` clamps a negative blur to 0, since a spring can overshoot. Offsets and spread may overshoot.
- The `Button` text style has no capitals and a heavier weight than Material UI. `Overline` is the only variant in capitals. Other deviations are marked in the code.
- `SPACING` is 8, one step of Material UI's scale.
- The elevation table is a grid of 12 numbers per level: x, y, blur and spread for each of the three layers.

## See also

- [[_index]]
- [[gpui-mui]]
