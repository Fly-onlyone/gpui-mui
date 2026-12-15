---
tags: [core, gpui-mui, module]
---

# Base Module

> What every pressable control shares: MUI's `ButtonBase`.

## What it does

`Base` is the shared core of every pressable control, the counterpart of MUI's `ButtonBase`. It remembers whether the pointer is over a control, whether it is pressed and whether it has keyboard focus, and it gives the control a ripple and a Tab stop. Buttons, checkboxes, list rows, selects and snackbars build on it, so they all behave alike.

GPUI's `.hover()` and `.active()` styles switch at once, with no easing. So the state is stored here and each control reads it while it renders, then eases its own colors toward the new state.

## Source

- `src/base.rs` — module `gpui_mui::base`

## How it works

A control calls `Base::new` with its element id while rendering. That reads or creates a keyed `Touch` state: hover and press flags, the live ripple `Wave`s and a focus handle. `new` drops finished waves and asks for another animation frame while any wave still moves, unless the user asked to reduce motion. It also runs a short transition, `press`, from 0 to 1: quick to enter (`PRESS_IN`), slower to leave (`PRESS_OUT`), so a short click still shows.

The control then builds its element and passes it to `attach`. `attach` adds hover tracking, left mouse down and up handlers, a click handler and an absolutely placed canvas that paints the ripple over the content. With reduced motion, a pressed control gets a plain tint from `paint_pressed` instead. A disabled control gets none of this and is returned as it is.

A key press produces a keyboard click, which starts a centered ripple and releases it at once.

`secondary` adds right and middle button handlers, `focus_ring` gives the focus shadow, and `Hover` tracks the pointer for things that are not pressable, such as a text field.

## Items

- `pub type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>` — what a click does.
- `pub type OnSecondary = Rc<dyn Fn(MouseButton, Point<Pixels>, &mut Window, &mut App)>` — what a press of the right or the middle button does, and where in the window it was.
- `pub struct Touch` — the remembered state of one control.
- `pub struct Ink` — how a control's ripple is drawn.
- `pub struct Base` — the state of one control for this frame, and the means to wire it up.
- `pub fn secondary(element: Stateful<Div>, on_secondary: Option<OnSecondary>) -> Stateful<Div>` — call `on_secondary` when the right or the middle button is pressed on `element`, which takes the press alone. With `None` the element is left as it is.
- `pub fn focus_ring(primary: Hsla) -> BoxShadow` — the ring a control shows while it has keyboard focus: `0 0 0 2px rgba(primary, 0.4)`.
- `pub struct Hover` — whether the pointer is over an element that is not pressable, such as a text field or a card.

## Depends on

- [[Wave]] — uses `Wave`, `finished`, `moving`, `new`
- [[Ripple Module]] — uses `Point`, `paint`, `paint_pressed`
- [[Motion Module]] — uses `PRESS_IN`, `PRESS_OUT`
- [[Curve Module]] — uses `EASE_IN_OUT`, `EASE_OUT`
- [[Interaction Module]] — uses `current`
- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`
- [[IconButton]] — uses `tab_stop`

## Used by

- [[Checkbox Module]] — from `Checkbox`, `render`
- [[Button]] — from `Button`, `render`
- [[IconButton]] — from `IconButton`, `render`
- [[ListItemButton]] — from `ListItemButton`, `render`
- [[Select]] — from `Select`, `render`
- [[Button Module]] — from `render`
- [[Snackbar Module]] — from `Content`
- [[Switch Module]] — from `render`

## Tested by

No test file reaches this code within three steps.

## Gotchas

- The focus handle is made with `tab_index(0).tab_stop(true)` on the handle itself. GPUI ignores those settings on the element when it tracks an existing handle, so without them no control would be reachable with Tab.
- A left press calls `prevent_default` and stops propagation. A mouse press therefore never moves keyboard focus, and a control inside another, such as the close button of a tab, takes the press alone. Right and middle presses also call `prevent_default`, since GPUI would otherwise focus on any button.
- `focused` is true only while the last input was the keyboard, like a browser's `:focus-visible`. After a mouse press the control may keep focus but shows no ring.
- Call `set_tab_stop` before `attach`, because `attach` reads the handle.
- The press transition uses the key `touch-press`, not `press`, because a button keeps its own glow under that name.

## See also

- [[_index]]
- [[gpui-mui]]
