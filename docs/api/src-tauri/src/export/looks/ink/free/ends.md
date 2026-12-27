# src-tauri/src/export/looks/ink/free/ends.rs

What the picture does behind a text, and the numbers the pass `text` needs, including how strong each finish is now.

## KINDS

```rust
const KINDS: usize = 12;
```

The number of finish kinds.

## LONG_AGO

```rust
const LONG_AGO: f32 = 99.0;
```

The seconds since the last click when there was none.

## burst

```rust
fn burst(t: f32) -> f32
```

The strength of a finish set to bursts: short flickering moments about every 1.15 s. The same time always gives the same value.

## turns

```rust
fn turns(w: &Words, t: f32, len: f32) -> f32
```

How near a moment is to one at which a word or line gives way to the next, 0 to 1.

## much

```rust
fn much(w: &Words, f: &Finish, t: f32, len: f32) -> f32
```

The strength of one finish at time `t`, according to its `when`.

## finishes

```rust
pub fn finishes(w: &Words, t: f32, len: f32) -> [f32; KINDS]
```

The strength of every finish kind, in the order of `Kind`. When the same kind is named twice the stronger one counts.

## reshaped

```rust
pub fn reshaped(w: &Words, t: f32, len: f32) -> f32
```

How much a finish changes the shape of the letters, 0 to 1. The letter shadow is faded by it, because a shadow on the same sheet would be changed as if it were a letter.

## stands

```rust
fn stands(n: &Now, w: &Words) -> ([f32; 2], f32)
```

The middle of the text in the picture, 0 to 1, and its letter height as a share of the short side.

## raw

```rust
fn raw(rect: [f32; 4]) -> Card
```

A card used only to carry four numbers to the shader.

## tell

```rust
pub fn tell(n: &Now) -> State
```

The story of a free text: blur, darkening, stepping back, and a flat colour if set, which stands from the first picture to the last: a cut, not a fade. The finishes, glow colour, position and times travel in `cards`, which the pass `text` reads by position.
