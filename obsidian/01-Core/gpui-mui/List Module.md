---
tags: [core, gpui-mui, module]
---

# List Module

> `List`: rows that can be pressed, a heading over a group of them, and a folder that opens and closes.

## What it does

This module holds the building blocks of a list: [[ListItemButton]], a pressable row; `subheader`, a heading over a group; and `ListFolder`, a row that opens and closes the rows under it. The anatomy follows MUI's dense list. The way a row answers the pointer is this crate's own: it shifts right, its icon grows, a selected row carries a glowing bar on its left edge, and a pressed row fills up. [[Menu]] and [[Autocomplete Module]] build their rows from these pieces.

## Source

- `src/list.rs` — module `gpui_mui::list`

## How it works

`ListItemButton::render` reads its numbers from [[Interaction Module]]. Its fill eases between rest, hover and selected through `fill`. A spring moves the row right on hover, and a second spring, on the host-chosen bar spring, grows and slides in the selected bar (`bar_place`). The bar's glow comes from `bar_glow`. `icon_color` picks the icon color: a tint keeps its hue, otherwise muted at rest, primary on hover and an accent when selected.

`ListFolder` keeps no state of its own. The caller passes `open` each frame, and the folder eases a `shown` value between 0 and 1 over MUI's standard duration. That value turns the arrow half a turn and reveals the rows. When closed and at rest, the rows are not built.

`offset_to_show` computes the smallest scroll change that brings a row into view; a row reports its place through `placed`. `subheader` draws a 48 pixel heading in the host's secondary accent.

## Items

- `pub const ROW_HEIGHT: f32` — A dense `ListItemButton`: 4 px above and below a 14 px label with MUI's 4 px text margins.
- `const TWO_LINE_HEIGHT: f32` — A dense row with MUI's `secondary` text under its label, at 12 px.
- `const INSET: f32` — `ListItemButton.js`: `paddingLeft: 16`. Half of it is the list's own inset here, so the row's fill stops short of the edges.
- `pub const ROW_START: f32` — where a top row's content starts, from the list's edge: what lines up with the rows, such as a heading's checkbox.
- `const INDENT: f32` — each level of nesting; MUI's examples indent by `pl: 4`.
- `const FONT: f32` — `Sidebar.tsx`: `fontSize: "0.875rem"`, a small icon.
- `const BAR_HEIGHT: f32` — `Sidebar.tsx`: the bar of the selected row is 24 px high. Its width, and how far a row shifts and its icon grows, are in `interaction`.
- `const BAR_TRAVEL: f32` — how far beyond its own width the bar starts when it slides in.
- `const SUBHEADER_HEIGHT: f32` — `ListSubheader.js`: `lineHeight: '48px'`, 14 px text.
- `fn fill(primary: Hsla, selected: bool, hovered: bool, look: &Interaction) -> Hsla` — how strongly the primary color fills a row.
- `fn bar_glow(color: Hsla, strength: f32) -> Vec<BoxShadow>` — the glow of the selected row's bar, in the bar's color, at `strength` times the base glow.
- `fn icon_glow(tint: Hsla, opacity: f32) -> BoxShadow` — the glow around a selected row's tinted icon.
- `icon_color` — the color of a row's icon. One with a hue of its own keeps it, made `lifted` lighter. Else it is muted at rest, primary under the pointer, and the selected label's accent while selected.
- `fn bar_place(width: f32, shown: f32) -> (f32, f32)` — where the bar of a selected row is, `shown` of the way in: its left edge and its height, centred on the row. It grows from its middle as it slides in from the left.
- `pub fn subheader(label: impl Into<SharedString>, cx: &App) -> Div` — the heading over a group of rows, in the secondary accent (`Host::secondary`, the theme's link color by default).
- [[ListItemButton]] — A row that can be pressed.
- `pub type Placed = std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>` — where a row was drawn in the last frame, in the window.
- `offset_to_show` — the scroll offset that brings `row` into a list's `view` with the least movement, from the offset `current` it was drawn at. Offsets are GPUI's: 0 at the top, negative as the list scrolls down.
- [[ListFolder]] — A row that opens and closes the rows under it.

And 4 more private items with no comment.

## Depends on

- [[Interaction Module]] — uses `Interaction`, `lift`
- [[Scale Module]] — uses `px`
- [[Host]] — uses `of`

## Used by

- [[ListItemButton]] — from `ListItemButton`, `placed`, `render`
- [[Listbox]] — from `render`
- [[ListFolder]] — from `render`
- [[Menu]] — from `render`

## Tested by

7 tests inline in `src/list.rs`.

```sh
cargo test -p gpui-mui --lib list::
```

## What the tests protect

The tests inline in `src/list.rs` check the pure helpers, not the drawn rows. They hold in place that `offset_to_show` scrolls by the least amount: not at all when the row is in view, up to the row's bottom edge when it is below, down to its top edge when it is above. They check that `fill` uses exactly the four row strengths of the dark `Interaction` set, and that `icon_color` keeps a tint's hue and saturation in every state while an untinted icon is muted, primary or accent. They check that the selected bar is shorter than a row and has three glow layers, none inset, and that `bar_place` puts the bar in place at 1, hides it left of the row at 0, and never gives a negative or over-tall height when a spring dips or overshoots.

Not protected: `ListItemButton::render`, `ListFolder::render` and `subheader` are never run by a test. Nothing checks the row height with a `secondary` line, the indent per `level`, the `found` range filter, the folder's open and closed behaviour, or the click handlers. The light `Interaction` set is not used, and `bar_glow` and `icon_glow` are checked only for shape, not color.

## Gotchas

- The bar spring starts at its target, so a row that first appears selected shows its bar at once instead of sliding.
- `ListFolder` only animates. A press on its header calls `on_toggle`, and nothing changes until the caller passes a new `open`.
- A row's fill stops 8 pixels short of the list edges, because half of MUI's 16 pixel padding is the list's own inset.
- `found` highlights are ignored unless the range lies on character boundaries of the label.
- The row springs are made with `SpringPolicy::policy` from [[Motion Module]], so the motion factor of GPUI Kinetic stretches them.

## See also

- [[_index]]
- [[gpui-mui]]
