---
tags: [core, gpui-mui]
---

# Spring

> A spring as Framer Motion describes one.

## What it does

A spring in the form Motion (Framer Motion) describes it: stiffness, damping and mass. GPUI takes the same three numbers, so the values carry over unchanged. Four presets exist in [[Motion Module]]: `SNAPPY`, `BOUNCY`, `GENTLE` and `PAGE`. Components use a `Spring` to turn a start and an end value into a smooth, slightly springy motion instead of a fixed-time ease.

## Source

- `src/motion.rs` — definition of `Spring`

## How it works

`Spring::new` takes stiffness and damping, with mass 1. `mass` changes the mass. `response` and `damping_ratio` convert the physics into the two numbers that describe the feel: how long one undamped swing takes, and how much it overshoots (a ratio under 1 overshoots).

Three methods hand the spring to the rest of the system. `config` builds GPUI's `SpringConfig` after slowing the spring by the factor from [[Motion Scale Module]]. `animation` samples the spring once, from rest at 0 to rest at 1, as a GPUI `Animation`; the entrances in [[Enter]] use it. `policy` builds the kit's follow-a-target spring from `response` and `damping_ratio`, with an `epsilon` that says how close counts as arrived. That one is for values whose target moves, such as hover and press states.

## Items

Declared as `pub struct Spring`.

Members:

- `pub const fn new(stiffness: f32, damping: f32) -> Self` — public method, returns `Self`; called by `BOUNCY`, `GENTLE`, `PAGE`, `SNAPPY`.
- `pub const fn mass(mut self, mass: f32) -> Self` — public method, returns `Self`.
- `pub fn response(self) -> Duration` — the time one swing would take with no damping: `2π / √(k/m)`.
- `pub fn damping_ratio(self) -> f32` — the damping ratio `c / (2√(km))`. Below 1 the spring overshoots.
- `fn slowed(self, factor: f32) -> Self` — the same motion, `factor` times slower.
- `pub fn config(self) -> SpringConfig` — for `with_spring` and `sampled_easing`.
- `pub fn animation(self) -> Animation` — one run of the spring from rest at 0 to rest at 1, as an animation.
- `pub fn policy(self, epsilon: f32) -> kit::Spring` — for `gpui_kit::base::motion::spring`, which follows a moving target. `epsilon` is how close counts as arrived, in the unit of the value.

## Depends on

- [[Motion Scale Module]] — uses `scale`, `scaled`
- [[Motion Module]] — uses `EPSILON`
- [[Tokens Module]] — uses `easing`

## Used by

- [[Motion Module]] — from `BOUNCY`, `GENTLE`, `PAGE`, `SNAPPY`
- [[Enter]] — from `Enter`, `rise`, `slide`
- [[Interaction Module]] — from `Interaction`
- [[Tabs Module]] — from `render`
- [[Button]] — from `render`
- [[IconButton]] — from `render`
- [[ListItemButton]] — from `render`

## Gotchas

- Slowing for the motion factor keeps the shape. `slowed` divides stiffness by the factor squared and damping by the factor, so the damping ratio is the same and only the time grows.
- `response` and `damping_ratio` do not apply the motion factor. Only `config`, `animation` and `policy` do.
- A spring may pass its target. The overshoot is real, so code that reads the progress must allow values above 1 or below 0, as `Enter::at` does for opacity.
- Only `BOUNCY` is meant to overshoot visibly.

## See also

- [[_index]]
- [[Motion Module]]
