---
tags: [core, gpui-mui]
---

# ListItemButton

> A row that can be pressed.

## What it does

`ListItemButton` is one pressable row of a list, modeled on MUI's dense `ListItemButton`. It can carry an icon, a second quiet line, something at its start or end, a nesting level, a selected state and a highlighted state for key navigation. It is the row used inside [[Menu]], the autocomplete list and `ListFolder`.

## Source

- `src/list.rs` — definition of `ListItemButton`

## How it works

`render` gets its hover and press state from [[Base Module]]. The row counts as hovered when the pointer is over it or when it is `highlighted`, which is how a menu shows the row the keys act on. The fill, the shift to the right, the icon's growth, and the selected bar each move on their own eased value or spring.

The row is 36 pixels high, or 52 with a `secondary` line. It is indented 16 pixels for each `level`. A selected row gets a semibold label in an accent color and a glowing bar on its left edge. The label can show a highlighted range through `found`. Optional `leading` and `trailing` elements sit at the ends.

`placed` stores the row's bounds every frame so the owner of a list can scroll to it. The element goes through `Base::attach` for clicks and the ripple, then through `secondary` for right and middle button presses.

## Items

Declared as `pub struct ListItemButton`.

Members:

- `pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self` — public method, returns `Self`; called by `ListFolder::render`, `Listbox::render`, `Menu::render`.
- `pub fn icon(mut self, icon: Glyph) -> Self` — public method, returns `Self`; called by `ListItemButton::render`, `Menu::render`.
- `pub fn tint(mut self, tint: Option<Hsla>) -> Self` — draw the icon in this color at rest, under the pointer and when selected, in place of the muted color that turns primary. The row's fill, bar and ripple stay primary.
- `pub fn selected(mut self, selected: bool) -> Self` — public method, returns `Self`; called by `ListItemButton::render`.
- `pub fn highlighted(mut self, highlighted: bool) -> Self` — draw the row as if the pointer were over it: the row the keys act on in a menu, MUI's `focusVisible`.
- `pub fn level(mut self, level: usize) -> Self` — how deeply the row is nested: 0 for a top row.
- `pub fn found(mut self, range: Option<std::ops::Range<usize>>) -> Self` — wash the part `range` of the label (a byte range of it) as text a search found (`interaction::found`, over the sidebar's surface, where the filtered list is). A range that is not one of the label is left out.
- `pub fn code(mut self, code: bool) -> Self` — set the label in the code font.
- `pub fn secondary(mut self, text: impl Into<SharedString>) -> Self` — A second, quieter line under the label: MUI's `secondary` text. The row grows to hold it.
- `pub fn leading(mut self, leading: impl IntoElement) -> Self` — something at the start of the row, before the icon, such as the checkbox of a list whose rows can be selected: MUI's `ListItemIcon` holding a `Checkbox`. A control there takes its own clicks.
- `pub fn trailing(mut self, trailing: impl IntoElement) -> Self` — something at the far end of the row, such as a folder's arrow.
- `on_click` — public method, returns `Self`.
- `on_secondary` — what a press of the right or the middle button on the row does, such as opening a menu where it was.
- `pub fn placed(mut self, placed: Option<Placed>) -> Self` — report where the row is drawn, in each frame, so that the list it is in can be scrolled to it.
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — public method, returns `impl IntoElement`.

## Depends on

- [[List Module]] — uses `FONT`, `ICON`, `ICON_GAP`, `INDENT`
- [[Base Module]] — uses `Ink`, `OnClick`, `OnSecondary`, `focus_ring`
- [[Interaction Module]] — uses `current`, `found`, `lift`, `pressed`
- [[Host]] — uses `of`, `set`
- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`
- [[Curve Module]] — uses `EASE_IN_OUT`
- [[Duration Module]] — uses `SHORTEST`

## Used by

- [[ListFolder]] — from `ListFolder`, `render`, `rows`
- [[Listbox]] — from `render`
- [[Menu]] — from `render`

## Tested by

7 tests inline in `src/list.rs`.

```sh
cargo test -p gpui-mui --lib list::
```

## What the tests protect

The tests inline in `src/list.rs` check the row's pure helpers. The fill's opacity equals the dark `Interaction` strength for each of rest, hover, selected and selected-and-hovered. A tinted icon keeps its hue and saturation at rest, hovered and selected, with or without a lift, while an untinted icon is muted, primary or the accent. The selected bar is shorter than a row, has three non-inset glow layers, and `bar_place` is at its place at 1, out of sight at 0, and never negative or taller than the row when the spring overshoots. `offset_to_show` is checked for a row in view, below it and above it.

Not protected: `render` itself. No test checks the 36 and 52 pixel heights, the indent per `level`, the `found` range filter that drops bad ranges, the `highlighted` hover look, the `leading` and `trailing` slots, the click and secondary-press wiring, or that `placed` is filled each frame. These can change with every test still green.

## Gotchas

- A `leading` control, such as a checkbox, takes its own clicks; they do not reach the row's click handler.
- `highlighted` only draws the hover look. It does not move focus or make the row respond to keys.
- A `tint` keeps the icon's hue in every state, but the fill, bar and ripple stay in the primary color.
- A `found` range that is empty, past the label, or not on character boundaries is dropped silently.
- The row's springs are made with `SpringPolicy::policy` from [[Motion Module]], so the motion factor of GPUI Kinetic stretches them.

## See also

- [[_index]]
- [[List Module]]
