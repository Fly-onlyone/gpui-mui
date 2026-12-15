---
tags: [core, gpui-mui, module]
---

# Surfaces Module

> `Paper`, `Card` and `Divider`: what content sits on, and `Typography`, how it is set.

## What it does

The surfaces that content sits on, and the text style on them. `paper` is an opaque raised surface for things that float, such as menus, dialogs and snackbars. `card` is this crate's own look for a group of content: a tinted, bordered surface with a soft shadow and a thin accent line along the top. `divider` is a one pixel rule. `text` sets a string in one of Material UI's typography styles.

GPUI cannot blur what is behind a surface, so the card fill is kept dense enough to read on any background.

## Source

- `src/surfaces.rs` — module `gpui_mui::surfaces`

## How it works

Each function returns a GPUI `Div` that the caller adds children to. Colors and radii come from the theme, and the card border, the top line and the pane opacity come from functions the host registers in [[Host]]. `paper` takes an elevation number and gets its shadow from `elevation` in [[Tokens Module]].

`card` stacks a fill from `card_fill`, a faint primary tint overlay, and a hairline inset by the corner radius. `card_content` is the padded column to put inside. When a card is too long to build as one element, for example a table whose rows a list builds one at a time, `card_piece` draws the `Top`, `Middle` or `Bottom` part. Stacked, they look like one card.

`text` looks up a `Variant` spec in the tokens for size, line height and weight, and uppercases the string when the style asks for it.

## Items

- `pub const CARD_PADDING: f32` — MUI's `CardContent`: `padding: 16`.
- `const CARD_TINT: f32` — `MuiCard`: the share of primary color mixed into a card.
- `fn card_shadow() -> Vec<BoxShadow>` — `MuiCard`, `boxShadow`: `0 4px 20px black/.2, inset 0 1px 0 white/.05`.
- `pub fn card_fill(cx: &App) -> Hsla` — the fill of a card: the theme's surface color, as dense as the host's reading pane (`Host::pane_opacity`), so text on it keeps its contrast.
- `pub fn card(cx: &App) -> Div` — A card: a bordered, tinted surface for one group of content. Its children are laid out in a column with MUI's `CardContent` padding.
- `pub enum Piece` — which part of a card a piece is, when a card is drawn in pieces.
- `pub fn card_piece(piece: Piece, cx: &App) -> Div` — one piece of a card that is drawn as several elements one under another, such as a long table whose rows a list builds one at a time. Stacked, the pieces look like a `card`, without its shadow, which would show a seam at every joint.
- `pub fn card_content() -> Div` — the padded body of a `card`.
- `pub fn paper(elevation: usize, cx: &App) -> Div` — A raised surface for something that floats over the page, such as a dialog: opaque, with MUI's elevation shadow.
- `pub fn divider(cx: &App) -> Div` — A one pixel line between two things.
- `pub fn text(variant: Variant, content: impl Into<SharedString>) -> Div` — text in one of MUI's styles.

## Depends on

- [[Tokens Module]] — uses `SPACING`, `Variant`, `elevation`, `spec`
- [[Scale Module]] — uses `px`
- [[Host]] — uses `of`

## Used by

- [[Snackbar Module]] — from `snackbar`
- [[Listbox]] — from `render`
- [[Menu]] — from `render`

## Tested by

No test file reaches this code within three steps.

## Gotchas

- `card_piece` pieces have no shadow, on purpose: a shadow on each piece would show a seam at every joint. Only the `Top` piece has the hairline, and borders are only on the sides, plus the top and bottom ends.
- The hairline is inset by the corner radius, because GPUI clips only to rectangles and a full-width line would show past the rounded corners.
- `paper` is made for dialogs, with a large radius. A snackbar overrides the corners after calling it.
- `card` and `paper` read host callbacks through `Host::of`, so the host must be set up first.
- All sizes pass through `px` from [[Scale Module]] and so follow the host's zoom.

## See also

- [[_index]]
- [[gpui-mui]]
