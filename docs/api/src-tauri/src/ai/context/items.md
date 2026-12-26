# src-tauri/src/ai/context/items.rs

The edits already in the document, as the model sees them: one line each, with a short handle (`z1`, `t2`) in place of the real id. The model only ever answers with handles, and `find` is the only way back, so an id it makes up leads nowhere.

## ItemKind

```rust
pub enum ItemKind { Zoom, Layout, Spotlight, Mask, Highlight, Text, Caption, Cut, Speed, Trim }
```

`Mask` is a blur, in either of its two looks. A highlight is kept apart from it because its strength means something else.

## ItemKind::name

The plain word for it, used in the prompt, in `remove_all` and `change_all`, and as the prefix of a full selection name (`"cut:c0"`).

## ItemKind::letter

What its handles start with: `z` zoom, `l` layout, `p` spotlight, `b` blur, `h` highlight, `t` text, `a` caption, `c` cut, `s` speed. The trim's handle is the word `trim`.

## Item

```rust
pub struct Item { pub handle: String, pub kind: ItemKind, pub id: String, pub from: u32, pub to: u32, pub picked: bool, what: String }
```

One edit. `what` is the rest of its line: its main values.

## Items

A list of `Item` in time order.

## Items::of

```rust
pub fn of(doc: &EditDoc, dur_ms: u32, selected: &[String]) -> Self
```

Lists every zoom, layout, spotlight, mask, text, cut, speed and trim. Handles count from 1 in time order within a kind, so `z1` is the first zoom on the timeline whatever its real id is.

- A layout that is the plain `screen` is what the recording already is, not an edit, and is left out.
- A trim is listed only when it drops something.
- Captions are listed only when picked. What they say is already in the transcript.
- `selected` holds the ids of the picked items. A bare id is enough for everything except captions: caption ids and cut ids are both `c0`, `c1`, so a bare `c0` is the cut and a caption needs `"caption:c0"`. The full form works for every kind.

## Items::find

The item a handle stands for, or `None`.

## Items::all

Every item in time order.

## Items::of_kind

Every item of one kind in time order.

## Items::picked

What the user has picked.

## Items::is_empty

Whether nothing was edited yet.

## Items::lines

One line per item, each starting with a newline: `z1 4.0-7.0s zoom, scale 2, glide 0.35, follows the pointer (picked)`.

## kind_of

The `ItemKind` of an effect region.

## glide_s

How long the camera takes to move in, in seconds. The number the model sees and changes as `glide`.

## zoom

A zoom's line after its times.

## effect_percent

```rust
pub fn effect_percent(e: &EffectRegion, default_dim: f32) -> u32
```

An effect's strength as 0 to 100, the only scale the model is shown. For a blur it is the place inside `STRENGTH_RANGE`; for a spotlight and a highlight it is how dark the rest gets, falling back to the project's own setting.

## effect

An effect's line after its times.

## name_of

The wire name of an enum value.

## trimmed

A number with at most two decimals and no trailing zeros.
