---
tags: [core, gpui-mui, module]
---

# Motion Module

> How things move: springs, entrances and stagger.

## What it does

This module holds how things move in the crate: the spring presets, the entrance system, stagger delays, and a few timing constants. A spring here is described by stiffness, damping and mass, the same way Framer Motion (Motion) and GPUI describe it, so the numbers carry over unchanged. Controls and popups use it to ease into their state instead of snapping.

## Source

- `src/motion.rs` — module `gpui_mui::motion`

## How it works

`Spring` holds the three numbers. `SNAPPY`, `BOUNCY`, `GENTLE` and `PAGE` are the presets. `Spring::config` slows the spring by the host's motion factor and returns GPUI's `SpringConfig`. `animation` samples one run from rest at 0 to rest at 1. `policy` converts the spring into the response time and damping ratio that `gpui_kit` springs use for values that follow a moving target.

`Enter` and `EnterExt::enter` (see [[Enter]]) make fade-and-travel entrances. `stagger_delay` gives item `index` a wait of its step times the index, capped by `STAGGER_CAP` so a long list does not arrive late.

`drawer` moves a side pane from 0 to 1 using MUI's entering and leaving durations and curves. `glide` gives the eased progress of a scroll over MUI's standard duration. `count_up` shows a number part-way up to its final value and keeps any text after the number.

Timing constants hold press in and out, the exit time, and how long a note or toast stays.

## Items

- [[Spring]] — A spring as Framer Motion describes one.
- `pub const SNAPPY: Spring` — `spring.snappy`: the default for things that enter or follow the pointer.
- `pub const BOUNCY: Spring` — `spring.bouncy`: overshoots; for dialogs and small accents.
- `pub const GENTLE: Spring` — `spring.gentle`: slow and soft; for single elements and counters.
- `pub const PAGE: Spring` — the spring of `pageEntrance` and `scrollReveal`.
- `pub const PAGE_RISE: f32` — travel of `pageEntrance`, in pixels.
- `pub const CARD_RISE: f32` — travel of a `staggerCascade` item.
- `pub const ROW_SLIDE: f32` — travel of a `listStagger` item, from the left.
- `pub const CARD_STAGGER: Duration` — `staggerCascade`: time between two cards.
- `pub const ROW_STAGGER: Duration` — `listStagger`: time between two rows.
- `pub const STAGGER_CAP: usize` — items after this many enter together with the last staggered one. Without a cap the last row of a long table would arrive seconds late.
- `pub const EXIT: Duration` — `scaleIn` exit, and the exit of `tabSwitch` and `pageEntrance`.
- `pub const PRESS_IN: Duration` — how fast a control takes its pressed look, and lets it go. Not a motion of MUI, whose press is the ripple alone: quick enough to answer the press at once, and slow enough on the way back that a short click shows.
- `pub const PRESS_OUT: Duration` — public constant; used by `Base::new`.
- `pub const NOTE_HOLD: Duration` — how long the word "Saved" stays beside a setting. Not a motion of MUI: long enough to be read, and gone before the next change.
- `pub const TOAST_HOLD: Duration` — how long a toast stays on screen. Not a motion: the `autoHideDuration` of MUI's Snackbar docs example (`autoHideDuration={6000}`), long enough to read a title and a line under it.
- `pub fn count_up(value: &str, progress: f32) -> String` — A figure such as `286`, `62.5%` or `1,204 lines`, `progress` of the way up from zero. Text that does not start with a number is returned as it is.
- `pub fn stagger_delay(index: usize, step: Duration) -> Duration` — how long item `index` of a staggered group waits before it enters.
- [[Enter]] — an entrance: where the element comes from, on which spring, after what wait.
- `pub trait EnterExt: Styled + IntoElement + Sized + 'static` — elements that can make an entrance.

And 3 more items.

## Depends on

- [[Spring]] — uses `Spring`, `animation`, `mass`, `new`
- [[Curve Module]] — uses `EASE_IN_OUT`, `EASE_OUT`, `SHARP`
- [[Duration Module]] — uses `ENTERING_SCREEN`, `LEAVING_SCREEN`, `STANDARD`
- [[Enter]] — uses `Enter`, `at`
- [[Motion Scale Module]] — uses `scaled`
- [[Scale Module]] — uses `px`
- [[Tokens Module]] — uses `easing`

## Used by

- [[Enter]] — from `DIALOG`, `MENU`, `PAGE`, `TOAST`
- [[Autocomplete Module]] — from `render`
- [[Base Module]] — from `new`
- [[Interaction Module]] — from `DARK`
- [[Tabs Module]] — from `render`
- [[Button]] — from `render`
- [[IconButton]] — from `render`
- [[ListItemButton]] — from `render`

## Gotchas

- Every duration and spring goes through `scaled` or `Spring::config`. A host that sets the motion factor above 1 stretches all motion, so a window capture can catch an animation half way.
- `count_up` returns text that does not start with a digit unchanged, and the exact original string once progress reaches 1, so separators such as `1,204` survive. It clamps progress, so an overshooting spring never shows a number above the target.
- `slowed` divides stiffness by the factor squared and damping by the factor, so the spring keeps its damping ratio and only takes longer.
- `PRESS_IN`, `PRESS_OUT`, `NOTE_HOLD` and `TOAST_HOLD` are not MUI motions; the crate chose them.

## See also

- [[_index]]
- [[gpui-mui]]
