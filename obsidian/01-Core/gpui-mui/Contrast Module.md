---
tags: [core, gpui-mui, module]
---

# Contrast Module

> WCAG contrast arithmetic for translucent surfaces.

## What it does

This module does the WCAG contrast arithmetic that decides whether text stays readable. Its main use is a window with a glass effect, where a surface is partly see-through and the color behind it is unknown. For any backdrop, the worst case lies between black and white, so the functions test text against those two extremes. [[Autocomplete Module]] also uses `ratio` and `over` to decide how light a dark list may become.

## Source

- `src/contrast.rs` — module `gpui_mui::contrast`

## How it works

Colors are `Rgb` arrays of three sRGB channels from 0 to 1. `over` paints one color at some opacity over an opaque one. `luminance` converts to linear light and weights the channels; `ratio` turns two luminances into the WCAG ratio, from 1 to 21. `AA` is 4.5, the level for body text.

`worst_ratio` returns the lower of the ratios over the two backdrops. `readable` asks whether one text passes on one backdrop. `fit_alpha` starts at a floor opacity and raises it in steps of 0.02 until every text passes over both backdrops, or returns 1.0 (fully opaque) if none does.

## Items

- `pub type Rgb = [f32; 3]` — an sRGB color, each channel in `0.0..=1.0`.
- `pub const BLACK: Rgb` — public constant.
- `pub const WHITE: Rgb` — public constant; used by `lift`.
- `pub const AA: f32` — the contrast ratio WCAG AA asks of body text.
- `pub fn parse_hex(hex: &str) -> Option<Rgb>` — parse `#RRGGBB`. An alpha pair after it is ignored.
- `pub fn over(top: Rgb, alpha: f32, under: Rgb) -> Rgb` — `top` at `alpha` painted over an opaque `under`.
- `fn luminance(color: Rgb) -> f32` — private function, returns `f32`; called by `ratio`.
- `pub fn ratio(a: Rgb, b: Rgb) -> f32` — WCAG contrast ratio between two opaque colors, from 1 to 21.
- `pub fn worst_ratio(text: Rgb, surface: Rgb, alpha: f32, backdrops: [Rgb; 2]) -> f32` — the lowest contrast `text` can have on `surface` painted at `alpha` over a backdrop that lies between the two given colors.
- `const KEEP: f32` — A theme whose text is below AA even on its opaque surface cannot be held to AA. Glass may cost such a text at most this share of what it has.
- `pub fn readable(text: Rgb, surface: Rgb, alpha: f32, backdrop: Rgb) -> bool` — whether `text` is readable on `surface` painted at `alpha` over the opaque `backdrop`: AA, or `KEEP` of the text's own contrast where that is lower.
- `pub fn fit_alpha(surface: Rgb, texts: &[Rgb], floor: f32, backdrops: [Rgb; 2]) -> f32` — the lowest opacity, from `floor` up, at which every color in `texts` stays readable (`readable`) on `surface` over any backdrop between the two given colors. Returns 1.0 when no translucent surface manages it.

## Used by

- [[Autocomplete Module]] — from `lift`, `rgb`

## Tested by

7 tests inline in `src/contrast.rs`.

```sh
cargo test -p gpui-mui --lib contrast::
```

## What the tests protect

This module is pure arithmetic, and its tests cover it well. `parse_hex` takes six or eight digits with the `#` and refuses a missing `#`, shorthand and bad digits. `ratio` gives 21 for black on white, 1 for equal colors and the known 4.54 for the boundary gray. An opaque surface ignores the backdrop, and a translucent one is judged by its worse backdrop, with a known dark backdrop costing less. `fit_alpha` returns the floor when the floor already passes, rises until the weakest text reaches AA, stops at the first step that does (one step less fails), and asks less of a text that is weak even on the opaque surface, so glass stays possible.

Not tested: `luminance` on its own, a text list that is empty, the case where `fit_alpha` returns 1.0 because nothing passes, and the `KEEP` share at its edge.

## Gotchas

- A theme can have text that is below AA even on its opaque surface. Holding it to 4.5 would never succeed, so `readable` asks for the lower of AA and 90% (`KEEP`) of the text's own opaque contrast.
- `fit_alpha` returning 1.0 means no translucent setting works, not that a good value was found.
- `parse_hex` needs the leading `#` and 6 or 8 hex digits. The alpha pair is ignored, and shorthand such as `#fff` returns `None`.
- The step is 0.02, so `fit_alpha` is not the exact minimum, only the first step that passes.

## See also

- [[_index]]
- [[gpui-mui]]
