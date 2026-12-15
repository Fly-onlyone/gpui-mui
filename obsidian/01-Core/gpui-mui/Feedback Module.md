---
tags: [core, gpui-mui, module]
---

# Feedback Module

> `Alert`, `Chip`, `LinearProgress` and the tooltip: how the host tells the user something.

## What it does

This module holds the small pieces a host uses to tell the user something: an alert box, a chip (a small label), progress bars, a row of color dots and the tooltip. Sizes follow MUI's `Alert`, `Chip`, `LinearProgress` and `Tooltip`. Colors and corner radii come from the host's theme. They are plain functions that return GPUI elements, not stateful controls, except for the animated bar.

## Source

- `src/feedback.rs` — module `gpui_mui::feedback`

## How it works

`Tone` is the shared vocabulary: neutral, tertiary, success, info, warning and error. `Tone::color` reads the theme color for it, and `Tone::icon` picks the icon an alert starts with.

`alert` and `alert_titled` build a row with a tone icon and a message on a box tinted with the tone at 15%. `alert_action` is a slot at the end for one button. `chip` is 24 pixels high, filled with the tone at 15% or outlined.

`progress` draws a determinate bar filled to a share. `linear_progress` is the indeterminate one: it repeats a 2.1 second animation and calls `indeterminate` on each frame. That function returns the left and right edges of two bars, whose motion is copied from MUI's keyframes; the second bar starts 1.15 seconds late. Bars outside the track are clamped or skipped.

`tooltip` returns a closure to pass to GPUI's `.tooltip(...)`; [[Button]] and [[IconButton]] use it.

## Items

- `pub enum Tone` — what kind of news something is. MUI's `severity`, and the `color` of a chip.
- `const ALERT_FILL: f32` — `MuiAlert`, `standard`: the tone at 15% behind text in the tone's color.
- `const ALERT_PADDING: (f32, f32)` — `Alert.js`: `padding: '6px 16px'`, a 22 px icon 12 px before the message, which has 8 px above and below it.
- `const ALERT_TITLE_FONT: f32` — `AlertTitle.js`: `body1`, in medium weight.
- `pub fn alert(tone: Tone, message: impl Into<SharedString>, cx: &App) -> Div` — A message in a tinted box with an icon: MUI's standard `Alert`.
- `alert_titled` — an `alert` with MUI's `AlertTitle` above the message: the title in medium weight, at the size of body text.
- `const ALERT_ACTION_PADDING: (f32, f32)` — `Alert.js`, `AlertAction`: `padding: '4px 0 0 16px'`, `marginRight: -8`.
- `pub fn alert_action(action: impl IntoElement) -> Div` — the slot at the end of an `alert` that holds its one action, such as a small text button.
- `const CHIP_LINE: f32` — `Chip/Chip.js` (9.6.0), `ChipRoot`: `lineHeight: 1.5`. 6.5.0 set none, so the label took the line height of the page.
- `const CHIP_FILL: f32` — `MuiChip`, `filled`: the color at 15% behind the label.
- `pub fn chip(label: impl Into<SharedString>, tone: Tone, filled: bool, cx: &App) -> Div` — A small label in a rounded box, at MUI's small size. Outlined unless `filled`.
- `const DOT: f32` — A dot of a color sample, and the space between two.
- `pub fn dots(colors: impl IntoIterator<Item = Hsla>, cx: &App) -> Div` — A row of color samples, such as the colors of a theme. Each has a thin ring, so that a sample in the color of the surface under it still shows.
- `const PROGRESS_HEIGHT: f32` — `LinearProgress.js`: a 4 px track; `MuiLinearProgress`: corners of 4 px.
- `const PROGRESS_PERIOD: Duration` — `LinearProgress.js`, `indeterminate1Keyframe`: one pass takes 2.1 s.
- `pub fn indeterminate(time: f32) -> [(f32, f32); 2]` — where the two bars of an indeterminate progress are, `time` of the way through a pass: for each, the left edge and the right edge as shares of the track. `LinearProgress.js`, `indeterminate1Keyframe` and `indeterminate2Keyframe`, the second starting 1.15 s after the first.
- `pub fn linear_progress(id: &'static str, cx: &App) -> impl IntoElement + use<>` — A thin bar that shows work is going on, without saying how much is left.
- `const TOOLTIP_FONT: f32` — `MuiTooltip`: 12 px text with 6 by 12 px of padding and corners of 6 px.
- `pub fn tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView` — builds the tooltip a control shows: pass to GPUI's `.tooltip(…)`.
- `pub fn progress(share: f32, color: Hsla, cx: &App) -> Div` — A thin bar filled to `share` (0 to 1) in `color`: MUI's determinate `LinearProgress`.

And 8 more items.

## Depends on

- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`
- [[Glyph]] — uses `Glyph`

## Used by

- [[Text Field Module]] — from `TextField`, `helper`
- [[Snackbar Module]] — from `Content`
- [[Button]] — from `render`
- [[IconButton]] — from `render`

## Tested by

3 tests inline in `src/feedback.rs`.

```sh
cargo test -p gpui-mui --lib feedback::
```

## What the tests protect

The tests hold only the motion of the indeterminate progress bar, through `indeterminate`. The first bar starts off the left edge and has left by the right edge at 60% of a pass, and stays there. The second bar starts 1.15 s into the 2.1 s pass and then follows the first. In every sample of a pass, a bar's right edge is never left of its left edge.

Nothing tests the alerts, chips, determinate `progress`, dots or the tooltip: their sizes, tints, icons by tone, the neutral chip's colors, or the still bar under reduced motion. Those need a theme and a window, so a change to them passes the tests.

## Gotchas

- With reduced motion, `linear_progress` shows a still, half-filled bar instead of animating.
- `linear_progress` needs a `&'static str` id for its animation. Two bars with the same id share animation state.
- A neutral chip uses the foreground color for text and a faint outline, not the muted tone color.
- `Chip` sets a line height of 1.5, as MUI 9.6.0 does. Earlier MUI left the label with the page's line height.

## See also

- [[_index]]
- [[gpui-mui]]
