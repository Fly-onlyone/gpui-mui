---
tags: [core, gpui-mui]
---

# Button

> A button with a label, and optionally an icon before it.

## What it does

`Button` is a labeled button, with an optional icon before the text, modeled on MUI's `Button`. It comes in three kinds (outlined by default, contained and text), two tones (primary and error) and two sizes. A host builds one with `Button::new(id)`, chains setters such as `label`, `contained` or `small`, and gives it an `on_click` handler.

## Source

- `src/button.rs` — definition of `Button`

## How it works

`render` creates a `Base` state from the button's id. It then picks target colors for fill, text and border from the kind, the tone's palette, and whether the button is hovered or disabled. Fill and border move toward them with eased transitions. A contained button also gets a spring that raises it one pixel on hover and a press value that darkens it and sinks it. Its shadows come from `glow`. Outlined and text buttons fill up with a tint instead.

The element is a row with MUI's padding for the chosen size, a 64 pixel minimum width and an 8 pixel gap after the icon. A keyboard focus ring is added as a shadow. A tooltip is attached when one is set. The finished element goes through `Base::attach`, which adds hover, press, keyboard and ripple handling.

## Items

Declared as `pub struct Button`.

Members:

- `pub fn new(id: impl Into<ElementId>) -> Self` — A button with no label, no icon and no click handler: outlined, primary, medium and enabled. `id` keys its hover, focus and animation state.
- `pub fn label(mut self, label: impl Into<SharedString>) -> Self` — the text of the button.
- `pub fn icon(mut self, icon: Glyph) -> Self` — MUI's `startIcon`.
- `pub fn contained(mut self) -> Self` — draw the button filled, as the main action.
- `pub fn text(mut self) -> Self` — draw the button as text only, with no border and no fill.
- `pub fn error(mut self) -> Self` — draw the button in the error color in place of the primary one.
- `pub fn small(mut self) -> Self` — draw the button at MUI's small size.
- `pub fn disabled(mut self, disabled: bool) -> Self` — A disabled button takes no click and is drawn in the disabled colors.
- `pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self` — show `text` as a tooltip when the pointer rests on the button.
- `on_click` — what to do when the button is clicked. A disabled button does not call it.
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — draws the button in its kind, tone and scale, with the hover, press, focus and ripple effects.

## Depends on

- [[Button Module]] — uses `HOVER_TIME`, `ICON_GAP`, `Kind`, `LIFT`
- [[Base Module]] — uses `Ink`, `OnClick`, `focus_ring`, `new`
- [[Interaction Module]] — uses `current`, `lift`, `pressed`
- [[Tokens Module]] — uses `spec`, `states`
- [[Feedback Module]] — uses `tooltip`
- [[Scale Module]] — uses `px`
- [[Glyph]] — uses `Glyph`

## Used by

- [[Snackbar Module]] — from `snackbar`

## Tested by

4 tests inline in `src/button.rs`.

```sh
cargo test -p gpui-mui --lib button::
```

## What the tests protect

The tests do not build a `Button`. They hold what it is made from: the height and padding of each kind and size from `Metrics::of`, with the kind changing the width and never the height, the icon sizes, and the shadows of `glow` that a contained button uses at rest, hovered and pressed, with no negative blur from an overshooting spring.

Not tested: `render`, the labels, tones, disabled state, tooltip, click handling and the focus ring. A change to what a click does, or to a color, would pass every test.

## Gotchas

- The `id` keys all the button's state. Two buttons with the same id share hover, focus and animation.
- A disabled button ignores clicks and shows no ripple, but still shows its label.
- A start icon is pulled into the left padding, and an outlined button's border width is taken out of its padding, so size does not change between kinds.
- The hover and press springs are built with `SpringPolicy::policy` from [[Motion Module]], so the motion factor of GPUI Kinetic stretches them like every other motion. The trait must be in scope for the call.

## See also

- [[_index]]
- [[Button Module]]
