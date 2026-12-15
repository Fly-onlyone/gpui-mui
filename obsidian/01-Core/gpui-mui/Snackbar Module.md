---
tags: [core, gpui-mui, module]
---

# Snackbar Module

> `Snackbar`: a short message in the window's corner.

## What it does

A snackbar, also called a toast, is a short message that sits in the corner of the window. This module follows Material UI's sizes (width, padding, gap and elevation) but adds a header like a Windows notification: the host's logo and name, and a close button. Under the header comes the message: an icon in the color of its tone, a title, an optional smaller body line, and an optional text button for an action.

The module only draws toasts and lays them out. It does not keep a list of toasts, time them out or remove them. The host does that, using `TOAST_HOLD` from [[Motion Module]] for how long one stays.

## Source

- `src/snackbar.rs` — module `gpui_mui::snackbar`

## How it works

The host fills a `Content` (tone, icon, title, optional body, optional action, close handler) and calls `snackbar` with an id and the app context. `snackbar` builds the header from [[Host]] (logo and name), a small close icon button, and the message row. The action is a small text [[Button]]. All of it is placed on a `paper` surface at elevation 6 from [[Surfaces Module]], with a minimum width of 288 and a maximum of 568.

The host then passes its toast elements, oldest first, to `stack`. `stack` pins a column to the bottom right corner, 24 units in, with an 8 unit gap, so the newest toast sits nearest the corner. Enter animation is not done here; the host wraps each toast with the entrance for toasts from [[Motion Module]].

## Items

- `pub const OFFSET: f32` — `Snackbar.js`: `bottom: 24` and `right: 24` from the `sm` breakpoint up.
- `pub const MIN_WIDTH: f32` — `SnackbarContent.js`: `minWidth: 288` from the `sm` breakpoint up.
- `pub const MAX_WIDTH: f32` — MUI sets no largest width. This is the host's own choice, so that a long line wraps before it fills the window.
- `pub const GAP: f32` — the space between two toasts: `theme.spacing(1)`.
- `const ELEVATION: usize` — `SnackbarContent.js`: `elevation: 6`.
- `const PADDING: (f32, f32)` — `SnackbarContent.js`: `padding: '6px 16px'`.
- `const MESSAGE_PADDING: f32` — `SnackbarContent.js`, `SnackbarContentMessage`: `padding: '8px 0'`.
- `const ACTION_PADDING: f32` — `SnackbarContent.js`, `SnackbarContentAction`: `paddingLeft: 16`, `marginRight: -8`.
- `const ICON: f32` — the icon before the message, at the size of the tone icon in `feedback::alert`, and its distance from the message.
- `const BODY_FONT: f32` — the line under the title is a size smaller than the title.
- `const LOGO: f32` — the host's own: the logo in the header, as large as in a title bar, and its distance from the host's name. The name and the logo are the host's (`Host::name`, `Host::logo`); a header without them holds the close button alone.
- `pub struct Content` — what a toast shows and does.
- `pub fn snackbar(id: impl Into<ElementId>, content: Content, cx: &App) -> Stateful<Div>` — one snackbar. `id` tells it apart from the others, for its buttons.
- `pub fn stack(toasts: impl IntoIterator<Item = AnyElement>) -> Div` — the toasts in the window's corner, oldest first: the newest sits nearest the corner. The stack takes no room and no clicks; each toast takes its own.

And 3 more private items with no comment.

## Depends on

- [[Button]] — uses `label`, `new`, `text`
- [[Surfaces Module]] — uses `paper`, `text`
- [[Base Module]] — uses `OnClick`
- [[Feedback Module]] — uses `Tone`
- [[Scale Module]] — uses `px`
- [[IconButton]] — uses `new`
- [[Host]] — uses `of`
- [[Glyph]] — uses `Glyph`

## Tested by

2 tests inline in `src/snackbar.rs`.

```sh
cargo test -p gpui-mui --lib snackbar::
```

## What the tests protect

Two tests inline in `src/snackbar.rs` check constants only. One pins the sizes to the values Material UI names: minimum and maximum width, the corner offset, the gap between toasts, the elevation, and the padding of the toast, message and action. The other checks that the header logo is no taller than the line of a caption, so it does not stretch the header.

Not protected: `snackbar` and `stack` are never run. Nothing checks that the title, body and action appear, that the close and action buttons get their own ids from the toast's id, that a header without a host name or logo holds only the close button, that the toast takes clicks and the stack does not, or the pinning to the bottom right corner. A layout or wiring mistake would pass every test.

## Gotchas

- `MAX_WIDTH` is not from Material UI. It is the host's own limit so that long text wraps.
- Each toast is `occlude`d, so it takes the clicks that land on it. The stack itself takes no room and no clicks, so the window under it stays usable.
- The `id` must differ for each toast, since the action and close buttons derive their ids from it.
- The header name and logo come from [[Host]]. If the host set neither, the header holds only the close button.
- The corners use the theme's radius, not the dialog radius the paper is made with.

## See also

- [[_index]]
- [[gpui-mui]]
