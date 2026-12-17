---
tags: [core, gpui-mui]
---

# Menu

> A menu that hangs under `anchor`.

## What it does

`Menu` is the popup list of choices that hangs under a control, such as the options of a select. A host builds it with an id, the control's bounds and a focus handle, adds `MenuSection`s of [[MenuItem]]s, and sets callbacks for choosing, highlighting and closing. The host keeps whether the menu is open and which row is highlighted.

## Source

- `src/menu.rs` — definition of `Menu`

## How it works

`render` turns the sections into rows. Each section may add a subheader or a divider, and each item becomes a [[ListItemButton]] that can be selected or highlighted. The rows go in a scrolling list on a paper at elevation 8, with a vertical scrollbar beside it (a relative wrapper, one shared scroll handle) so a list that ends on a whole row still shows that more rows follow. The paper plays the entrance of `Enter::menu` from [[Motion Module]], a short drop on the snappy spring. It is anchored under the control, aligned to its start or end edge, and kept inside the window.

When `open` is true, the paper takes keys through the focus handle: the arrow keys, Home and End call `on_highlight` with the new row, Enter and Space call `on_select`, and Escape calls `on_close`. A full-window invisible scrim catches presses outside the paper and calls `on_close`. The `shown` value fades the whole menu while it closes.

## Items

Declared as `pub struct Menu`.

Members:

- `pub fn new(id: impl Into<SharedString>, anchor: Bounds<Pixels>, focus: &FocusHandle) -> Self` — `focus` is the handle the menu takes its keys through; give it the focus when the menu opens.
- `pub fn section(mut self, section: MenuSection) -> Self` — public method, returns `Self`; called by `Menu::render`, `menu`.
- `pub fn width(mut self, width: f32) -> Self` — the width of the menu, in pixels.
- `pub fn align(mut self, align: Align) -> Self` — which edge of the anchor the menu lines up with.
- `pub fn highlighted(mut self, highlighted: usize) -> Self` — the row the keys act on, counted through every section.
- `pub fn open(mut self, open: bool) -> Self` — whether the menu takes input. A menu that is fading out is still drawn, with `open` false.
- `pub fn shown(mut self, shown: f32) -> Self` — how visible the menu is, from 0 to 1, while it closes.
- `pub fn on_select(mut self, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self` — called with a row's place when it is clicked or chosen with a key.
- `on_highlight` — called with the row a key moved the highlight to.
- `pub fn on_close(mut self, on_close: impl Fn(&mut Window, &mut App) + 'static) -> Self` — called on Escape and on a click outside the menu.
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — public method, returns `impl IntoElement`.

## Depends on

- [[Menu Module]] — uses `Align`, `DIVIDER_MARGIN`, `ELEVATION`, `GAP`
- [[ListItemButton]] — uses `icon`, `new`, `trailing`
- [[Surfaces Module]] — uses `divider`, `paper`
- [[MenuItem]] — uses `selected`, `tint`
- [[gpui-mui]] — uses `menu`
- [[List Module]] — uses `subheader`
- [[Scale Module]] — uses `px`

## Used by

- [[Select Module]] — from `menu`

## Tested by

4 tests inline in `src/menu.rs`.

```sh
cargo test -p gpui-mui --lib menu::
```

## What the tests protect

No test builds a `Menu`. The tests in `src/menu.rs` check only the free function `step`, which `Menu::render` calls from its key handler: the highlight wraps at both ends, Home and End go to the first and last row, a stale index counts as the last row, and an empty menu answers 0. They also fix two MUI sizes the menu relies on, the row height and the 96 pixel height inset.

Not protected: what `Menu` itself promises. Nothing checks that Enter and Space call `on_select`, that Escape or a press on the scrim calls `on_close`, that a menu with `open(false)` ignores input, that the highlight is counted across sections, that the paper aligns to the start or end edge, or that it stays inside the window.

## Gotchas

- `highlighted` counts rows through all sections, not within one section.
- A highlight index past the end is clamped to the last row.
- With `open(false)` the menu is drawn but takes no input, so the owner can fade it out.
- The default width is 300 pixels, not the width of the widest row as in MUI.
- The default alignment is the end edge. A select should use `Align::Start`.

## See also

- [[_index]]
- [[Menu Module]]
