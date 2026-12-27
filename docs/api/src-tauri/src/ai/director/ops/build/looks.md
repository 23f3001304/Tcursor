# src-tauri/src/ai/director/ops/build/looks.rs

Effects from the catalogue, ready-made mixes, and the four marks.

## Set

The settings of an effect. `None` puts one back to its first value.

## entry

An effect by its name, or a refusal with the nearest names.

## takes

```rust
pub fn takes(s: &Setting) -> String
```

What a setting may be, in words. `list_looks` uses the same words.

## settings

Reads the settings against the effect they belong to.

## needed

Refuses an effect that lacks the box, the parts or the moments it cannot work without.

## with

Everything about an effect but its name and its times.

## whole_fits

Whether the effect may run for the whole video. Most are made for one moment.

## listed

Refuses `free-text`, `graphic` and the made looks, which have the ops `text`, `graphic` and `effect`.

## look

A new effect. One for the whole video needs no times.

## look_change

Changes one. What the effect already has counts as given.

## mix

Lays a mix on a stretch. It arrives as several effects.

## mark

A new mark. Every one but the spotlight needs a box.

## fits

Refuses a field that this kind of mark would ignore, and names the one that does the job.

## marked

An `update_effect` with the fields that were given. Strength goes from 0 to 1 here and to the range of the edit.

## mark_change

Changes a mark. Its kind stays.
