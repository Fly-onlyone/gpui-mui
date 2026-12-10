---
tags: [integration]
---

# gpui_kit

> External crate `gpui_kit`, imported by 20 source files.

## What it does

GPUI Kit is the UI kit this crate is built on. It brings GPUI itself, the base animation and motion helpers, the component library (theme, icon, input, layout helpers) and default assets. This crate adds the Material UI look on top of it, and takes its theme colors from it. So almost every module imports from it: elements and styling from the root, `component` for the theme, `Input` and `Icon`, and `base::motion` for transitions and springs.

The other dependency, GPUI Kinetic, supplies the motion engine. It uses the same GPUI types as GPUI Kit, so the two must resolve to one copy of GPUI.

## Used for

Imported by 20 source files. Main users:

- [[Autocomplete Module]] — imports `Anchor`, `App`, `Bounds`, `ElementId` and 18 more
- [[Base Module]] — imports `App`, `BoxShadow`, `ClickEvent`, `Div` and 16 more
- [[Button Module]] — imports `App`, `BoxShadow`, `ClickEvent`, `ElementId` and 22 more
- [[Checkbox Module]] — imports `App`, `ElementId`, `Hsla`, `InteractiveElement` and 11 more
- [[Feedback Module]] — imports `Animation`, `AnimationExt`, `AnyView`, `App` and 15 more
- [[Host Module]] — imports `App`, `Div`, `Global`, `Hsla` and 4 more
- [[Icons Module]] — imports `AssetSource`, `Result`, `SharedString`, `assets::Assets` and 1 more
- [[Interaction Module]] — imports `App`, `Hsla`, `component::ActiveTheme`, `component::Theme`

## Configuration

- `Cargo.toml` — declares the dependency: version `0.9.1`, locked `0.9.1`

## Wire-up

The dependency is declared in `Cargo.toml` as `gpui-kit = "0.9.1"`, which accepts any 0.9.x. Modules import GPUI types through the kit instead of depending on GPUI directly.

Three places carry the link:
- Theme: `ActiveTheme` gives the primary, foreground and border colors that components read. [[Host Module]] can override some of them.
- Motion: modules alias `gpui_kit::base::motion` as `kit` and call its `transition` for animated colors and numbers, and its `spring` to follow a moving target. A spring from GPUI Kinetic reaches `kit::spring` through `SpringPolicy::policy` in [[Motion Module]].
- Assets: `Assets` in [[Icons Module]] serves this crate's SVG icons first, then falls back to the kit's default assets, which the kit's components need.

The host must call the kit's own init first, then set the zoom and the `Host`.

## Gotchas

- The kit's icon cannot be turned, so the arrow of a [[Select]] does not flip when its list opens.
- The kit's `Input` is used by [[Text Field Module]] with its own border and fill off.
- The crate lints against calling the kit's `px` directly, because that skips the host's zoom. Only [[Scale Module]] is allowed to.
- A host that serves its own icons must pass every other path to this crate's `Assets`, or the kit's components lose theirs.
- GPUI types such as `Animation` and `Pixels` cross between GPUI Kit and GPUI Kinetic. A new version of one that moves to another GPUI makes the types of the two differ, and the build fails until both agree again.

## See also

- [[_index]]
