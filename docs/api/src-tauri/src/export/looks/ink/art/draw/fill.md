# src-tauri/src/export/looks/ink/art/draw/fill.rs

The colours that fill a part, its shadow, its glow and its soft edge.

## picked

```rust
pub fn picked(all: &[Tone], at: f32) -> Tone
```

The colour that lies so far along these, from 0 for the first to 1 for the last.

## paint

```rust
pub fn paint(l: &Live, f: &Fill, [x, y, w, h]: Frame) -> Option<Paint>
```

A fill over a box. A run of colours goes through the middle of the box in its direction. `None` when no colour of it is known.

## soft_under

The shadow and the glow of an outline, drawn under it.

## boxed

A box with its shadow, glow and soft edge.

## soft_oval

An oval with a soft edge: a soft round one, pressed to the height of the box.
