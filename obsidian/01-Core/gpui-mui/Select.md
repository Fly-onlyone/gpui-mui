---
tags: [core, gpui-mui]
---

# Select

> A setting with a few named values, one of them in effect.

## What it does

The closed control of a Material UI Select: a bordered box that shows the label of the choice in effect, an optional icon before it, and a drop-down arrow. It does not hold the list or the selected value itself. The owner passes the label and handles `on_click` to open a list, which [[Select Module]] builds as a menu. Build one with `Select::new` and chain `icon`, `open`, `disabled`, `on_click` and `typeahead`.

## Source

- `src/select.rs` — definition of `Select`

## How it works

`render` makes the shared base with `Base::new` from [[Base Module]], looks up the typing state kept under the select's id, and updates it with the focus. It picks the outline color: disabled, active (open or focused), hovered, or plain. The outline and a second inner line fade between colors with a transition. It lays out the label, which is cut short with an ellipsis, and the arrow fixed at the right edge.

The click handler is wrapped. A Space key press is dropped while a typed word is under way; otherwise the word is reset and the owner's `on_click` runs. If `takes_typing` is true, the element also listens for key downs and passes them to [[Typeahead]].

## Items

Declared as `pub struct Select`.

Members:

- `pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self` — `value` is the label of the choice in effect.
- `typeahead` — let typing choose while the list is closed; without this a select leaves typed keys alone. `labels` are the labels of all the choices, in the order of the list, and `selected` the place of the one in effect; `on_choose` is called with the place of the one typing found. It is called on every key that finds another choice, so "dark" typed quickly can choose three in a row. Ask for this only where a choice is cheap, takes effect before the next key and gives the same result when made twice: a choice that starts a request whose answer comes back later, in any order, can leave the setting on one choice and the control on another.
- `pub fn icon(mut self, icon: Glyph, tint: Option<Hsla>) -> Self` — the icon of the choice in effect, before its label, as its row in the list has it. `tint` is its color; without one it takes the color of the arrow.
- `pub fn open(mut self, open: bool) -> Self` — whether its list is open: the control then looks focused.
- `pub fn disabled(mut self, disabled: bool) -> Self` — public method, returns `Self`.
- `on_click` — called when the list of choices is asked for.
- `fn takes_typing(&self) -> bool` — whether typed keys choose: only on a closed, enabled select whose owner asked for it (`typeahead`).
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — public method, returns `impl IntoElement`.

## Depends on

- [[Select Module]] — uses `ARROW`, `ARROW_RIGHT`, `ARROW_ROOM`, `FONT`
- [[Base Module]] — uses `Ink`, `OnClick`, `focus_ring`, `handle`
- [[Typeahead]] — uses `active`, `follow_focus`, `press`, `reset`
- [[Tokens Module]] — uses `easing`, `states`
- [[Interaction Module]] — uses `current`
- [[Scale Module]] — uses `px`
- [[Text Field Module]] — uses `HEIGHT`
- [[Curve Module]] — uses `EASE_OUT`

## Tested by

15 tests inline in `src/select.rs`.

```sh
cargo test -p gpui-mui --lib select::
```

## What the tests protect

Two tests reach `Select` itself. One checks `takes_typing`: it is off unless the owner called `typeahead`, on for an enabled closed select, and off when the list is open or the select is disabled. Another pins the layout numbers: the arrow keeps one pixel of its reserved room, sits on the middle line, and the height is 40, the same as a text field.

Not protected: `render` is never run. Nothing checks the outline color for disabled, open, focused or hovered, the second inner line, the icon tint, the truncated label, or the wrapped click handler that ignores a Space while a word is under way and resets the word otherwise. The key handler that calls `on_choose` and swallows keys is also untested, as is the `Typed` outcome mapping. The typing rules live in [[Typeahead]] and are tested there.

## Gotchas

- `takes_typing` is true only for an enabled, closed select whose owner called `typeahead`. An open list has keys of its own.
- `typeahead` calls `on_choose` on every key that finds another choice. A choice that starts a slow request can leave the setting and the control on different choices.
- The `selected` place given to `typeahead` is read at render time, so the owner must re-render with the new choice for the next key to start from it.
- The select never shows a ripple.

## See also

- [[_index]]
- [[Select Module]]
