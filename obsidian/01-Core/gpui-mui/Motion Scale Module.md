---
tags: [core, gpui-mui, module]
---

# Motion Scale Module

> The factor every motion is stretched by.

## What it does

One global number that slows every animation in the crate. It is 1 by default. A host that wants to photograph a motion half way, for example a test that captures the window, sets a larger factor and every spring, ripple and fade then takes that many times longer. The host can read the same factor for its own timers, so waits and animations stay in step. It is separate from [[Scale Module]], which changes sizes, not time.

## Source

- `src/motion_scale.rs` — module `gpui_mui::motion_scale`

## How it works

The factor lives in a static `SCALE`, a `Factor` that stores the `f32` as its bits inside an `AtomicU32`, so any thread can read it without a lock. `set` stores a new value. `scale` reads it. `scaled` multiplies a `Duration` by it, and the components call `scaled` wherever they turn a design duration into a real one. [[Spring]] reads `scale` directly to stretch its configuration.

`parse_scale` turns text, such as an environment variable, into a factor. A missing, unparsable or refused value gives 1, and surrounding spaces are trimmed first.

## Items

- `pub fn scale() -> f32` — the factor every motion is stretched by; 1 unless the host `set` it.
- `struct Factor` — A factor kept as its bits in an atomic.
- `static SCALE: Factor` — the factor behind `scale`, 1.0 at start.
- `pub fn set(factor: f32)` — stretch every motion by `factor`; one `parse_scale` would refuse is 1.
- `pub fn parse_scale(value: Option<&str>) -> f32` — the factor a text names, such as a host's environment variable.
- `pub fn scaled(duration: Duration) -> Duration` — `duration` stretched by `scale`.

## Depends on

- [[Icons Module]] — uses `load`

## Used by

- [[Motion Module]] — from `drawer`, `enter`, `glide`
- [[Spring]] — from `config`, `policy`
- [[Wave]] — from `finished`, `moving`
- [[Base Module]] — from `new`
- [[Button Module]] — from `ease`
- [[Checkbox Module]] — from `render`
- [[Feedback Module]] — from `linear_progress`
- [[List Module]] — from `render`

## Gotchas

- The factor can only slow motion down. `set` and `parse_scale` both refuse anything below 1, and also NaN and infinity, and fall back to 1. So `set(0.5)` does not speed up anything; it resets to 1.
- `set` does not fail loudly. A bad value is silently replaced by 1.
- The value is process-wide and read with relaxed ordering. Set it once at start, before the first window draws.
- Unlike the size factor in [[Scale Module]], which is thread-local, this one is shared by all threads.

## See also

- [[_index]]
- [[gpui-mui]]
