---
tags: [core, gpui-mui, module]
---

# Autocomplete Module

> `Autocomplete`'s list: the choices that hang under a text field while it is typed in.

## What it does

This module draws the suggestion list that hangs under a text field while a person types, as in MUI's `Autocomplete`. It is only the list: the host owns the field, the text, the open state and which row is highlighted.

A host builds a `Listbox` with the field's bounds, adds `Group`s of `Choice`s, says which row is highlighted and gives an `on_select` handler. The list is as wide as the field, at most 40% of the window high, and scrolls. When no group holds a choice, it shows a quiet line such as "No options".

## Source

- `src/autocomplete.rs` — module `gpui_mui::autocomplete`

## How it works

`Listbox::render` walks the groups in order. A group with no choices is skipped. Each non-empty group adds a heading from `list::subheader`, then one `ListItemButton` for each choice. Rows are numbered across all groups, so the index given to `on_select` counts only choices, not headings.

The rows sit in a div capped at 40% of the window height that scrolls. That div is wrapped in a relative div, and a vertical scrollbar is laid beside it on the same scroll handle, so a list that stops on a whole row still shows that more suggestions are below.

The scroll position lives in a keyed state, `Scroll`. When the highlighted row changes, `render` calls `scroll_to_item` once with the row's place among the children, headings included. That keeps the arrow keys in view without fighting the user's own scrolling on later frames.

The surface is a `surfaces::paper` at elevation 8. In a dark theme, `lift` decides how much white to blend over the popover color, as MUI's overlay does. It starts at MUI's share for that elevation (about 12%) and lowers it in half-point steps until every text that was readable on the plain surface still reaches the AA contrast ratio. In a light theme the plain popover color is used.

The paper plays the menu entrance, `Enter::menu()`, which comes from the `EnterPresets` trait of the motion module and is a short drop on the snappy spring. It is wrapped in `anchored` and `deferred`. It attaches to the field's bottom-left corner, sits 4 pixels below, and snaps into the window with a 16 pixel margin. A left press on the paper calls `prevent_default` and stops propagation, so the field keeps the focus.

## Items

- `const ELEVATION: usize` — the list is raised as the host's menus are (`Popover.js`: elevation 8). `Autocomplete.js` gives its `Paper` no elevation of its own, so `Paper.js` defaults to 1, and at 1 the list did not stand out from a page of rows like its own: on Home the projects showed cut off right under the suggestions and the two read as one doubled list.
- `fn overlay_alpha(elevation: usize) -> f32` — `styles/getOverlayAlpha.js`: how much white `Paper.js` lays over a raised surface in a dark theme, `4.5 * ln(elevation + 1) + 2` percent. A shadow hardly shows on a dark page, so there the lighter surface is what lifts the list off it: 12% at elevation 8.
- `pub fn lift(surface: Rgb, texts: &[Rgb]) -> f32` — how much white the list's surface takes in a dark theme. `surface` is the opaque color the list would have without the lift, and `texts` are the colors drawn on it (all as sRGB, channels `0.0..=1.0`). The result is the share of white laid over `surface`, from `0.0` (no lift) up to MUI's share for the list's elevation (12% at elevation 8); pass it to `contrast::over(contrast::WHITE, share, surface)` for the lifted color. The share is the largest one in that range, in steps of 0.5 percentage points down from MUI's, at which every text in `texts` that reaches `contrast::AA` on `surface` still reaches it on the lifted surface. So lifting never makes a text that was readable fall under AA: in the worst case the share falls to `0.0`. A text that is under AA on `surface` already is ignored, and does not hold the share down. The quiet second line of a row is the first to hold it down: at MUI's 12% it fell under AA in Everforest Dark.
- `fn rgb(color: Hsla) -> Rgb` — A theme color as the contrast module takes it.
- `const HEIGHT_SHARE: f32` — `Autocomplete.js`, listbox: `maxHeight: '40vh'`.
- `const LIST_PADDING: f32` — `Autocomplete.js`, listbox: `padding: '8px 0'`.
- `const EMPTY_PADDING: (f32, f32)` — `Autocomplete.js`, `noOptions`: `padding: '14px 16px'`.
- `const GAP: f32` — between the field and the list. MUI's popper touches the field; the host's menus hang 4 pixels under theirs, and so does this list.
- `const WINDOW_MARGIN: f32` — `Popover.js`: `marginThreshold = 16`, the least distance to the window's edge, as for the host's menus.
- `type OnIndex = Rc<dyn Fn(usize, &mut Window, &mut App)>` — what a chosen row does: it is given the row's place in the list.
- `pub struct Choice` — one choice.
- `pub struct Group` — choices under one heading.
- [[Listbox]] — the list under a field.
- `struct Scroll` — the scroll position of a list, and the row it last brought into view.

## Depends on

- [[Contrast Module]] — uses `AA`, `Rgb`, `WHITE`, `over`
- [[Glyph]] — uses `Glyph`

## Used by

- [[Listbox]] — from `Listbox`, `group`, `render`

## Tested by

1 test inline in `src/autocomplete.rs`.

```sh
cargo test -p gpui-mui --lib autocomplete::
```

## What the tests protect

One test holds the dark-theme overlay formula: no lift at elevation 0, and about 5% at elevation 1, 12% at 8 and 16% at 24, the values of Material UI's overlay table. It also checks that the list's own elevation lifts more than a plain paper.

Nothing else here is tested. The `lift` search that lowers the white share until text stays at AA, the layout of groups and headings, the row numbering passed to `on_select`, the empty state and the scroll handling have no test. Those need a window or a theme, so a change to them would pass the tests unnoticed.

## Gotchas

- Nothing covers the window behind the list, unlike a menu. The field must still take presses, so the host has to close the list itself when the field loses focus.
- The host keeps the highlighted index and handles arrow keys and Enter. The list only draws the highlight and reports clicks.
- `lift` can return `0.0`. In some dark themes the quiet second line of a row would fall under AA at the full 12%, so the surface is then not lifted at all.
- Rows are always the dense list's height, and group headings do not stick while scrolling, because GPUI has no sticky position.
- The element ids come from the `id` given to `Listbox::new`; two lists open at once need different ids.

## See also

- [[_index]]
- [[gpui-mui]]
