---
tags: [core, gpui-mui, module]
---

# Select Module

> `Select`, in MUI's outlined variant and small size.

## What it does

Material UI's Select in the outlined, small form, for choosing one value from a short list. The module draws the closed control: an outlined box with the current choice and a drop-down arrow. It also builds the list of choices, which is a [[Menu]] hung under the control. It shares its outline colors and height with [[Text Field Module]], so the two line up in a row.

The module can also let a user type letters on the closed control to jump to a choice. That logic sits in [[Typeahead]], apart from any window, so it can be tested alone.

## Source

- `src/select.rs` — module `gpui_mui::select`

## How it works

The owner keeps the open state and the menu state. It passes `open(true)` to the [[Select]] while the list shows, and builds the list with `menu`, which uses `menu_width` so the list is as wide as the control, never under 160.

On render, [[Select]] reads the typing state kept for its id, and tells it whether the control has focus. It animates the outline color and a second inner pixel line with the shared transition helpers, stretched by the motion factor of GPUI Kinetic. A click, Enter or Space calls the owner's `on_click`; a click first resets the typed word.

When the owner asked for typeahead and the select is closed and enabled, a key down goes through `typed_text`, then `Typeahead::press`. The answer is a `Typed` value: `Ignored` leaves the key alone, `Taken` swallows it, `Chose(place)` swallows it and calls the owner's `on_choose` with the place of the label found.

## Items

- `const PADDING: f32` — `OutlinedInput.js`, `size: 'small'`: `padding: '8.5px 14px'`.
- `const ARROW_ROOM: f32` — `NativeSelectInput.js`, outlined: `paddingRight: 32`, the room the arrow takes.
- `const ARROW_RIGHT: f32` — `NativeSelectInput.js`, `NativeSelectIcon`, outlined: `right: 7`.
- `const ARROW: f32` — `SvgIcon.js`: an icon is 24 px.
- `const ICON: f32` — the icon of the choice in effect: the size and the gap of a text field's start adornment (`text_field.rs`), so that the two controls match.
- `const OUTLINE_OPACITY: f32` — `OutlinedInput.js`: the outline is the text color at 23%.
- `const TEXT_DISABLED: (f32, f32)` — `styles/createPalette.js`, `text.disabled`, light and dark.
- `const MENU_MIN_WIDTH: f32` — the narrowest menu: a control cut short by a narrow window still opens a list its choices can be read in.
- `pub fn menu_width(control: f32) -> f32` — how wide the menu of a select is whose control is `control` wide. `SelectInput.js`: `minWidth` is the width of the control.
- `menu` — the list of choices of a select, under the control at `anchor`: its rows, in one group or several, as the caller made them. The row of the choice in effect is the one made `selected`.
- `const TYPEAHEAD_RESET: Duration` — `SelectInput.js`, `TYPEAHEAD_RESET_MS`: a pause this long ends the word typed so far.
- `pub enum Typed` — what a key did on a closed select.
- [[Typeahead]] — the word typed on a closed select, and where its search began.
- `pub fn typed_text(event: &KeyDownEvent) -> Option<&str>` — the text a key types for typeahead, or `None` for a key that types nothing. `SelectInput.js` leaves out a key held with Ctrl, Alt or Meta (and AltGr, which Windows reports as Ctrl and Alt), a composition, and a key whose `event.key` is not one character, as a dead key's is "Dead". GPUI on Windows gives a dead key its mark as `key_char` ("^", "´") and sets `prefer_character_input` (`process_key` in gpui-pre-windows' `events.rs`: `ToUnicode` returns less than 0). With no Ctrl, Alt or Windows key held nothing else sets it there, so it marks the dead key (GPUI also sets it on a key it replays after a binding of several keys fails to complete, `Window::replay_pending_input`, which a host without such bindings never meets). An IME does not compose on a select: GPUI takes the IME from the window while the focused element registers no text input (`update_ime_enabled`, same file), and a composed text goes only to such an input, never as a key down.
- `type OnChoose = Rc<dyn Fn(usize, &mut Window, &mut App)>` — what choosing a choice with a key does: it is given the choice's place.
- `struct Search` — the labels a closed select searches while it is typed on, and what to do with the choice found.
- [[Select]] — A setting with a few named values, one of them in effect.

And 2 more private items with no comment.

## Depends on

- [[Menu]] — uses `Menu`, `align`, `new`, `section`
- [[Menu Module]] — uses `MenuSection`
- [[Scale Module]] — uses `px`

## Used by

- [[Select]] — from `Select`, `render`, `typeahead`
- [[Typeahead]] — from `expired`, `press`

## Tested by

15 tests inline in `src/select.rs`.

```sh
cargo test -p gpui-mui --lib select::
```

## What the tests protect

The tests inline in `src/select.rs` protect most of the typing logic, which is plain values with no window. `menu_width` follows the control but never goes under the minimum. `Typeahead::press` is checked for: a letter choosing the next label that begins with it, letters typed together narrowing the search, the same letter again stepping on and wrapping, a doubled first letter being typed and not cycled, a pause of 750 ms starting a new word, a space belonging to a word under way and being ignored otherwise, the choice already in effect not being chosen again, keys that are not one character being ignored, an empty label list taking the key, and loss of focus forgetting the word. `typed_text` is checked for plain, shifted and accented keys, and for dead keys, Ctrl, Alt, Meta, AltGr and a key with no text, which type nothing. `takes_typing` is checked for asked, open and disabled.

Not protected: `Select::render`, the outline and arrow colors, the click wrapper that drops a Space during a word, and the `menu` builder are never run. The tests pin a few layout numbers, such as the arrow room and the 40 pixel height, but not what is drawn.

## Gotchas

- Typeahead is off unless the owner calls `typeahead`. It chooses on every key that finds a new choice, so only use it where a choice is cheap, instant and safe to repeat.
- The arrow does not flip when the list is open. The kit's icon cannot be turned.
- A select shows no ripple, since it is an input and not a button.
- `typed_text` returns nothing for a dead key, for Ctrl, Alt or Meta, and for AltGr, which Windows reports as Ctrl plus Alt. On Windows a dead key is recognised by `prefer_character_input`.
- A space typed inside a word does not open the list; with no word under way, it does.
- The word clears after 750 ms of silence, or when the control loses focus.

## See also

- [[_index]]
- [[gpui-mui]]
