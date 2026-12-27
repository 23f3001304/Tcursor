# src-tauri/src/ai/director/tools/looks.rs

`list_looks`: the effects, from the same catalogue the editor uses.

## LIST_LOOKS

The tool. *Why in two steps:* all effects with all settings would fill the conversation. Names first, details of a group on request.

## first

The first value of a setting.

## setting

One setting: what it takes, its first value, and when it counts.

## entry

One effect: what it does, its place, its length, what it needs, and its settings.

## listed

Whether a catalogue look is listed. `free-text`, `graphic` and the made looks are not, they have ops of their own.

## knob

One slider as `key from to to, at`.

## own

One ready-made effect: key, what it does, its length and its sliders.

## owns

The ready-made effects of a group.

## texts

The whole texts, styles, motions and textures of the free text, each with what it is.

## ready_keys

The keys of the ready-made effects, by group.

## mixes

The ready-made mixes with what is in them.

## list

The answer. Without a group: the catalogue keys for the op `look`, the ready-made effects for `effect` (and `type` for `text`), the keys of the ready-made graphics, and the mixes. A group gives details; `texts`, `graphics`, `mixes` and `style` are groups too, the last one with every paper and pointer set. An unknown group is refused with the nearest names.
