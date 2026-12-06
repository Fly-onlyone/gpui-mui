---
tags: [core, gpui-mui]
---

# Typeahead

> The word typed on a closed select, and where its search began.

## What it does

The memory of a closed [[Select]] while a user types letters on it. It holds the word typed so far, the place the search started after, the place last matched, and the time of the last key. It follows Material UI's closed typeahead, and has no window or GPUI types in it, so it is tested with plain values.

## Source

- `src/select.rs` — definition of `Typeahead`

## How it works

`press` takes the text one key types, the labels of all choices, the place of the choice in effect, and the time. Steps:

1. If more than 750 ms passed since the last key, the word is forgotten.
2. A key that is not exactly one character gives `Ignored`. So does a space with no word under way, so that a space can open the list.
3. Labels are trimmed and lowercased; empty ones are not searched. With none, the key is `Taken`.
4. If the word is empty, the search starts after the choice in effect.
5. The same letter typed twice cycles to the next label beginning with it, unless some label itself begins with that double letter.
6. The search runs from the start place and wraps round. A hit gives `Chose(place)`, or `Taken` when that choice is already in effect. A miss gives `Taken` and clears the word, unless the key was a space.

`active` tells whether a word is under way. `follow_focus` and `reset` clear it.

## Items

Declared as `pub struct Typeahead`.

Members:

- `fn expired(&self, now: Instant) -> bool` — private method, returns `bool`; called by `Typeahead::active`, `Typeahead::press`.
- `pub fn reset(&mut self)` — forget the word.
- `pub fn follow_focus(&mut self, focused: bool)` — whether the select has the focus. A select that has lost it forgets the word (`SelectInput.js`, `handleBlur`), so that a space typed after the focus comes back opens the list.
- `pub fn active(&self, now: Instant) -> bool` — whether a word is being typed: a space then belongs to it, and does not open the list.
- `press` — A key typed at `now`, as the text it makes (`key_char`), on a select that offers `labels` and has `selected` in effect.

## Depends on

- [[Select Module]] — uses `TYPEAHEAD_RESET`, `Typed`

## Used by

- [[Select]] — from `render`

## Gotchas

- `Chose` carries the place among all labels given, not among the searched ones, so empty labels do not shift it.
- The search starts from the choice in effect, so the caller must update `selected` after a choice, or repeated letters will not move on.
- A space inside a word is a letter; the select must not open its list then. `active` reports this.
- Losing focus clears the word, so a space after refocus opens the list again.

## See also

- [[_index]]
- [[Select Module]]
