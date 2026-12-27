# src-tauri/src/edit/words/motion.rs

Poses, the steps that lead to them, and waves that never stop.

## Pose

```rust
pub struct Pose { pub x: f32, pub y: f32, pub z: f32, pub turn: f32, pub flip: f32, pub spin: f32, pub size: f32, pub wide: f32, pub tall: f32, pub slant: f32, pub alpha: f32, pub blur: f32, pub bold: f32, pub weight: f32, pub width: f32, pub apart: f32, pub dust: f32, pub wrong: f32, pub room: f32, pub tone: Option<String>, pub chance: f32, pub slot: bool }
```

How far a letter is from where it rests. Distances are in letter heights, y down, z towards the viewer. `turn` spins like a wheel, `flip` over the top, `spin` around the side, in degrees. `size`, `wide`, `tall`, `alpha` and `room` are 1 at rest, everything else 0. `weight` and `width` add to the letters' own while the line makes room. `apart` moves letters away from the middle of the text, per letter. `room` is how much of its place in the line it takes: at 0 the line closes up around it. The room of a word changes only its place, its letters stay together. `dust` eats letters away in grains, `wrong` is the share showing a wrong sign, `chance` how much distances and turns vary by chance (all 0 to 1). `slot` shows a letter only inside its own line, so it comes out of a slot.

## By

```rust
pub enum By { Letter, Word, Line, All }
```

What moves as one.

## Order

```rust
pub enum Order { First, Last, Middle, Edges, Chance }
```

Which parts set off first.

## Ease

```rust
pub enum Ease { Smooth, Even, In, Out, Snap, Over, Spring, Bounce, Ticks }
```

The curve of a movement. Also used for the ramps of a written effect.

## Part

```rust
pub enum Part { All, Accent, Rest, Odd, Even }
```

A kind of words: all, the starred ones, the others, odd or even ones.

## Who

```rust
pub enum Who { Part(Part), Words(Vec<u32>), Says(Vec<String>) }
```

Who a step or wave is for: a kind of words, word numbers counted from 0, or the words themselves (`says`), without regard to signs and large letters. In JSON it is a plain string or a list.

## Around

```rust
pub enum Around { Middle, Top, Bottom, Left, Right }
```

The point a letter turns around and grows from.

## Step

```rust
pub struct Step { pub at: f32, pub end: bool, pub secs: f32, pub spread: f32, pub to: Pose, pub by: By, pub order: Order, pub ease: Ease, pub who: Who, pub around: Around }
```

A movement to the pose `to`. It starts `at` seconds after the start, or with `end` it is over `at` seconds before the end. Each part takes `secs`, and the last sets off `spread` seconds after the first.

## What

```rust
pub enum What { X, Y, Z, Turn, Flip, Spin, Size, Wide, Tall, Slant, Alpha, Blur, Bold, Apart, Weight, Width, Room }
```

The pose value a wave moves.

## Shape

```rust
pub enum Shape { Sway, Beat, Hop, Shake, Drift, Round }
```

## Wave

```rust
pub struct Wave { pub what: What, pub much: f32, pub secs: f32, pub lag: f32, pub shape: Shape, pub by: By, pub who: Who, pub around: Around }
```

A movement for as long as the text stands: `much` to each side in the unit of `what`, once every `secs`, each part `lag` rounds behind the one before.
