---
tags: [core, gpui-mui, module]
---

# Tabs Module

> `Tabs` and `Tab`.

## What it does

A horizontal row of tabs with a bar under the selected one. Each `Tab` has a label and may have a suffix such as a close button. `Tabs` is the row: it scrolls sideways when tabs do not fit, brings a newly selected tab into view, and lets the user move the focus with the keyboard. Material UI's rules for roving focus are followed: the whole row is one Tab stop, the arrow keys move along it, and Enter or Space selects. Sizes are the crate's own, not Material UI's.

## Source

- `src/tabs.rs` — module `gpui_mui::tabs`

## How it works

On each render `Tabs` gives every tab a key (its `Tab::key`, or its place) and a [[Base Module]] state under that key, so focus and hover belong to a tab, not to a position.

`tab_stop` picks the one tab that Tab key stops at: the focused one while focus is in the row, otherwise the selected one. The others are taken out of the tab order.

Key presses go through `focus_key` and `focus_target`, which wraps with `step` from [[Menu Module]]: Left, Right, Home and End. The target gets the focus and scrolls into view. Selecting is separate and is done by a click, Enter or Space.

The bar is measured. After painting, the row stores each tab's left and width. `bar` turns the selected tab's box into the bar's box (60% wide, at most 88). The bar's left and width then follow on the `SNAPPY` spring, a preset of GPUI Kinetic that [[Motion Module]] re-exports. `SpringPolicy::policy` turns it into a spring GPUI Kit can follow a target with, so the bar slides between tabs. It appears only once the selected tab has been measured.

If the focused tab was closed, `refocus` returns the selected tab, and the focus moves there after the frame is drawn.

## Items

- `pub const HEIGHT: f32` — `MuiTab`: `minHeight: 44`.
- `const PADDING: f32` — `MuiTab`: `paddingLeft: 8`, `paddingRight: 8`.
- `const GAP: f32` — `MuiTabs`, `flexContainer`: `gap: 4`.
- `const FONT: f32` — `Tab/Tab.js`: the button text size at a line height of 1.25.
- `const BAR: f32` — `MuiTab`, `::after`: `height: 3`, `width: 60%`, `maxWidth: 88`.
- `const LABEL_MAX: f32` — the widest a label gets before it is cut short.
- `pub fn bar(left: f32, width: f32) -> (f32, f32)` — where the bar sits under a tab that starts at `left` and is `width` wide: its own left edge and width.
- `pub fn focus_key(name: &str) -> Option<Key>` — the key that moves the focus along a row of tabs, from the name GPUI gives it. `Tabs.js`, horizontal: `ArrowLeft` and `ArrowRight`, `Home` and `End`.
- `pub fn focus_target(current: usize, count: usize, key: Key) -> usize` — the tab the focus moves to from `current` in a row of `count`. `useRovingTabIndex.js`: `wrap = true`, so it wraps at both ends.
- `pub fn tab_stop(selected: usize, focused: Option<usize>, count: usize) -> usize` — the tab Tab stops at: the one holding the focus, while the focus is in the row, and otherwise the selected one. `Tabs.js`: `activeItemId` is `undefined` while the focus is within the list, and the selected value when it is outside.
- `pub fn refocus(held: u64, keys: &[u64], selected: usize) -> Option<usize>` — where the focus goes when the tab with the key `held` had it in the last frame and the row's tabs now have `keys`: nowhere while that tab is still in the row, wherever it has moved, for its focus is kept under its key; to the selected tab once it is gone. `None` too when no tab is left.
- `type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>` — what choosing the tab at an index does.
- `type OnTabSecondary = Rc<dyn Fn(usize, MouseButton, Point<Pixels>, &mut Window, &mut App)>` — what a press of the right or the middle button on the tab at an index does, and where in the window it was.
- `pub struct Tab` — one tab: its label and, optionally, something after it, such as a close button.
- `pub struct Tabs` — A row of tabs with a bar under the selected one. Tabs that do not fit scroll sideways, with the wheel too, and a newly selected tab scrolls into view.

And 3 more private items with no comment.

## Depends on

- [[Base Module]] — uses `Base`, `Ink`, `OnClick`, `OnSecondary`
- [[Interaction Module]] — uses `current`, `pressed`
- [[Menu Module]] — uses `Key`, `step`
- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`
- [[Curve Module]] — uses `EASE_IN_OUT`
- [[Duration Module]] — uses `SHORTEST`

## Tested by

10 tests inline in `src/tabs.rs`.

```sh
cargo test -p gpui-mui --lib tabs::
```

## What the tests protect

The tests inline in `src/tabs.rs` protect the focus rules and the bar's geometry, all as plain functions. The arrow keys, Home and End move the focus and wrap at both ends, a row of one has nowhere to go, and Up, Down, Enter, Space and other keys are not focus keys. `tab_stop` picks the focused tab while focus is in the row and otherwise the selected one, clamped when the selection is past the end or the row is empty. `refocus` keeps the focus on its tab when another tab closes or the row is reordered, and sends it to the selected tab, clamped, when its own tab is gone, or nowhere when no tab is left. `bar` is centred at 60% of the tab, stops at 88 wide, and never leaves its tab.

Not protected: `Tabs::render` is never run. Nothing checks the spring that slides the bar, the scrolling of a new selection into view, the real focus calls, the ignoring of modified keys, the keys given to tabs, `on_select` and `on_secondary` wiring, or the label cut at 180 units.

## Gotchas

- Give every tab of a row a key, or none. Mixing them can make two tabs share one key.
- A button inside a tab, such as a close button, must be out of the tab order (`IconButton::tab_stop`). Otherwise Tab would stop at it too. Arrow keys act only while a tab itself, not an inner button, has the focus.
- Arrow keys with any modifier held are ignored.
- A tab with a selected index past the end is clamped for the tab stop, for the frame after the last tab closes.
- Moving the focus does not select. This is Material UI's default.
- Right-click and middle-click go to `on_secondary` with the tab's index and the window position.
- Labels longer than 180 units are cut short.

## See also

- [[_index]]
- [[gpui-mui]]
