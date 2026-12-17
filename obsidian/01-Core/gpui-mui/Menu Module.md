---
tags: [core, gpui-mui, module]
---

# Menu Module

> `Menu`: a short list of choices that opens beside the control that asked for it.

## What it does

This module draws a menu: a short list of choices that opens next to the control that asked for it, as MUI's `Menu` does. It also holds `AnchorBounds`, which tells a menu where its control is, and `step`, the rule for moving the highlighted row with the keys. The owner of the menu keeps all state: whether it is open, which row is highlighted, and the focus handle that receives the keys. The menu is a view of that state and reports events through callbacks.

## Source

- `src/menu.rs` — module `gpui_mui::menu`

## How it works

An owner wraps its control in `AnchorBounds::track`. That records the control's bounds after each paint, and calls a `moved` callback when they change, so the menu can be placed from the first frame.

`Menu::render` builds rows from `MenuSection`s: a heading for a labeled section, or a divider between unlabeled ones. Each `MenuItem` becomes a [[ListItemButton]]. The rows sit in a scrolling div on a raised paper, no taller than the window minus 96 pixels. That div is wrapped in a relative div, and a vertical scrollbar from the kit's `ScrollableElement` is laid beside it, tied to the same scroll handle. A list that ends on a whole row used to show nothing about the rows below it; the bar shows that the list goes on. When the highlight changes, the list scrolls that row into view. The paper plays the entrance `Enter::menu()` from the `EnterPresets` trait of [[Motion Module]]: a short drop on the snappy spring.

While open, the paper tracks the owner's focus handle and handles keys. Down, Up, Home and End call `step` and report the new row through `on_highlight`. Enter or Space call `on_select`; Escape calls `on_close`. A click on a row calls `on_select`. Behind the paper sits an invisible full-window scrim that takes any button press and calls `on_close`. The paper is anchored under the control, 4 pixels below, aligned to its left or right edge and kept 16 pixels inside the window.

## Items

- `const ELEVATION: usize` — `Popover.js`: `elevation = 8`.
- `const WINDOW_MARGIN: f32` — `Popover.js`: `marginThreshold = 16`, the least distance to the window's edge.
- `const HEIGHT_INSET: f32` — `Menu.js`: `maxHeight: 'calc(100% - 96px)'`.
- `const LIST_PADDING: f32` — `List.js`: `paddingTop: 8, paddingBottom: 8`.
- `const DIVIDER_MARGIN: f32` — above and below the line between two groups with no heading.
- `const GAP: f32` — between the anchor and the menu. MUI lays a menu over its anchor; here it hangs under it, so the control that opened it stays in view.
- `const WIDTH: f32` — MUI sizes a menu to its widest row. A row here is a flex line that truncates, so the menu has a width of its own.
- `type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>` — what a chosen row does: it is given the row's place in the menu.
- `pub enum Key` — A key that moves the highlight.
- `pub fn step(current: usize, count: usize, key: Key) -> usize` — the row the highlight moves to from `current` in a menu of `count` rows. `MenuList.js`: `disableListWrap = false`, so it wraps at both ends.
- `pub struct AnchorBounds` — where a control is in the window, so that a menu can open beside it. Wrap the control with `AnchorBounds::track`; its bounds are then known from the first frame it is drawn in.
- [[MenuItem]] — one choice.
- `pub struct MenuSection` — A group of choices, under a heading when it has one.
- `pub enum Align` — which edge of its anchor a menu lines up with.
- [[Menu]] — A menu that hangs under `anchor`.
- `struct Scroll` — the scroll position of a menu, and the row it last brought into view.

And 1 more private item with no comment.

## Depends on

- [[Host]] — uses `set`
- [[MenuItem]] — uses `MenuItem`

## Used by

- [[Menu]] — from `Menu`, `align`, `new`, `render`
- [[Tabs Module]] — from `focus_key`, `focus_target`
- [[Select Module]] — from `menu`

## Tested by

4 tests inline in `src/menu.rs`.

```sh
cargo test -p gpui-mui --lib menu::
```

## What the tests protect

The tests inline in `src/menu.rs` pin down `step`, the rule for moving the highlight. It wraps at both ends on Down and Up, Home goes to the first row and End to the last, an index past the end counts as the last row so a stale highlight never panics, and an empty menu always answers 0. A fourth test ties two sizes to MUI's numbers: `list::ROW_HEIGHT` is 6 + 24 + 6 pixels, and the height inset is twice 48.

Not protected: everything that draws or reacts. `Menu::render`, the key handler, the scrim that closes the menu, the `open(false)` state that takes no input, `AnchorBounds::track`, the section headings and dividers, and the placement under the anchor have no test. A change to which key selects a row, or to what Escape does, would pass.

## Gotchas

- `step` wraps at both ends and clamps a stale index to the last row, so an old highlight never panics.
- A closing menu is still drawn with `open(false)` and a falling `shown`. In that state it takes no keys or clicks, and the scrim stops closing it again.
- The menu does not close on Tab itself. The owner must close it when its focus handle loses focus.
- Typing a letter does not jump to a row, and group headings do not stick while scrolling.
- The owner must give the focus handle focus when the menu opens, or the keys go nowhere.
- The scrollbar needs the relative wrapper around the rows and the same `ScrollHandle` on both. Drop either and the bar does not show or does not follow the list.

## See also

- [[_index]]
- [[gpui-mui]]
