# src-tauri/src/export/looks/made/time/memory.rs

Which earlier pictures an effect needs. Picture `n` is the one `n * gap` seconds after the effect began, so the export, the player and a single still of the preview all mean the same ones.

## KEPT

How many pictures lie on the graphics card for one effect: 14. The shader has the same number.

## Past

```rust
pub struct Past { pub who: u64, pub gap: f32, pub newest: usize }
```

Whose pictures they are, how many seconds lie between two of them and the number of the newest.

## Keeps

```rust
pub struct Keeps { pub past: Option<Past>, pub begins: bool, pub leaves: bool, pub asks: bool }
```

What the parts of an effect hand on besides the picture: `begins` marks the first part, `leaves` says that the picture before it has to be held for a later one, `asks` marks the parts that read it.

## gap

```rust
pub fn gap(m: &Made) -> Option<f32>
```

Seconds between two kept pictures: a twelfth of `past`, at least one frame of 60. `None` when it does not look back.

## number

```rust
fn number(run: f32, gap: f32) -> usize
```

The number of the newest picture `run` seconds in.

## past

```rust
fn past(look: &Look, m: &Made, run: f32) -> Option<Past>
```

The pictures of this look. Another start or another gap makes it somebody else, so old pictures are never mixed in.

## keeps

```rust
pub fn keeps(t: &Told, m: &Made, nth: usize) -> Keeps
```

What part `nth` hands on.

## frames

```rust
pub fn frames(m: &Made, start_ms: u32, out_ms: u32, fps: u64) -> Vec<usize>
```

The output frames whose pictures the effect looks back at from `out_ms`. A still of the preview and a film that is played from the middle draw these first. At most a dozen.

## rows

```rust
pub fn rows(u: &mut U, t: &Told, m: &Made, d: &Drawn, all: &[f32])
```

Writes the two rows of numbers the shader reads for this: the flash, the time since the effect began, the gap, whether pixels are drawn from four, and the number of the newest picture.
