---
tags: [core, gpui-mui, module]
---

# Host Module

> What the host application lends the components.

## What it does

The components draw from the active GPUI Kit theme. This module lets an application that wants a different look, such as translucent glass, tinted borders or brand colors, tell them through one [[Host]] value set once at start. Without a host, every field has a plain default, so the crate also works by itself.

## Source

- `src/host.rs` — module `gpui_mui::host`

## How it works

A `Host` is a struct of plain function pointers and optional values: how opaque a card is, how a chrome color is tinted, the border color, a hairline element for a card's top edge, two accent colors, and a name and logo for snackbar headers. The defaults are private functions in the module: fully opaque, no tint, the theme's border, an empty div, the theme's `link` and `primary` colors, and no name or logo.

The host is stored as a GPUI global. `Host::set` stores it. `Host::of` reads it and falls back to a static `DEFAULT` when none was set. Components such as papers, cards, list subheaders and snackbars call `Host::of` each time they render, so a change takes effect on the next frame.

## Items

- [[Host]] — the host's look, as plain values and functions.
- `static DEFAULT: Host` — used when no `Host` is set.
- `fn opaque(_: &App) -> f32` — private function, returns `f32`; called by `DEFAULT`.
- `fn untinted(color: Hsla, _: &App) -> Hsla` — private function, returns `Hsla`; called by `DEFAULT`.
- `fn theme_border(cx: &App) -> Hsla` — private function, returns `Hsla`; called by `DEFAULT`.
- `fn no_hairline(_: &App) -> Div` — private function, returns `Div`; called by `DEFAULT`.
- `fn link(theme: &Theme) -> Hsla` — private function, returns `Hsla`; called by `DEFAULT`.
- `fn primary(theme: &Theme) -> Hsla` — private function, returns `Hsla`; called by `DEFAULT`.

## Depends on

- [[Host]] — uses `DEFAULT`, `Host`

## Used by

- [[Host]] — from `DEFAULT`, `of`

## Tested by

No test file reaches this code within three steps.

## Gotchas

- `Host::of` never fails: forgetting to call `set` just gives the plain look.
- Fields are function pointers, not closures, so they cannot capture state. A host reads state through the `&App` they receive.
- Setting a host replaces the previous one completely; there is no merging with the old one.

## See also

- [[_index]]
- [[gpui-mui]]
