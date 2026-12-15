---
tags: [core, gpui-mui, module]
---

# Interaction Module

> How strongly a control answers the pointer: one set of numbers for hover, press and selection, read by every control in `mui`.

## What it does

This module is the one place that says how strongly a control reacts to the pointer: the fill under hover, press and selection, how far a row shifts, how much an icon grows, the ripple opacity, link underlines and the wash behind found text. Every control reads its numbers from here, so the whole look can be tuned in one table. MUI's own values were too faint on a glass window, so `DARK` is stronger; its numbers were chosen by eye.

## Source

- `src/interaction.rs` — module `gpui_mui::interaction`

## How it works

`Interaction` is a plain struct of numbers. Fills are opacities of the control's color, lifts are changes of lightness, and lengths are pixels. `DARK` holds the values for a dark theme. `Interaction::for_mode` returns them unchanged for dark. For light it halves the state fills (the ratio MUI's own light table has), flips every lift to a darkening, and swaps in the light wash values for found text. `current` reads the active theme and returns the right set.

Three helpers do the arithmetic. `lift` changes a color's lightness and keeps its hue and saturation. `pressed` moves a fill's opacity toward the pressed value by a progress amount, and never lowers an already stronger fill. `found` and `found_wash` lay an opaque yellow wash over a surface for text a search found, with one tone for any match and another for the current match.

`Accent` names which theme color a selected label or toggled icon takes: primary or the link color.

## Items

- `pub const LIGHT_RATIO: f32` — what a light theme's state fills are of a dark theme's.
- `pub enum Accent` — A color a selected or switched-on control takes, from the active theme.
- `pub struct Interaction` — the strengths. Fills are opacities of the control's color, lifts are changes of lightness, lengths are in pixels.
- `pub const DARK: Interaction` — the values for a dark theme, chosen by eye on 2026-11-25.
- `const LIGHT_FOUND: (f32, f32, f32, f32)` — the wash of found text on a light theme, where the dark theme's amber would darken the page under dark text; chosen with the contrast test, on 2026-12-05: the tone, the strength of a match, and the same two of the current match.
- `pub fn current(cx: &App) -> Interaction` — the values in effect for the active theme.
- `pub fn found_wash(yellow: Hsla, under: Hsla, look: &Interaction, at: bool) -> Hsla` — the wash behind text a search found on the opaque surface `under`, from the theme's `yellow`: behind the match find in note is at when `at`, else behind any match. Opaque.
- `pub fn found(cx: &App, under: Hsla, at: bool) -> Hsla` — `found_wash` in the active theme.
- `pub fn lift(color: Hsla, amount: f32) -> Hsla` — `color` made `amount` lighter, or darker for a negative amount. Hue and saturation stay, so a tinted icon keeps its kind.
- `pub fn pressed(rest: Hsla, alpha: f32, progress: f32) -> Hsla` — `rest` on its way to the pressed fill `alpha`, `progress` of the way. A fill already stronger than the pressed one stays as it is.

## Depends on

- [[Tokens Module]] — uses `DARK_STATES`, `LIGHT_STATES`

## Used by

- [[Button Module]] — from `glow`, `render`
- [[List Module]] — from `fill`, `icon_color`
- [[Base Module]] — from `attach`
- [[Checkbox Module]] — from `of`
- [[Switch Module]] — from `render`
- [[Tabs Module]] — from `render`
- [[Text Field Module]] — from `render`
- [[Button]] — from `render`

## Tested by

5 tests inline in `src/interaction.rs`.

```sh
cargo test -p gpui-mui --lib interaction::
```

## What the tests protect

The tests hold the rules that relate the numbers, not the numbers. A light theme takes the button, toggle, tab and toggled fills at exactly half of the dark ones, keeps the row fills unchanged, and flips every lift to a darkening. Dark values come back from `for_mode` unchanged. In `DARK`, each row state is stronger than the one before, a press is stronger than a hover, and a row gives back part of its shift, never all. `lift` keeps hue, saturation and alpha and keeps lightness in range, and `pressed` only ever strengthens a fill, moving linearly with progress.

The strengths picked by eye are free to change as long as these relations hold. Not tested: `found` and `found_wash`, the light wash values, `current` reading the active theme, and the `Accent` choice. The contrast of the wash is said to be fitted with a test, but none here checks it.

## Gotchas

- Rows keep their fills in both modes. Only the button, toggle, tab and toggled fills are halved on a light theme.
- The found wash has its own light values, because the dark theme's amber would darken the page under dark text. The values were fitted with a contrast test so text stays at AA.
- `pressed` only adds to a fill. A control whose rest fill is already stronger than the pressed one does not change.
- A caller should read `current(cx)` once per render and pass the struct around, rather than reading `DARK` directly, or light themes get dark values.

## See also

- [[_index]]
- [[gpui-mui]]
