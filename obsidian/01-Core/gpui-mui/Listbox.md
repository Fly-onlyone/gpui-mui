---
tags: [core, gpui-mui]
---

# Listbox

> The list under a field.

## What it does

`Listbox` is the list that hangs under a text field while the user types, such as the choices of an autocomplete. A caller gives it the bounds of the field as the anchor and adds `Group`s of choices, each with an icon, a label and an optional second line. Rows are counted across the groups, in order, so a row's place is its number in the whole list.

The caller keeps which row is highlighted, because the keys belong to the field. The listbox only draws it and calls `on_select` with a place when a row is clicked.

## Source

- `src/autocomplete.rs` — definition of `Listbox`

## How it works

`render` builds the rows: for each group that has choices it adds a subheader from [[List Module]] and then one [[ListItemButton]] for each choice. When no group has a choice it shows the text set with `empty`, which is "No options" by default.

The highlighted row is found among the list's children, headings included, and a scroll handle brings it into view once each time the highlight changes. The rows sit in a scrolling box at most 40% of the window high, on a paper at the autocomplete's elevation. A relative wrapper holds the box and a vertical scrollbar on the same scroll handle, so a list cut off at a whole row still shows that more suggestions are below. On a dark theme the paper is lifted with a white overlay whose strength keeps the text readable.

The paper is the width of the field and plays the entrance of `Enter::menu` from [[Motion Module]]. It is anchored under the field, 4 pixels below it, and kept at least 16 pixels from the window's edge.

## Items

Declared as `pub struct Listbox`.

Members:

- `pub fn new(id: impl Into<SharedString>, anchor: Bounds<Pixels>) -> Self` — `anchor` is where the field is drawn.
- `pub fn group(mut self, group: Group) -> Self` — add a group; a group with no choices is not shown.
- `pub fn highlighted(mut self, highlighted: Option<usize>) -> Self` — the row the keys act on; none while the keys act on the field.
- `pub fn empty(mut self, text: impl Into<SharedString>) -> Self` — what the list says when no group has a choice: MUI's `noOptionsText`.
- `pub fn on_select(mut self, on_select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self` — called with a row's place when it is clicked.
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — public method, returns `impl IntoElement`.

## Depends on

- [[Autocomplete Module]] — uses `ELEVATION`, `EMPTY_PADDING`, `GAP`, `Group`
- [[ListItemButton]] — uses `new`, `secondary`
- [[gpui-mui]] — uses `menu`
- [[List Module]] — uses `subheader`
- [[Scale Module]] — uses `px`
- [[Surfaces Module]] — uses `paper`

## Tested by

1 test inline in `src/autocomplete.rs`.

```sh
cargo test -p gpui-mui --lib autocomplete::
```

## What the tests protect

The one test in `src/autocomplete.rs` checks `overlay_alpha`, the share of white laid over the raised paper in a dark theme: zero at elevation 0, MUI's published values at elevations 1, 8 and 24, and more at the list's elevation than at 1. That keeps the dark-theme lift of the paper in step with MUI.

Not protected: `Listbox::render` is never run by a test. Nothing checks that rows are counted across groups, that an empty group is skipped, that the "No options" line appears, that the highlighted row is scrolled into view once per change, that `on_select` gets the right place, or the anchoring under the field. The public `lift` function, which lowers the white share until every text keeps AA contrast, has no test either, so a change there passes unnoticed.

## Gotchas

- A press on the list keeps the focus in the field: the mouse-down is stopped, so typing goes on after a click on a row.
- A group with no choices is not shown at all, heading included.
- The highlight is optional. With `None` the keys act on the field and no row is marked.
- The list is drawn through `deferred` with a priority, so it paints above the content next to the field.

## See also

- [[_index]]
- [[Autocomplete Module]]
