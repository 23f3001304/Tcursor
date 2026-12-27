# src-tauri/src/edit/ops/looks/kind.rs

What belongs to the kind of a look: which settings it keeps, and what goes along when it becomes another kind.

## knob

```rust
pub fn knob(k: &Look, key: &str, v: &LookValue) -> bool
```

The sliders of a written effect are settings too: whether `v` is a finite amount for one of them.

## keep_known

```rust
pub fn keep_known(k: &mut Look)
```

Drops settings that are neither known by the catalogue entry nor a slider of the written effect.

## turn_into

```rust
pub fn turn_into(k: &mut Look, key: String)
```

A change of `look`. What the look says goes along between a free text and other looks. `words` stay only on a free text, `made` only on a free text or a made look, and `art` only on a graphic.
