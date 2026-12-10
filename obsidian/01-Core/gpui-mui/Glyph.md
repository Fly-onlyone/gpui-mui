---
tags: [core, gpui-mui]
---

# Glyph

> An icon: the path its SVG is served under.

## What it does

`Glyph` names one icon. It holds only the path under which the icon's SVG is served by an asset source, so it is cheap to copy and can be a `const`. Every component that shows an icon, such as [[Button]], [[IconButton]], [[ListItemButton]] and [[MenuItem]], takes a `Glyph`. A host can make its own with `Glyph::new` for icons the crate does not ship.

## Source

- `src/icons.rs` — definition of `Glyph`

## How it works

A `Glyph` wraps a `&'static str`. `new` and `as_str` are `const`. It implements the `IconNamed` trait of GPUI Kit, whose `path` returns that string, so the `Icon::new` of GPUI Kit can draw it. The crate's own icons are declared in [[Icons Module]] with a macro that builds the path `gpui-mui/icons/<name>.svg` and embeds the file in the binary.

## Items

Declared as `pub struct Glyph`.

Members:

- `pub const fn new(path: &'static str) -> Self` — the icon served under `path` by the host's asset source.
- `pub const fn as_str(self) -> &'static str` — the path the icon is served under.
- `fn path(self) -> SharedString` — public method, returns `SharedString`; called by `Glyph::new`.

## Used by

- [[Autocomplete Module]] — from `Choice`, `new`
- [[Text Field Module]] — from `TextField`, `icon`
- [[Button]] — from `Button`, `icon`
- [[IconButton]] — from `IconButton`, `new`
- [[ListFolder]] — from `ListFolder`, `new`
- [[ListItemButton]] — from `ListItemButton`, `icon`
- [[MenuItem]] — from `MenuItem`, `icon`
- [[Select]] — from `Select`, `icon`

## Gotchas

- A `Glyph` is only a path. Nothing checks that something serves it. If the host's asset source does not answer for the path, the icon is drawn empty or the load fails.
- A host that makes its own glyphs must serve them itself, then hand every other path to the crate's `Assets`.

## See also

- [[_index]]
- [[Icons Module]]
