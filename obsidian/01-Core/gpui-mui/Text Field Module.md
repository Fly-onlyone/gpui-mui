---
tags: [core, gpui-mui, module]
---

# Text Field Module

> `TextField`, in MUI's outlined variant and small size.

## What it does

A single-line text field in Material UI's outlined, small form. The typing itself is GPUI Kit's `Input`, with its own border and fill turned off. This module draws what surrounds it: the outline, an optional icon before the text, and an optional line of help or news under the field. The outline turns primary and gains a second pixel when the field has focus. A field that hides its text is the same field over an input made masked in the state.

## Source

- `src/text_field.rs` — module `gpui_mui::text_field`

## How it works

The caller makes an `InputState` and passes it to `TextField::new` with an id. `icon`, `disabled` and `helper` are optional.

`render` first decides the outline color: faded when disabled, the accent when focused or in error, a hover tint under the pointer, otherwise the text color at 23%. The accent is the error color when the helper's tone is `Tone::Error`, otherwise primary. The outline and a second inner line animate between colors with the ease-out curve, timed through `scaled`, so the motion factor of GPUI Kinetic stretches them.

The second pixel is an inset shadow, not a thicker border, so the text does not move when focus comes. The field is 40 units high with 14 units of side padding. A helper becomes a small caption under the field, colored by its tone, with 14 units of margin each side.

Hover is tracked by `Hover` from [[Base Module]]. [[Select Module]] reuses `HEIGHT` and the same outline colors so the two controls match.

## Items

- `pub const HEIGHT: f32` — `OutlinedInput.js`, `size: 'small'`: `padding: '8.5px 14px'` around a line of `1.4375em` at 16 px.
- `const ICON_GAP: f32` — `InputAdornment.js`: `marginRight: 8`.
- `const OUTLINE_OPACITY: f32` — `OutlinedInput.js`: the outline is the text color at 23%.
- `const DISABLED_FILL: f32` — `MuiInputBase`, disabled: the sidebar color at 50% behind the field.
- `const HELPER_TOP: f32` — `FormHelperText.js`, `size: 'small'`: `marginTop: 4`; contained: `marginLeft: 14`, `marginRight: 14`.
- `pub struct TextField` — A single-line text field.

And 4 more private items with no comment.

## Depends on

- [[Tokens Module]] — uses `easing`, `spec`, `states`
- [[Base Module]] — uses `new`
- [[Feedback Module]] — uses `Tone`
- [[Interaction Module]] — uses `current`
- [[Scale Module]] — uses `px`
- [[Curve Module]] — uses `EASE_OUT`
- [[Duration Module]] — uses `SHORTER`
- [[Glyph]] — uses `Glyph`

## Used by

- [[Select]] — from `render`

## Tested by

No test file reaches this code within three steps.

## Gotchas

- A disabled field gets a faded fill and is not wired for hover, and it never counts as focused.
- An error helper colors the outline even when the field has no focus.
- The helper is cut to one line with an ellipsis.
- The outline colors at rest and under the pointer, and the disabled fill, are this crate's own choice and not taken from Material UI.
- `TextField` does not own the text. The caller keeps the `InputState` entity and reads the value from it.

## See also

- [[_index]]
- [[gpui-mui]]
