---
tags: [core, gpui-mui, module]
---

# Icons Module

> The icons the components draw, and the asset source that serves them.

## What it does

This module holds the icons the components draw and the asset source that serves them. Each icon is a Material Icon, an SVG file built from the path data of `@mui/icons-material`, embedded in the binary. A host can name its own icons with `Glyph::new` as well, see [[Glyph]].

## Source

- `src/icons.rs` — module `gpui_mui::icons`

## How it works

The `icons!` macro takes a constant name and a file name. For each one it makes a `Glyph` with the path `gpui-mui/icons/<file>.svg` and adds the file's bytes to a private list through `include_bytes!`. The crate has icons for close, the four alert tones, the select arrow and the three checkbox states.

`Assets` implements GPUI's `AssetSource`. `load` looks the path up in the embedded list and otherwise passes it to the assets of GPUI Kit, because the kit's components need their icons too. `list` returns the crate's icons that match the path, merged with the kit's, without duplicates.

## Items

- [[Glyph]] — an icon: the path its SVG is served under.
- `const FOLDER_PATH: &str` — where this crate's icons are served.
- `icons` — declare the crate's icons: embed each file, and name it as a constant.
- `pub struct Assets` — the crate's asset source: its own icons, then gpui-kit's defaults, which the kit's components need. A host with icons of its own serves them first and hands every other path to this one.

## Tested by

2 tests inline in `src/icons.rs`.

```sh
cargo test -p gpui-mui --lib icons::
```

## What the tests protect

The tests hold two promises. Every embedded icon loads through `Assets` under the crate's icon folder, and its bytes are an SVG with a 24 unit view box and a path, so a new file that is empty, not an SVG or drawn on another grid fails. Paths that the crate does not own still reach the kit: a kit icon loads, an unknown path under the crate's folder is an error, and listing the crate's folder returns exactly the embedded icons.

They do not check how an icon looks, that a file matches the icon of `@mui/icons-material` it was taken from, or that each constant points to the file its name suggests. Merging in `list` without duplicates is checked only through that count.

## Gotchas

- The host must register `Assets` as its asset source, or serve its own icons first and hand every other path on to `Assets`. Otherwise the crate's icons do not load.
- Loading an unknown path under `gpui-mui/icons/` is an error, not an empty result.
- Icons are filled shapes on a 24 unit grid. A test checks this for every embedded file, so a new file must follow the same form.
- The file names of `SUCCESS` and `ERROR` are old. `@mui/icons-material` 9.6.0 dropped `CheckCircleOutline` and `ErrorOutline`, so `check-circle-outline.svg` is now drawn from `CheckCircleOutlined`, and `error-outline.svg` equals `ErrorOutlineOutlined`. The names stayed so that no path changed.

## See also

- [[_index]]
- [[gpui-mui]]
