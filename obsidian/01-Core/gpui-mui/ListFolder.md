---
tags: [core, gpui-mui]
---

# ListFolder

> A row that opens and closes the rows under it.

## What it does

`ListFolder` is a row that opens and closes the rows under it, like a folder in a file tree. The header is a [[ListItemButton]] with an icon, a label and an arrow. Rows added with `rows` appear below it when the folder is open.

The folder does not remember whether it is open. The caller says so with `ListFolder::open` in every frame, and a press on the header asks for a change through `ListFolder::on_toggle`. The folder only animates between the two states.

## Source

- `src/list.rs` — definition of `ListFolder`

## How it works

`render` starts a transition between 0 (closed) and 1 (open) over Material UI's standard duration with the ease-in-out curve, stretched by the motion factor. The value it returns, `shown`, drives two things: the half turn of the arrow, as in Material UI's `ExpandMore`, and the reveal of the rows, as in its `Collapse`.

The header is a `ListItemButton` built with the folder's icon, tint and found range. Its press handler is the folder's `on_toggle`. The rows are wrapped in a `MotionReveal` that shows the share `shown`.

While the folder is closed and at rest, with `shown` at 0, the rows are not built at all, so a long closed folder costs nothing.

## Items

Declared as `pub struct ListFolder`.

Members:

- `new` — `arrow` points down; it turns to point up while the folder is open.
- `pub fn tint(mut self, tint: Option<Hsla>) -> Self` — the hue of the folder's icon; see `ListItemButton::tint`.
- `pub fn found(mut self, range: Option<std::ops::Range<usize>>) -> Self` — wash the part `range` of the folder's label; see `ListItemButton::found`.
- `pub fn open(mut self, open: bool) -> Self` — whether the folder is open in this frame. A change slides its rows in or out.
- `on_toggle` — what a press on the folder's header does: open or close it. Without one, the header shows the folder as it is and a press changes nothing.
- `pub fn rows(mut self, rows: impl IntoIterator<Item = ListItemButton>) -> Self` — public method, returns `Self`; called by `ListFolder::render`.
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — public method, returns `impl IntoElement`.

## Depends on

- [[ListItemButton]] — uses `ListItemButton`, `icon`, `new`, `trailing`
- [[Base Module]] — uses `OnClick`
- [[List Module]] — uses `ICON`
- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`
- [[Curve Module]] — uses `EASE_IN_OUT`
- [[Duration Module]] — uses `STANDARD`
- [[Glyph]] — uses `Glyph`

## Tested by

7 tests inline in `src/list.rs`.

```sh
cargo test -p gpui-mui --lib list::
```

## What the tests protect

No test builds or renders a `ListFolder`. The tests inline in `src/list.rs` reach this file but check only its helpers: `offset_to_show`, `fill`, `icon_color`, `bar_glow` and `bar_place`. Through the folder's header row, they pin down how its [[ListItemButton]] tints an icon and how its selected bar moves.

Nothing protects what the folder promises: that the rows appear only while it is open or still animating, that the arrow turns half a turn, that `on_toggle` is the header's press handler, or that a folder without `on_toggle` ignores presses. A change to the transition, the `MotionReveal` wrapping or the id scheme would pass every test.

## Gotchas

- The caller must keep the open state and pass it each frame. A folder with no `on_toggle` shows the state it is given, and a press changes nothing.
- The arrow given to `new` must point down. The folder turns it to point up when open.
- The id of the folder is the base of the ids of its header, its transition and its rows, so two folders in one window need two ids.

## See also

- [[_index]]
- [[List Module]]
