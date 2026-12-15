---
tags: [core, gpui-mui, module]
---

# Button Module

> `Button` and `IconButton`.

## What it does

This module holds the button controls: [[Button]] (a label with an optional icon), [[IconButton]] (a round, icon-only button) and `ToggleButtonGroup` (a row of buttons with one chosen). Sizes and paddings follow MUI's `Button.js` and `IconButton.js`. The look is this crate's own: a filled button rises a pixel and glows on hover, then sinks and darkens when pressed. GPUI cannot scale an element to 97% on press, so the press is shown by color and a one pixel sink instead.

## Source

- `src/button.rs` — module `gpui_mui::button`

## How it works

Each control renders by first asking [[Base Module]] for its state (`Base::new`), then choosing target colors from kind, tone, disabled and hover. `kit::transition` eases fill and border toward those targets over `HOVER_TIME` (200 ms). `Metrics::of` and `icon_button_metrics` give the sizes in pixels.

For a contained button, `glow` builds four shadows from two eased numbers: `hover` (a spring that lifts the button by `LIFT`) and `press`. At rest it is a soft drop shadow and a thin white inner highlight. On hover the drop shadow grows and a wide halo appears. Pressed, the highlight is replaced by an inner shadow. Other kinds use `interaction::pressed` to fill up instead. How strong each state is comes from the `interaction` module.

An icon button grows and brightens its icon under the pointer with a spring, and a toggled one is filled in the primary color. `ToggleButtonGroup` makes one `Base` for each label, joins neighbours with a shared one pixel border, and rounds only the first and last. Every control ends by calling `Base::attach` with its `Ink`, which wires clicks, focus and the ripple.

## Items

- `const MIN_WIDTH: f32` — `Button.js`: the narrowest a button gets.
- `const ICON_GAP: f32` — `Button.js`, `ButtonStartIcon`: space between the icon and the label.
- `const OUTLINE: f32` — the width of the outline of an outlined button.
- `const LIFT: f32` — how far a filled button rises on hover.
- `const HOVER_TIME: Duration` — how long a state takes to show: 0.2 s, and 0.1 s once pressed.
- `pub enum Kind` — MUI's `variant`.
- `pub enum Tone` — MUI's `color`. Primary is MUI's default.
- `pub enum Scale` — MUI's `size`.
- `pub struct Metrics` — what a size comes to for a button of one kind. `Button.js`, `variants`.
- `pub fn icon_button_metrics(scale: Scale) -> (f32, f32)` — `IconButton.js`: padding around the icon, and the icon's size.
- `struct Palette` — the colors one tone gives a button.
- `fn glow(tint: Hsla, hover: f32, press: f32) -> Vec<BoxShadow>` — the shadow of a filled button, `hover` of the way to its hovered state and `press` of the way to its pressed one.
- `fn ease(time: Duration) -> kit::Transition` — private function, returns `kit::Transition`; called by `Button::render`, `ToggleButtonGroup::render`.
- [[Button]] — A button with a label, and optionally an icon before it.
- [[IconButton]] — A round button that is only an icon.
- `const TOGGLE_PADDING: f32` — `ToggleButton.js`, `size: 'small'`: 7 px of padding around 13 px text.
- `type OnSelect = std::rc::Rc<dyn Fn(usize, &mut Window, &mut App)>` — what choosing the button at an index does.
- `pub struct ToggleButtonGroup` — A few buttons side by side, one of them chosen: MUI's exclusive `ToggleButtonGroup` in the primary color.

And 2 more private items with no comment.

## Depends on

- [[Base Module]] — uses `Ink`, `OnClick`, `focus_ring`, `new`
- [[Interaction Module]] — uses `current`, `pressed`
- [[Tokens Module]] — uses `easing`, `spec`
- [[Scale Module]] — uses `px`
- [[Curve Module]] — uses `EASE_IN_OUT`

## Used by

- [[Button]] — from `Button`, `render`
- [[IconButton]] — from `IconButton`, `render`

## Tested by

4 tests inline in `src/button.rs`.

```sh
cargo test -p gpui-mui --lib button::
```

## What the tests protect

The tests hold the measurements that make a button look like Material UI's. A contained button at medium and small size has the heights of `Button.js`, and the kind of button changes the width and never the height. The paddings of each kind and size, and the icon sizes of a button and an icon button, are the listed numbers. The shadows of `glow` are checked at rest, on hover and pressed: the blur grows on hover, shrinks when pressed, the halo shows only on hover, the inner shadow only when pressed, and an overshooting spring never gives a negative blur or alpha.

Not tested: the colors of each tone, the transitions over `HOVER_TIME`, clicks, focus, the ripple, disabled buttons, and `ToggleButtonGroup`, its borders and its selection. These need a window and the host's theme.

## Gotchas

- `Metrics::of` gives an outlined button one pixel less padding than a contained one in MUI's terms; the code subtracts the outline width from the padding so all kinds have the same height.
- A disabled button takes no click and gets no ripple.
- The `glow` mix can receive values outside 0 to 1 from an overshooting spring. It clamps blur and alpha at zero so no shadow gets a negative size.
- `ToggleButtonGroup` does not change its own selection; the caller sets `selected` from its own state.
- A pressed toggle button fills up instead of sinking, because neighbours share a border.
- The springs are made with `SpringPolicy::policy` from [[Motion Module]], which turns a GPUI Kinetic spring into the form GPUI Kit follows a target with. The trait must be imported (`SpringPolicy as _`) for the call to compile.

## See also

- [[_index]]
- [[gpui-mui]]
