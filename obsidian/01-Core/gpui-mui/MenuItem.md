---
tags: [core, gpui-mui]
---

# MenuItem

> One choice.

## What it does

`MenuItem` describes one choice in a [[Menu]]: a label, and optionally an icon, a tint for the icon, a marker that it is the choice in effect, and an element at the far end of the row. It holds data only. The menu turns it into a row when it renders.

## Source

- `src/menu.rs` — definition of `MenuItem`

## How it works

A host builds items with `MenuItem::new(label)` and the chaining setters, groups them in a `MenuSection`, and hands the sections to the menu. During render, the menu converts each item into a [[ListItemButton]], passing on the icon, tint, selected flag and trailing element. The menu adds the click handler and the highlighted look itself.

## Items

Declared as `pub struct MenuItem`.

Members:

- `pub fn new(label: impl Into<SharedString>) -> Self` — public method, returns `Self`.
- `pub fn icon(mut self, icon: Glyph) -> Self` — public method, returns `Self`.
- `pub fn tint(mut self, tint: Option<Hsla>) -> Self` — the color of the icon; see `ListItemButton::tint`.
- `pub fn selected(mut self, selected: bool) -> Self` — mark the row as the choice in effect.
- `pub fn trailing(mut self, trailing: impl IntoElement) -> Self` — something at the far end of the row.

## Depends on

- [[Glyph]] — uses `Glyph`

## Used by

- [[Menu Module]] — from `MenuSection`, `items`
- [[Menu]] — from `render`

## Tested by

4 tests inline in `src/menu.rs`.

```sh
cargo test -p gpui-mui --lib menu::
```

## What the tests protect

The tests in `src/menu.rs` run in the same file as `MenuItem` but do not touch it. They check `step` and two sizes. No test builds a `MenuItem`, calls its setters, or checks that `Menu::render` passes the icon, tint, selected flag and trailing element on to the row. A mistake there, such as dropping the tint, would pass every test.

## Gotchas

- `selected` marks the choice in effect and gives the row the selected look. It is not the keyboard highlight, which the menu keeps separately.
- An item has no click handler of its own. The menu reports a choice by the item's place, counted through all sections.
- The item has no motion of its own. The entrance and the row's springs belong to [[Menu]] and [[ListItemButton]].
- The scrollbar added in 0.3.1 belongs to the menu's list, not to the item; an item never sees it.

## See also

- [[_index]]
- [[Menu Module]]
