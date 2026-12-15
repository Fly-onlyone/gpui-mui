---
tags: [core, gpui-mui, module]
---

# Checkbox Module

> `Checkbox`, at MUI's small size.

## What it does

`Checkbox` is MUI's small checkbox: a round clickable area around a 20 pixel box icon. The icon shows one of three states, set by `Check`: unchecked, checked, or indeterminate (some of what it stands for is checked). The crate keeps MUI's measurements and colors for it. The one change is that the hover tint eases in and out instead of switching at once.

## Source

- `src/checkbox.rs` — module `gpui_mui::checkbox`

## How it works

`Checkbox::render` gets its state from [[Base Module]], then asks `Look::of` for two colors. The icon is muted when unchecked, the primary color when checked or indeterminate, and a faded text color when disabled. The hover tint is the primary color at the app's hover opacity. A short transition over the shortest duration fades the tint in and out.

The element is a 38 pixel round area (`SIZE`) holding the icon from `Check::icon`. With keyboard focus it also gets a focus ring. `Base::attach` then adds the click handler and a centered ripple.

The checkbox never changes its own state. The owner passes `check` and an `on_click` handler, and decides what a click does.

## Items

- `const ICON: f32` — `SvgIcon.js`, `fontSize: 'small'`: `pxToRem(20)`. `Checkbox.js` gives its icons the checkbox's own size.
- `const PADDING: f32` — `SwitchBase.js`, `SwitchBaseRoot`: `padding: 9`, `borderRadius: '50%'`.
- `pub const SIZE: f32` — the checkbox with the round area around its icon.
- `const EDGE_START: f32` — `SwitchBase.js`: `edge: 'start'` at `size: 'small'` is `marginLeft: -3`, so that the box lines up with the text above it.
- `pub enum Check` — what a checkbox shows.
- `pub struct Look` — the colors of a checkbox in one state.
- `pub struct Checkbox` — A box that is checked, unchecked or partly checked, and says when it is clicked. What a click changes is the owner's to decide.

## Depends on

- [[Base Module]] — uses `Ink`, `OnClick`, `focus_ring`, `new`
- [[Interaction Module]] — uses `DARK`, `for_mode`
- [[Tokens Module]] — uses `easing`, `states`
- [[Scale Module]] — uses `px`
- [[Curve Module]] — uses `EASE_IN_OUT`
- [[Duration Module]] — uses `SHORTEST`
- [[Glyph]] — uses `Glyph`

## Tested by

5 tests inline in `src/checkbox.rs`.

```sh
cargo test -p gpui-mui --lib checkbox::
```

## What the tests protect

The tests hold the checkbox's look as plain values. The size, icon size, padding and start edge are Material UI's small measurements. In both light and dark modes a checked or partly checked box is in the primary color and an unchecked one is muted. The hover tint has the primary hue at the app's hover opacity for every state. A disabled box takes the text color at 26% in light and 30% in dark. Each of the three states has its own icon.

They do not test the rendered element: the focus ring, the click handler, the ripple, the hover transition, or the layout around the icon. They also leave out that the control passes `disabled` as false, so the disabled look is protected in `Look::of` while the control never uses it.

## Gotchas

- The round area is 9 pixels larger on each side than the icon, so a checkbox looks offset from text above it. `edge_start` pulls it 3 pixels left to line the box up, as MUI's `edge="start"` does.
- The hover tint is always in the primary color, even when the box is unchecked.
- `Checkbox::render` calls `Base::new` with `disabled` set to false, so this checkbox has no disabled behavior. `Look::of` can draw a disabled look, but the control does not use it.

## See also

- [[_index]]
- [[gpui-mui]]
