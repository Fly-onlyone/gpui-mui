---
tags: [core, gpui-mui, module]
---

# Scale Module

> The size factor every component is drawn at: the host's zoom.

## What it does

Lets a host zoom the whole UI. GPUI cannot change a window's scale, so this crate writes every size as a plain `f32` in design units and turns it into GPUI pixels only through `px`. `px` multiplies by the factor the host chose with `set_scale`. At 1, the default, one design unit is one pixel. At 1.5 every control is half as large again.

## Source

- `src/scale.rs` — module `gpui_mui::scale`

## How it works

The factor is kept in a thread-local `Cell`. `set_scale` writes it and `factor` reads it. `px` calls `factor` and then GPUI's own `px`. Components call `px` for every length they paint, so a change shows on the next frame.

To go back from pixels to design units, divide by `px(1.)`. `paint` in [[Ripple Module]] does this with a control's bounds.

## Items

- `pub fn factor() -> f32` — the factor in effect, 1 at 100%.
- `pub fn set_scale(factor: f32)` — draw at `factor` from now on, on this thread: 1.5 draws every size half as large again.
- `pub fn px(n: f32) -> Pixels` — `n` design units in GPUI's pixels, at the current factor.

## Depends on

- [[Host]] — uses `set`

## Used by

- [[Feedback Module]] — from `alert_action`, `alert_titled`, `chip`, `dots`
- [[Surfaces Module]] — from `card_content`, `card_shadow`, `divider`, `text`
- [[gpui-mui]] — from `dialog`, `menu`, `toast`
- [[List Module]] — from `bar_glow`, `icon_glow`, `subheader`
- [[Base Module]] — from `attach`, `focus_ring`
- [[Button Module]] — from `glow`, `render`
- [[Ripple Module]] — from `paint`, `paint_pressed`
- [[Snackbar Module]] — from `snackbar`, `stack`

## Tested by

1 test inline in `src/scale.rs`.

```sh
cargo test -p gpui-mui --lib scale::
```

## What the tests protect

One test checks the promise of the module: at the start the factor is 1 and `px` equals GPUI's own `px`; after `set_scale(1.5)` every length is one and a half times larger; and dividing a scaled length by `px(1.0)` gives the design units back. It then resets the factor to 1. Because each test runs on its own thread, this does not disturb other tests.

Not protected: a zero, negative or non-finite factor, which `set_scale` stores as given. The per-thread behaviour, that another thread does not see the factor, has no test. Components that must call `px` instead of GPUI's `px` are not checked here, only a lint guards that.

## Gotchas

- The factor is per thread. It is meant for the main thread, the only one that draws. Setting it on another thread does nothing for the window.
- Each test runs on its own thread and starts at 1, so tests do not disturb each other.
- Do not call GPUI's `px` directly in components; the module allows that lint exception only for itself, and a direct call skips the zoom.
- `set_scale` does not check its argument. Zero or a negative number is stored as given.
- This is separate from the motion factor (`gpui_mui::motion::speed`, from GPUI Kinetic), which stretches time, not size.

## See also

- [[_index]]
- [[gpui-mui]]
