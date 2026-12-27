# src-tauri/src/export/cursor/draw/face.rs

Which picture stands for a shape at one instant, and how one shape hands over to the next in a pack of plain pictures. A glass pack uses `face` too, but does its own hand-over (`cursormorph.md`).

## Face

```rust
pub struct Face<'a> { pub spr: &'a CursorSprite, pub pose: BusyPose }
```

A picture and the turn or pulse to draw it with.

## face

```rust
pub fn face(cp: &CursorPrep, kind: CursorType, out_t: u32) -> Option<Face<'_>>
```

The picture of `kind`, or the arrow's when the pack has none. The waiting shape plays the pack's own pictures when it ships them, drawn as they are; otherwise its one picture gets the pose of `busy::busy_pose`. `out_t` is output time, so one instant always gives one pose, however the playhead got there.

### Behaviors

- `a_shape_the_pack_does_not_have_is_shown_as_the_arrow`
- `the_waiting_state_turns_its_one_picture_or_plays_its_own`

## Share

```rust
pub struct Share { pub kind: CursorType, pub alpha: f32, pub scale: f32 }
```

One shape's part in this frame: its opacity and its size.

## GROW_FROM

```rust
const GROW_FROM: f32 = 0.7;
```

How small a shape is when it appears or has gone. It grows and shrinks about the hotspot, so the point it shows never moves.

## shares

```rust
pub fn shares((kind, prev, m): (CursorType, CursorType, f32)) -> Vec<Share>
```

`fx_lens::kind_morph`'s answer as the shapes to draw, the older one first. Their opacities always add up to one. A settled change, or one from a shape to itself, is that shape alone at full size.

### Behaviors

- `a_change_of_shape_hands_over_without_a_gap_and_settles`
