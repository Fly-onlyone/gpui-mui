---
tags: [core, gpui-mui]
---

# IconButton

> A round button that is only an icon.

## What it does

`IconButton` is a round button that shows only an icon, modeled on MUI's `IconButton`. It is used for close buttons, toolbar actions and any control where a label would be too much. It can be switched on (`toggled`), tinted, made small, disabled, given a tooltip and taken out of the Tab order.

## Source

- `src/button.rs` — definition of `IconButton`

## How it works

`render` takes its state from [[Base Module]], and applies `set_tab_stop` so the button can be left out of the Tab order. The icon color is the theme's action color (white on dark themes, black at 54% on light), the tint if one is set, a faded color when disabled, or a brightened primary when toggled.

The round fill under the icon eases between rest, hover and toggled states. A spring grows the icon a little and brightens it under the pointer. When pressed, the icon sinks a pixel with a transform, because GPUI can move an icon but not scale or move the button element itself. The size is the icon plus padding on each side from `icon_button_metrics`: 40 pixels medium and 28 small. `Base::attach` adds a centered ripple, clicks and keyboard handling.

## Items

Declared as `pub struct IconButton`.

Members:

- `pub fn new(id: impl Into<ElementId>, icon: Glyph) -> Self` — an enabled, untoggled icon button of medium size that shows `icon`. `id` keys its hover, focus and animation state.
- `pub fn tab_stop(mut self, tab_stop: bool) -> Self` — whether Tab stops at the button; it does unless told otherwise. A button inside a control that is one tab stop of its own, such as the close button of a tab in a row of `Tabs`, is left out, as MUI leaves an element out with `tabIndex={-1}`: the pointer still presses it, and a press with the pointer never gives focus.
- `pub fn toggled(mut self, toggled: bool) -> Self` — show the button as switched on, such as the button of a pane that is open.
- `pub fn small(mut self) -> Self` — draw the button at MUI's small size.
- `pub fn tint(mut self, tint: Option<Hsla>) -> Self` — draw the icon, its hover fill and its ripple in this color in place of MUI's `action.active`. A disabled button stays neutral.
- `pub fn disabled(mut self, disabled: bool) -> Self` — A disabled button takes no click and is drawn in the disabled colors.
- `pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self` — show `text` as a tooltip when the pointer rests on the button.
- `on_click` — what to do when the button is clicked. A disabled button does not call it.
- `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement` — draws the icon button with the hover, press, focus and ripple effects.

## Depends on

- [[Base Module]] — uses `Ink`, `OnClick`, `focus_ring`, `new`
- [[Interaction Module]] — uses `current`, `lift`, `pressed`
- [[Button Module]] — uses `Scale`, `icon_button_metrics`
- [[Tokens Module]] — uses `easing`, `states`
- [[Feedback Module]] — uses `tooltip`
- [[Scale Module]] — uses `px`
- [[Curve Module]] — uses `EASE_IN_OUT`
- [[Duration Module]] — uses `SHORTEST`

## Used by

- [[Base Module]] — from `new`, `set_tab_stop`
- [[Snackbar Module]] — from `snackbar`

## Tested by

4 tests inline in `src/button.rs`.

```sh
cargo test -p gpui-mui --lib button::
```

## What the tests protect

One test reaches `IconButton`, through `icon_button_metrics`: the icon is 20 pixels at the small size and the whole button 28 pixels, and at medium the button is 40 pixels, the icon plus padding on both sides. Nothing builds the button itself. The toggled and tinted colors, the disabled look, the tab stop switch, the tooltip layer, the pressed sink and the click handling have no test.

## Gotchas

- A tooltip sits on its own inner layer, named after its text. GPUI keeps a pending tooltip with its element until the pointer moves, so a button whose press changes its text, such as a toggle, would show the old text. A new text makes a new layer, and the old tooltip goes with it.
- `tab_stop(false)` removes only the Tab stop. The pointer still presses the button, and a pointer press never gives it focus.
- A disabled button ignores clicks and stays neutral, even with a tint set.
- The icon's spring is made with `SpringPolicy::policy` from [[Motion Module]], so the motion factor of GPUI Kinetic stretches it.

## See also

- [[_index]]
- [[Button Module]]
