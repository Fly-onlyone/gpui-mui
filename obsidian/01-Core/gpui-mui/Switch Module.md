---
tags: [core, gpui-mui, module]
---

# Switch Module

> `Switch`.

## What it does

A Material UI switch: a setting that is on or off and takes effect as soon as it is clicked. It is a narrow track with a round thumb that slides along it. Around the thumb sits a larger round area, the halo, that tints under the pointer and carries the ripple. Measurements, opacities and timing are Material UI's. The switch holds no state of its own: the caller passes `on` and gets the new value in `on_change`.

## Source

- `src/switch.rs` — module `gpui_mui::switch`

## How it works

`Look::of` picks three colors for a state: thumb, track and ink. On is the primary color. Off is a grey thumb on a track of the text color at low opacity. Disabled uses fainter opacities, and a disabled on thumb is the primary color lightened (light theme) or darkened (dark theme).

`Switch::render` makes the shared base from [[Base Module]] and animates four values over the shortest duration with the ease-in-out curve: the thumb progress from 0 to 1, the thumb color, the track color and the halo tint. `halo_left` turns progress into the halo's offset, 0 to 20 units. The halo tint shows only while hovered, at the strength set in [[Interaction Module]].

The thumb and halo form the real control with focus, hover, keyboard and a centered ripple. The track is a second element under it that takes clicks of its own. Both call the same toggle, which passes `!on` to `on_change`.

## Items

- `const PADDING: f32` — `Switch.js`, `SwitchRoot`: `padding: 12` around the track.
- `pub const INSET: f32` — how far the track is from the switch's left edge. A row that lines the track up with what is above it pulls the switch left by this much, as MUI's `FormControlLabel` does (`marginLeft: -11`).
- `const TRACK_WIDTH: f32` — `Switch.js`, `SwitchRoot`: `width: 34 + 12 * 2`, `height: 14 + 12 * 2`.
- `pub const WIDTH: f32` — width of a whole switch: the track and the padding on both sides.
- `pub const HEIGHT: f32` — height of a whole switch: the track and the padding above and below.
- `const THUMB: f32` — `Switch.js`, `SwitchThumb`: `width: 20`, `height: 20`.
- `const THUMB_PADDING: f32` — `SwitchBase.js`, `SwitchBaseRoot`: `padding: 9` around the thumb.
- `const TRAVEL: f32` — `Switch.js`, `SwitchSwitchBase`, checked: `translateX(20px)`.
- `const TRACK_OFF: (f32, f32)` — `Switch.js`, `SwitchTrack`: `opacity` of an off track, light and dark.
- `const TRACK_DISABLED: (f32, f32)` — `Switch.js`, disabled: the track's `opacity`, light and dark.
- `const DISABLED_LIGHTEN: f32` — `Switch.js`, disabled and checked: `lighten(main, 0.62)` on a light theme, `darken(main, 0.55)` on a dark one.
- `const THUMB_OFF: (f32, f32)` — lightness of the greys MUI gives the thumb (`colors/grey.js`): `common.white` off on a light theme and `grey[300]` on a dark one; disabled, `grey[100]` and `grey[600]`. They are greys in every theme: the thumb of an off switch carries no hue.
- `fn grey(lightness: f32) -> Hsla` — private function, returns `Hsla`; called by `Look::of`.
- `fn pick(pair: (f32, f32), dark: bool) -> f32` — private function, returns `f32`; called by `Look::of`.
- `fn lighten(color: Hsla, amount: f32) -> Hsla` — MUI's `lighten` and `darken` (`@mui/system`, `colorManipulator.js`): each channel moves toward white, or toward black, by `amount`.
- `fn darken(color: Hsla, amount: f32) -> Hsla` — private function, returns `Hsla`; called by `Look::of`.
- `pub fn halo_left(progress: f32) -> f32` — how far the thumb's area is from the left of the switch, for a thumb `progress` of the way from off (0) to on (1).
- `pub struct Look` — the colors of a switch in one state.
- `type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>` — what a change of the switch does; it is given the new value.
- `pub struct Switch` — A setting that is on or off, and takes effect when it is clicked.

And 5 more items.

## Depends on

- [[Base Module]] — uses `Ink`, `OnClick`, `focus_ring`, `new`
- [[Tokens Module]] — uses `easing`, `elevation`
- [[Interaction Module]] — uses `current`
- [[Scale Module]] — uses `px`
- [[Curve Module]] — uses `EASE_IN_OUT`
- [[Duration Module]] — uses `SHORTEST`

## Tested by

6 tests inline in `src/switch.rs`.

```sh
cargo test -p gpui-mui --lib switch::
```

## What the tests protect

The tests inline in `src/switch.rs` protect the numbers and the colors, which are pure. The measurements match Material UI: the whole switch size, the halo equal to the height, and the thumb centred on the track. `halo_left` goes from 0 to 20, never leaves the switch, and the thumb overhangs both ends of the track by the same 3 pixels. `Look::of` is checked for on, off and disabled in both themes: an on switch uses the primary color with the track at half opacity, an off switch has a grey thumb on a track of the text color, and a disabled one fades, with its on thumb lighter than primary in a light theme and darker in a dark one. `lighten` and `darken` are checked against MUI's channel math.

Not protected: `Switch::render` is never run. Nothing checks that a click on the thumb or the track calls `on_change` with the opposite value and only once, that a disabled switch takes no click, the transitions, the focus ring, or the hover halo strength.

## Gotchas

- The switch does not toggle itself. If the caller does not feed the new `on` back, the thumb animates back.
- In Material UI one invisible input covers everything. Here the halo is `occlude`d so a click on the thumb does not also reach the track and fire twice.
- A disabled switch gets no click handler on the track. The base also ignores clicks on the thumb.
- `INSET` is how far the track sits from the left edge. A row that aligns the track with content above should shift the switch left by it.
- Animations take their time through `scaled` from the motion module, so a stretched motion (the factor of GPUI Kinetic) also slows the switch.
- The off thumb is grey in every theme; it carries no hue on purpose.

## See also

- [[_index]]
- [[gpui-mui]]
