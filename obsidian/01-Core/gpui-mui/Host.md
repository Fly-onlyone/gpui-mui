---
tags: [core, gpui-mui]
---

# Host

> The host's look, as plain values and functions.

## What it does

`Host` is how an application lends its own look to the components: how opaque cards are, the border color, a line on a card's top edge, accent colors, and a name and logo for snackbars. A host builds one `Host` and calls `set` at start. Every component then reads it through `Host::of`.

## Source

- `src/host.rs` — definition of `Host`

## How it works

`Host::set` stores the value as a GPUI global. `Host::of` reads that global, or returns the `DEFAULT` constant when none was stored, so callers always get a usable value. `DEFAULT` uses plain functions: fully opaque fills, no tint, the theme's border, no hairline, the theme's link color as the secondary accent and its primary color as the tertiary one. `Default::default` returns the same value, so a host can start from it and replace only some fields.

## Items

Declared as `pub struct Host`.

Members:

- `pub const DEFAULT: Self` — the plain look: what the components draw with when no host is set.
- `pub fn of(cx: &App) -> &Self` — the host in effect.
- `pub fn set(self, cx: &mut App)` — make this the host for every component from now on.
- `fn default() -> Self` — public method, returns `Self`.

## Depends on

- [[Host Module]] — uses `DEFAULT`, `link`, `no_hairline`, `opaque`

## Used by

- [[Surfaces Module]] — from `card`, `card_fill`, `card_piece`, `paper`
- [[Host Module]] — from `DEFAULT`
- [[List Module]] — from `subheader`
- [[Menu Module]] — from `track`
- [[Scale Module]] — from `set_scale`
- [[Snackbar Module]] — from `snackbar`
- [[ListItemButton]] — from `render`

## Tested by

No test file reaches this code within three steps.

## Gotchas

- Fields are function pointers, so a custom value cannot capture variables.
- A field set to the default is not special: the host owns the whole struct, and `set` replaces the old one.

## See also

- [[_index]]
- [[Host Module]]
