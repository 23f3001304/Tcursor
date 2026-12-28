# src-tauri/src/ai/director/tools/looks.rs

`list_looks`: the effects, from the same catalogue the editor uses.

## LIST_LOOKS

The tool. *Why in two steps:* all effects with all settings would fill the conversation. Names first, details of a group on request.

## ALONE

```rust
const ALONE: [&str; 4] = ["texts", "graphics", "mixes", "style"];
```

The groups that are neither of the catalogue nor of the ready-made effects.

## first

The first value of a setting.

## setting

One setting: what it takes, its first value, and when it counts.

## entry

One effect: what it does, its place, its length, what it needs, and its settings.

## listed

Whether a catalogue look is listed. `free-text`, `graphic` and the made looks are not, they have ops of their own.

## knob

One slider as `key from to to, at`. A choice is listed with its names and the value of each.

## own

One ready-made effect: key, what it does, its length and its sliders.

## owns

The ready-made effects of a group.

## of_text

```rust
fn of_text(group: &str) -> Option<String>
```

A group of texts in full: the whole ones, and those whose letters a written effect draws, each with how to use it. `None` for any other group.

## text_keys

```rust
fn text_keys() -> String
```

The keys of the same two kinds, one line for each group.

## texts

The whole texts by group, and the styles, motions and textures of the free text, each with what it is.

## ready_keys

The keys of the ready-made effects, by group, without those that stand among the texts.

## mixes

The ready-made mixes with what is in them.

## list

The answer. Without a group: the catalogue keys for the op `look`, the ready-made effects for `effect` (and `type` for `text`), the whole texts by group, the keys of the ready-made graphics, and the mixes. A group gives details; `texts`, `graphics`, `mixes` and `style` are groups too, the last one with every paper and pointer set, and the names of the ops, `text` and `graphic`, mean the same. An unknown group is refused with the nearest names and all there are.
