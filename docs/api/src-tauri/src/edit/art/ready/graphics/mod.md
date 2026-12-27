# src-tauri/src/edit/art/ready/graphics/mod.rs

The ready-made drawings. A change with `like` and one of their keys begins from it. They are data in five files beside this one:

- `numbers.json`: big numbers, counters, progress and countdown.
- `charts.json`: one for every sort of chart but the lollipop.
- `diagrams.json`: timeline, steps, checklist, flow and others.
- `solids.json`: graphics with a stage, such as bars in a room, a podium or a trophy.
- `figures.json`: name card, speech bubble, drawn arrow, a figure that waves and others.

Each entry is a complete `Art` as JSON. Its `group` is the name of its file.

## Graphic

```rust
pub struct Graphic { pub key: String, pub name: String, pub group: String, pub say: String, pub when: String, pub secs: f32, pub art: Value }
```

`say` tells what it looks like and `when` what it is good for, both read by the AI. `secs` is how long it should be on. `art` is read only when it is used, through `patched`, so it may leave out whatever has a default.

## graphics

```rust
pub fn graphics() -> &'static [Graphic]
```

All of them, in the order of the files above. It panics if a bundled file cannot be read.

## ready

```rust
pub fn ready(key: &str) -> Option<&'static Graphic>
```

One by its key.
